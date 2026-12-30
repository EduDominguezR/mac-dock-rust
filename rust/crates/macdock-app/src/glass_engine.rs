//! Ola K2: motor compartido de cristal líquido ligero (ruta K0).
//! Una sola vía de captura+desenfoque para todas las superficies con
//! vidrio: captura BitBlt de la región trasera (1:1), bajada bicúbica
//! GDI+, desenfoque CPU opcional, subida bicúbica y matriz de
//! vibración/saturación. Se ejecuta en el trabajador de la Ola S;
//! los fotogramas viven solo en memoria, nunca en disco ni red.
//! Perfiles: Live (recaptura periódica con cambio), Frosted
//! (captura única al abrir) y Static (sin captura; tinte plano).
//! DXGI/D3D11 queda fuera: en K0 midió +19,3 MiB frente a
//! +0,3-1,2 MiB de esta vía con fidelidad equivalente para paneles.

pub use macdock_core::glass::GlassMode;
pub(crate) const CAPTURE_RETRY: Duration = Duration::from_secs(5);
use macdock_core::{
    glass::{Optics, Surface},
    Config,
};
#[cfg(feature = "cpu-diagnostics")]
use macdock_native::cpu_diagnostics::{Span as CpuSpan, Zone as CpuZone};
use macdock_native::Rect;
use macdock_native::{
    gdiplus::{BitmapImage, RectF},
    win32, Hwnd,
};
use macdock_render::canvas::Canvas;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

/// Parámetros de captura de una superficie con vidrio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassProfile {
    pub mode: GlassMode,
    /// Divisor de la bajada bicúbica (1.0 = sin bajada).
    pub divisor: f64,
    /// Radio del desenfoque CPU sobre la imagen bajada (0 = no aplica).
    pub blur_radius: i32,
    pub blur_passes: u8,
    /// Subir la imagen procesada al tamaño destino (centro); si no,
    /// se devuelve la imagen bajada (lanzador, que la estira al pintar).
    pub upscale: bool,
    /// Saturación posterior a la vibración (1.0 = neutra).
    pub saturation: f32,
    pub optics: Optics,
}

/// Fotograma capturado (píxeles ARGB, tamaño destino o bajado).
pub struct GlassFrame {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

type GlassHistory = Arc<Mutex<Option<ProcessedGlass>>>;

struct CaptureRequest {
    hwnd: Hwnd,
    rect: Rect,
    profile: GlassProfile,
    reply: mpsc::Sender<Option<Arc<GlassFrame>>>,
    active: Weak<()>,
    previous: Option<GlassHistory>,
    interval_ms: Arc<AtomicU64>,
    reset_cadence: bool,
}

#[derive(Default)]
pub struct CaptureStream {
    history: Option<GlassHistory>,
    hint: u64,
    source: Option<(Hwnd, Rect, GlassProfile)>,
}

static BACKDROP_HINT: AtomicU64 = AtomicU64::new(0);

pub fn invalidate_probes() {
    BACKDROP_HINT.fetch_add(1, Ordering::Relaxed);
}

struct ProcessedGlass {
    size: (i32, i32),
    profile: GlassProfile,
    reduced: Vec<u32>,
    frame: Arc<GlassFrame>,
    probe: Option<(Rect, Vec<u32>)>,
    unchanged: u8,
    changes: u8,
}

const LIVE_BURST_CHANGES: u8 = 4;
const LIVE_CHANGING_MS: u64 = 1_000;
const CAPTURE_INTERVAL: Duration = Duration::from_millis(250);

fn live_interval(unchanged: u8, changes: u8) -> u64 {
    match unchanged {
        0..=3 if changes < LIVE_BURST_CHANGES => 250,
        0..=7 => LIVE_CHANGING_MS,
        _ => 5_000,
    }
}

struct CaptureCadence {
    recent: [Instant; 4],
    oldest: usize,
    regular: Instant,
}

impl CaptureCadence {
    fn new(now: Instant) -> Self {
        Self {
            recent: [now; 4],
            oldest: 0,
            regular: now,
        }
    }

    fn ready(&self, urgent: bool) -> Instant {
        if urgent {
            self.recent[self.oldest]
        } else {
            self.regular.max(self.recent[self.oldest])
        }
    }

    fn started(&mut self, at: Instant) {
        self.recent[self.oldest] = at + Duration::from_secs(1);
        self.oldest = (self.oldest + 1) % self.recent.len();
    }

    fn completed(&mut self, at: Instant) {
        self.regular = at + CAPTURE_INTERVAL;
    }
}

pub struct PendingCapture {
    rx: mpsc::Receiver<Option<Arc<GlassFrame>>>,
    _active: Arc<()>,
    interval_ms: Arc<AtomicU64>,
}

impl PendingCapture {
    pub fn try_recv(&self) -> Result<Option<Arc<GlassFrame>>, mpsc::TryRecvError> {
        self.rx.try_recv()
    }

    pub fn interval(&self) -> Duration {
        Duration::from_millis(self.interval_ms.load(Ordering::Relaxed))
    }
}

static REQUESTS: AtomicU64 = AtomicU64::new(0);
static CAPTURES: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static REUSED: AtomicU64 = AtomicU64::new(0);
static CHECKS: AtomicU64 = AtomicU64::new(0);
static CAPTURE_US: AtomicU64 = AtomicU64::new(0);
static PROCESSED: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "test-harness")]
static BLURS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "test-harness")]
static BLUR_US: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "test-harness")]
pub(crate) fn bench_counters() -> [u64; 7] {
    [
        &REQUESTS,
        &CHECKS,
        &CAPTURES,
        &PROCESSED,
        &CAPTURE_US,
        &BLURS,
        &BLUR_US,
    ]
    .map(|counter| counter.load(Ordering::Relaxed))
}

#[cfg(feature = "test-harness")]
pub(crate) mod trace {
    use super::*;
    use std::{fmt::Write, path::Path};

    #[derive(Clone, Copy)]
    pub(crate) enum Event {
        Foreground,
        Display,
        WallpaperSetting,
        ProbeChanged,
        ProbeMissing,
        ProbeEqual,
        DockPaint,
    }

    static COUNTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

    pub(crate) fn count(event: Event) {
        COUNTS[event as usize].fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn sample(data_dir: &str, final_sample: bool) {
        static ENABLED: OnceLock<bool> = OnceLock::new();
        if !*ENABLED.get_or_init(|| std::env::var_os("MACDOCK_TEST_GLASS_TRACE").is_some()) {
            return;
        }
        static REPORT: OnceLock<Mutex<(Instant, u64, String)>> = OnceLock::new();
        let Ok(mut report) = REPORT
            .get_or_init(|| Mutex::new((Instant::now(), u64::MAX, String::new())))
            .lock()
        else {
            return;
        };
        let elapsed = report.0.elapsed();
        if final_sample || elapsed.as_secs() != report.1 {
            report.1 = elapsed.as_secs();
            let [requests, checks, captures, processed, capture_us, _, _] = bench_counters();
            let [foreground, display, wallpaper, changed, missing, equal, dock_paints] = COUNTS
                .each_ref()
                .map(|counter| counter.load(Ordering::Relaxed));
            let ms = elapsed.as_millis();
            let _ = writeln!(
                report.2,
                "{ms},{requests},{checks},{captures},{processed},{capture_us},{foreground},{display},{wallpaper},{changed},{missing},{equal},{dock_paints}"
            );
        }
        if final_sample {
            let header = "ms,solicitudes,sondas,capturas,procesados,captura_us,foco,pantalla,ajuste_fondo,sonda_cambió,sonda_ausente,sonda_igual,pinturas_dock";
            let _ = std::fs::write(
                Path::new(data_dir).join("cristal-traza.csv"),
                format!("{header}\n{}", report.2),
            );
        }
    }
}

pub fn log_stats(data_dir: &str, final_sample: bool) {
    #[cfg(feature = "test-harness")]
    trace::sample(data_dir, final_sample);
    static LAST: std::sync::Mutex<Option<(Instant, u64)>> = std::sync::Mutex::new(None);
    let captures = CAPTURES.load(Ordering::Relaxed);
    let requests = REQUESTS.load(Ordering::Relaxed);
    if requests == 0 {
        return;
    }
    let Ok(mut last) = LAST.try_lock() else {
        return;
    };
    if !final_sample
        && last.is_some_and(|(at, previous)| {
            previous == requests || at.elapsed() < Duration::from_secs(60)
        })
    {
        return;
    }
    *last = Some((Instant::now(), requests));
    #[cfg(feature = "cpu-diagnostics")]
    let _ = macdock_native::cpu_diagnostics::write_snapshot(data_dir, final_sample);
    crate::log_error(
        data_dir,
        &format!(
            "cristal solicitudes={requests} comprobaciones={} capturas={captures} captura_us={} fallos={} procesados={} fotogramas_reutilizados={}",
            CHECKS.load(Ordering::Relaxed),
            CAPTURE_US.load(Ordering::Relaxed),
            FAILED.load(Ordering::Relaxed),
            PROCESSED.load(Ordering::Relaxed),
            REUSED.load(Ordering::Relaxed)
        ),
    );
}

impl CaptureStream {
    pub fn hinted(&self) -> bool {
        self.hint != BACKDROP_HINT.load(Ordering::Relaxed)
    }

    pub fn request(&mut self, hwnd: Hwnd, rect: Rect, profile: GlassProfile) -> PendingCapture {
        static CAPTURE: OnceLock<Option<mpsc::SyncSender<CaptureRequest>>> = OnceLock::new();
        let (reply, rx) = mpsc::channel();
        let pending = PendingCapture {
            rx,
            _active: Arc::new(()),
            interval_ms: Arc::new(AtomicU64::new(250)),
        };
        if profile.mode == GlassMode::Static
            || area(rect) == 0
            || crate::game_mode::effects().static_glass
        {
            let _ = reply.send(None);
            return pending;
        }
        if let Some(sender) = CAPTURE.get_or_init(|| {
            let (tx, pending) = mpsc::sync_channel(16);
            std::thread::Builder::new()
                .name("macdock-glass".into())
                .spawn(move || {
                    macdock_native::win32::describe_current_worker("macdock-glass");
                    capture_worker(
                        pending,
                        macdock_native::capture::capture_rect,
                        macdock_native::capture::capture_probes,
                    )
                })
                .ok()?;
            Some(tx)
        }) {
            let hint = BACKDROP_HINT.load(Ordering::Relaxed);
            let source = (hwnd, rect, profile);
            let reset_cadence = self.hint != hint || self.source != Some(source);
            let previous = (profile.mode == GlassMode::Live).then(|| {
                Arc::clone(
                    self.history
                        .get_or_insert_with(|| Arc::new(Mutex::new(None))),
                )
            });
            if sender
                .try_send(CaptureRequest {
                    hwnd,
                    rect,
                    profile,
                    reply,
                    active: Arc::downgrade(&pending._active),
                    previous,
                    interval_ms: Arc::clone(&pending.interval_ms),
                    reset_cadence,
                })
                .is_ok()
            {
                self.hint = hint;
                self.source = Some(source);
            }
        }
        pending
    }
}

fn area(rect: Rect) -> u64 {
    let width = i64::from(rect.right) - i64::from(rect.left);
    let height = i64::from(rect.bottom) - i64::from(rect.top);
    (width.max(0) as u64) * (height.max(0) as u64)
}

fn batch_union(a: Rect, b: Rect) -> Option<Rect> {
    let merged = Rect {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    };
    let pixels = area(merged);
    (pixels <= 4_194_304 && pixels <= area(a).saturating_add(area(b)).saturating_add(260_000))
        .then_some(merged)
}

fn capture_visible(request: &CaptureRequest) -> bool {
    request.hwnd == 0
        || (win32::is_window_visible(request.hwnd)
            && !win32::is_iconic(request.hwnd)
            && !win32::foreground_covers(request.hwnd, request.rect))
}

fn capture_worker(
    pending: mpsc::Receiver<CaptureRequest>,
    capture: impl Fn(Rect) -> Option<(i32, i32, Vec<u32>)>,
    sample: impl Fn(&[Rect]) -> Vec<Option<Vec<u32>>>,
) {
    let mut cadence = CaptureCadence::new(Instant::now());
    let mut ready = Vec::<(CaptureRequest, Option<Vec<u32>>)>::new();
    let mut connected = true;
    loop {
        ready.retain(|(request, _)| request.active.strong_count() != 0);
        let urgent = ready.iter().any(|(request, _)| request.reset_cadence);
        let delay = cadence
            .ready(urgent)
            .saturating_duration_since(Instant::now());
        if ready.is_empty() && !connected {
            break;
        }
        let first = if ready.is_empty() {
            pending.recv().ok()
        } else if connected && ready.len() < 16 {
            match pending.recv_timeout(delay) {
                Ok(request) => Some(request),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    connected = false;
                    None
                }
            }
        } else {
            None
        };
        if let Some(first) = first {
            let mut requests = vec![first];
            let until = Instant::now() + Duration::from_millis(8);
            while ready.len() + requests.len() < 16 {
                let next = if ready.is_empty() && !requests.iter().any(|r| r.reset_cadence) {
                    pending
                        .recv_timeout(until.saturating_duration_since(Instant::now()))
                        .ok()
                } else {
                    pending.try_recv().ok()
                };
                let Some(next) = next else {
                    break;
                };
                requests.push(next);
            }
            REQUESTS.fetch_add(requests.len() as u64, Ordering::Relaxed);
            if requests.iter().any(|request| request.hwnd != 0) && win32::session_locked() {
                for request in requests {
                    let _ = request.reply.send(None);
                }
                continue;
            }
            requests.retain(|request| {
                if request.active.strong_count() == 0 {
                    return false;
                }
                if !capture_visible(request) {
                    let _ = request.reply.send(None);
                    return false;
                }
                true
            });
            let rects = requests
                .iter()
                .filter(|request| request.previous.is_some())
                .map(|request| request.rect)
                .collect::<Vec<_>>();
            CHECKS.fetch_add(rects.len() as u64, Ordering::Relaxed);
            let mut probes = {
                #[cfg(feature = "cpu-diagnostics")]
                let _span = CpuSpan::enter(CpuZone::Probe);
                sample(&rects).into_iter()
            };
            ready.extend(requests.into_iter().filter_map(|request| {
                let probe = request
                    .previous
                    .as_ref()
                    .and_then(|_| probes.next().flatten());
                if request.previous.is_some() && probe.is_none() {
                    #[cfg(feature = "test-harness")]
                    trace::count(trace::Event::ProbeMissing);
                    request
                        .interval_ms
                        .store(LIVE_CHANGING_MS, Ordering::Relaxed);
                }
                if let (Some(previous), Some(probe)) = (&request.previous, &probe) {
                    let mut previous = previous.lock().ok()?;
                    if let Some(cached) = previous.as_mut().filter(|cached| {
                        cached.profile == request.profile
                            && cached
                                .probe
                                .as_ref()
                                .is_some_and(|(rect, _)| *rect == request.rect)
                    }) {
                        if request.reset_cadence {
                            cached.unchanged = 0;
                            cached.changes = 0;
                        }
                        if !request.reset_cadence
                            && cached
                                .probe
                                .as_ref()
                                .is_some_and(|(_, pixels)| pixels == probe)
                        {
                            #[cfg(feature = "test-harness")]
                            trace::count(trace::Event::ProbeEqual);
                            cached.unchanged = cached.unchanged.saturating_add(1);
                            if cached.unchanged >= 4 {
                                cached.changes = 0;
                            }
                            request.interval_ms.store(
                                live_interval(cached.unchanged, cached.changes),
                                Ordering::Relaxed,
                            );
                            let _ = request.reply.send(Some(Arc::clone(&cached.frame)));
                            return None;
                        }
                        #[cfg(feature = "test-harness")]
                        trace::count(trace::Event::ProbeChanged);
                        cached.changes = (cached.changes + 1).min(LIVE_BURST_CHANGES);
                        request
                            .interval_ms
                            .store(live_interval(0, cached.changes), Ordering::Relaxed);
                    } else if let Some(cached) = previous.as_mut() {
                        cached.changes = 0;
                    }
                }
                Some((request, probe))
            }));
        } else if ready.is_empty() {
            break;
        }

        let Some(index) = ready
            .iter()
            .position(|(request, _)| request.reset_cadence)
            .or_else(|| (!ready.is_empty()).then_some(0))
        else {
            continue;
        };
        let deadline = cadence.ready(ready[index].0.reset_cadence);
        if Instant::now() < deadline {
            if !connected || ready.len() >= 16 {
                std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
            }
            continue;
        }
        let (first, probe) = ready.remove(index);
        let mut rect = first.rect;
        let mut group = vec![(first, probe)];
        let mut i = 0;
        while i < ready.len() {
            if let Some(merged) = batch_union(rect, ready[i].0.rect) {
                rect = merged;
                group.push(ready.remove(i));
            } else {
                i += 1;
            }
        }
        let locked = group.iter().any(|(request, _)| request.hwnd != 0) && win32::session_locked();
        group.retain(|(request, _)| {
            if request.active.strong_count() == 0 {
                return false;
            }
            let allowed = !locked && capture_visible(request);
            if !allowed {
                let _ = request.reply.send(None);
            }
            allowed
        });
        if group.is_empty() {
            continue;
        }
        let started = Instant::now();
        cadence.started(started);
        let captured = {
            #[cfg(feature = "cpu-diagnostics")]
            let _span = CpuSpan::enter(CpuZone::Capture);
            capture(rect)
        };
        let completed = Instant::now();
        cadence.completed(completed);
        CAPTURE_US.fetch_add((completed - started).as_micros() as u64, Ordering::Relaxed);
        CAPTURES.fetch_add(1, Ordering::Relaxed);
        if captured.is_none() {
            FAILED.fetch_add(1, Ordering::Relaxed);
        }
        for (request, probe) in group {
            if request.active.strong_count() == 0 {
                continue;
            }
            let frame = captured.as_ref().and_then(|(stride, _, texels)| {
                let px = crop(rect, *stride as usize, texels, request.rect)?;
                process_glass(
                    px,
                    request.rect.right - request.rect.left,
                    request.rect.bottom - request.rect.top,
                    &request.profile,
                    request.previous.as_deref(),
                )
            });
            if let (Some(previous), Some(_)) = (&request.previous, &frame) {
                if let Ok(mut history) = previous.lock() {
                    if let Some(cached) = history.as_mut() {
                        cached.probe = probe.map(|pixels| (request.rect, pixels));
                        cached.unchanged = 0;
                    }
                }
            }
            let _ = request.reply.send(frame);
        }
    }
}

fn crop(capture: Rect, stride: usize, pixels: &[u32], rect: Rect) -> Option<Vec<u32>> {
    #[cfg(feature = "cpu-diagnostics")]
    let _span = CpuSpan::enter(CpuZone::Crop);
    let x = usize::try_from(rect.left.checked_sub(capture.left)?).ok()?;
    let y = usize::try_from(rect.top.checked_sub(capture.top)?).ok()?;
    let width = usize::try_from(rect.right.checked_sub(rect.left)?).ok()?;
    let height = usize::try_from(rect.bottom.checked_sub(rect.top)?).ok()?;
    let right = x.checked_add(width)?;
    let bottom = y.checked_add(height)?;
    if width == 0
        || height == 0
        || right > stride
        || bottom
            .checked_sub(1)?
            .checked_mul(stride)?
            .checked_add(right)?
            > pixels.len()
    {
        return None;
    }
    let mut out = Vec::with_capacity(width.checked_mul(height)?);
    for row in y..bottom {
        let start = row.checked_mul(stride)?.checked_add(x)?;
        out.extend_from_slice(pixels.get(start..start + width)?);
    }
    Some(out)
}

/// Ajuste de saturación por mezcla con la luminancia (1.0 = neutro).
pub fn adjust_saturation(px: &mut [u32], factor: f32) {
    if (factor - 1.0).abs() < f32::EPSILON {
        return;
    }
    let chan = |v: f32| v.round().clamp(0.0, 255.0) as u32;
    for p in px.iter_mut() {
        let a = (*p >> 24) & 0xFF;
        let r = ((*p >> 16) & 0xFF) as f32;
        let g = ((*p >> 8) & 0xFF) as f32;
        let b = (*p & 0xFF) as f32;
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let nr = chan(luma + (r - luma) * factor);
        let ng = chan(luma + (g - luma) * factor);
        let nb = chan(luma + (b - luma) * factor);
        *p = (a << 24) | (nr << 16) | (ng << 8) | nb;
    }
}

fn process_glass(
    mut px: Vec<u32>,
    width: i32,
    height: i32,
    profile: &GlassProfile,
    previous: Option<&Mutex<Option<ProcessedGlass>>>,
) -> Option<Arc<GlassFrame>> {
    #[cfg(feature = "cpu-diagnostics")]
    let _span = CpuSpan::enter(CpuZone::Compose);
    for p in px.iter_mut() {
        *p |= 0xFF00_0000;
    }
    let divisor = profile.divisor.max(1.0);
    let (sw, sh) = (
        ((width as f64 / divisor) as i32).max(1),
        ((height as f64 / divisor) as i32).max(1),
    );
    let sharp = macdock_native::gdiplus::BitmapImage::from_argb_pixels(width, height, &px)?;
    let small = macdock_native::gdiplus::BitmapImage::new_argb_allocated(sw, sh)?;
    let g1 = macdock_native::gdiplus::Graphics::from_image(&small)?;
    g1.set_interpolation_high_quality_bicubic();
    g1.draw_image_full(&sharp, (0, 0, sw, sh));
    drop(g1);
    let small_px = small.read_argb_pixels()?;
    let mut previous = previous.and_then(|previous| previous.lock().ok());
    if let Some(cached) = previous.as_deref().and_then(Option::as_ref) {
        if cached.size == (width, height)
            && cached.profile == *profile
            && cached.reduced == small_px
        {
            REUSED.fetch_add(1, Ordering::Relaxed);
            return Some(Arc::clone(&cached.frame));
        }
    }
    let reduced = previous.is_some().then(|| small_px.clone());
    PROCESSED.fetch_add(1, Ordering::Relaxed);
    let frame = Arc::new(finish_glass(small_px, sw, sh, width, height, profile)?);
    if let (Some(previous), Some(reduced)) = (previous.as_deref_mut(), reduced) {
        let changes = previous.as_ref().map_or(0, |cached| cached.changes);
        *previous = Some(ProcessedGlass {
            size: (width, height),
            profile: *profile,
            reduced,
            frame: Arc::clone(&frame),
            probe: None,
            unchanged: 0,
            changes,
        });
    }
    Some(frame)
}

fn finish_glass(
    mut small_px: Vec<u32>,
    sw: i32,
    sh: i32,
    width: i32,
    height: i32,
    profile: &GlassProfile,
) -> Option<GlassFrame> {
    let (radius, passes, saturation) = if profile.mode == GlassMode::Frosted {
        (
            profile.blur_radius.max(1) + 2,
            profile.blur_passes.max(2),
            profile.saturation * 0.65,
        )
    } else {
        (profile.blur_radius, profile.blur_passes, profile.saturation)
    };
    if passes > 0 && radius > 0 {
        #[cfg(feature = "cpu-diagnostics")]
        let _span = CpuSpan::enter(CpuZone::Blur);
        #[cfg(feature = "test-harness")]
        let started = Instant::now();
        small_px = crate::glass_blur(&small_px, sw, sh, radius, passes as usize);
        #[cfg(feature = "test-harness")]
        {
            BLURS.fetch_add(1, Ordering::Relaxed);
            BLUR_US.fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
    }
    adjust_saturation(&mut small_px, saturation);
    if !profile.upscale {
        apply_optics(&mut small_px, sw as usize, sh as usize, profile.optics);
        return Some(GlassFrame {
            w: sw,
            h: sh,
            px: small_px,
        });
    }
    let small_bmp = macdock_native::gdiplus::BitmapImage::from_argb_pixels(sw, sh, &small_px)?;
    let result = macdock_native::gdiplus::BitmapImage::new_argb_allocated(width, height)?;
    let g2 = macdock_native::gdiplus::Graphics::from_image(&result)?;
    g2.set_interpolation_high_quality_bicubic();
    g2.draw_image_full(&small_bmp, (0, 0, width, height));
    drop(g2);
    let mut rp = result.read_argb_pixels()?;
    // La vibración va también sobre el resultado final (como el
    // juez, que la aplica al bitmap dibujado y a los tonos).
    macdock_control_center::glass_vibrance_argb(&mut rp);
    apply_optics(&mut rp, width as usize, height as usize, profile.optics);
    Some(GlassFrame {
        w: width,
        h: height,
        px: rp,
    })
}

#[cfg(feature = "test-harness")]
pub(crate) fn capture_lab(fixture_pid: u32, hwnd: Hwnd, dir: &str) -> Option<()> {
    use macdock_native::capture::capture_lab_sample;
    use std::fmt::Write as _;

    let _gdiplus = macdock_native::gdiplus::Token::start()?;
    if fixture_pid == 0
        || win32::window_process_id(hwnd) != fixture_pid
        || win32::window_text(hwnd) != "MacDock v32 - fondo propio Captura"
    {
        eprintln!("CAPTURA: no se encontró el HWND del fondo propio");
        return None;
    }
    let bounds = win32::get_window_rect(hwnd)?;
    if bounds.right - bounds.left < 640 || bounds.bottom - bounds.top < 360 {
        eprintln!("CAPTURA: el fondo propio no cubre la zona de prueba");
        return None;
    }
    let (w, h) = (480, 224);
    let rect_at = |x, y| Rect {
        left: bounds.left + x,
        top: bounds.top + y,
        right: bounds.left + x + w,
        bottom: bounds.top + y + h,
    };
    let rect = rect_at(32, 32);
    let profile = GlassProfile {
        mode: GlassMode::Live,
        ..center_profile(&Config::default())
    };
    let (sw, sh) = (
        (f64::from(w) / profile.divisor) as i32,
        (f64::from(h) / profile.divisor) as i32,
    );
    let mut csv = String::from(
        "Variante,Muestra,Repeticiones,BitBltOStretch_ns,Flush_ns,Lectura_ns,Total_ns,GDIInicio,GDIPico,GDIFin,PixelesDistintos\n",
    );
    let base = capture_lab_sample(hwnd, rect, (w, h), None, false, false, 1).or_else(|| {
        eprintln!("CAPTURA: falló la primera copia GDI");
        None
    })?;
    let mut sample = |name, index, count, size, mode, layered, reuse, rect| {
        let result =
            capture_lab_sample(hwnd, rect, size, mode, layered, reuse, count).or_else(|| {
                eprintln!("CAPTURA: falló {name}, muestra {index}");
                None
            })?;
        let [call, flush, read, total] = result.ns;
        let [before, peak, after] = result.gdi;
        let changed = result
            .pixels
            .iter()
            .zip(&base.pixels)
            .filter(|(a, b)| a != b)
            .count();
        writeln!(csv, "{name},{index},{count},{call},{flush},{read},{total},{before},{peak},{after},{changed}").ok()?;
        Some(result.pixels)
    };
    sample("QPC", 0, 20, (w, h), None, false, false, rect)?;
    sample("Sonda32x24", 0, 60, (32, 24), Some(3), false, false, rect)?;
    sample("Nuevo", 0, 300, (w, h), None, false, false, rect)?;
    sample("Reutilizado", 0, 300, (w, h), None, false, true, rect)?;
    let mut diff = String::from("Muestra,Modo,Pixeles,Distintos\n");
    for index in 0..9 {
        let rect = rect_at(32 + 11 * index, 32 + 9 * (index % 3));
        let pixels = sample("Completo", index, 1, (w, h), None, false, false, rect)?;
        let reference = process_glass(pixels, w, h, &profile, None).or_else(|| {
            eprintln!("CAPTURA: falló la composición GDI+ de referencia, muestra {index}");
            None
        })?;
        for (name, size, mode, layered) in [
            ("HALFTONE", (sw, sh), Some(4), false),
            ("COLORONCOLOR", (sw, sh), Some(3), false),
            ("CAPTUREBLT", (w, h), None, true),
        ] {
            let mut pixels = sample(name, index, 1, size, mode, layered, false, rect)?;
            let processed = if mode.is_some() {
                pixels.iter_mut().for_each(|pixel| *pixel |= 0xff00_0000);
                finish_glass(pixels, sw, sh, w, h, &profile)?
            } else {
                Arc::try_unwrap(process_glass(pixels, w, h, &profile, None)?).ok()?
            };
            let changed = processed
                .px
                .iter()
                .zip(&reference.px)
                .filter(|(a, b)| a != b)
                .count();
            writeln!(diff, "{index},{name},{},{changed}", reference.px.len()).ok()?;
        }
    }
    let dir = std::path::Path::new(dir);
    std::fs::write(dir.join("captura-etapas.csv"), csv).ok()?;
    std::fs::write(dir.join("captura-pixeles.csv"), diff).ok()
}

fn apply_optics(px: &mut [u32], width: usize, height: usize, optics: Optics) {
    if optics.contrast == 50 && optics.reflection == 0 {
        return;
    }
    let contrast = 0.5 + f32::from(optics.contrast) / 100.0;
    for (y, row) in px.chunks_exact_mut(width).enumerate() {
        let reflection =
            f32::from(optics.reflection) * 0.0025 * (1.0 - 2.0 * y as f32 / height as f32).max(0.0);
        for p in row {
            let channel = |shift: u32| {
                let centered = (((*p >> shift) & 255) as f32 - 128.0) * contrast + 128.0;
                (centered + (255.0 - centered) * reflection)
                    .round()
                    .clamp(0.0, 255.0) as u32
            };
            *p = 0xFF00_0000 | channel(16) << 16 | channel(8) << 8 | channel(0);
        }
    }
}

pub fn optics(cfg: &Config, surface: Surface) -> Optics {
    cfg.glass_surfaces[surface as usize]
}

pub fn mode(cfg: &Config, surface: Surface) -> GlassMode {
    if crate::game_mode::effects().static_glass {
        return GlassMode::Static;
    }
    let opt = optics(cfg, surface);
    match surface {
        Surface::Center => {
            GlassMode::effective(opt.mode.or(cfg.centro_perfil_vidrio), cfg.centro_vidrio)
        }
        Surface::Launcher => {
            GlassMode::effective(opt.mode.or(cfg.lanzador_perfil_vidrio), cfg.lanzador_vidrio)
        }
        _ => opt.mode.unwrap_or(GlassMode::Static),
    }
}

pub(crate) fn center_profile(cfg: &Config) -> GlassProfile {
    let optics = optics(cfg, Surface::Center);
    let amount = (f64::from(cfg.centro_vidrio_desenfoque.clamp(0, 100)) / 100.0
        * (0.5 + f64::from(optics.intensity) / 100.0))
        .min(1.0);
    GlassProfile {
        mode: mode(cfg, Surface::Center),
        divisor: 1.0 + 7.0 * amount * amount,
        blur_radius: 0,
        blur_passes: 0,
        upscale: true,
        saturation: 1.0,
        optics,
    }
}

pub struct Layer {
    hwnd: Hwnd,
    optics: Optics,
    source: Option<Rect>,
    frame: Option<BitmapImage>,
    pixels: Option<Arc<GlassFrame>>,
    stream: CaptureStream,
    rx: Option<PendingCapture>,
    due: Instant,
    dock_band: Option<DockBand>,
}

struct DockBand {
    tint: u32,
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    row: Vec<u32>,
}

impl DockBand {
    fn compose(frame: &BitmapImage, source: Rect, tint: u32) -> Option<Self> {
        let width = source.right - source.left;
        let height = source.bottom - source.top;
        let bitmap = BitmapImage::new_pargb_allocated(width, height)?;
        let view = Canvas::from_image(&bitmap)?;
        view.set_interpolation_bilinear();
        view.graphics()
            .draw_image_full(frame, (0, 0, width, height));
        drop(view);
        let mut pixels = bitmap.read_pargb_pixels()?;
        let opacity = tint >> 24;
        for pixel in &mut pixels {
            let channel = |shift: u32| {
                let old = (*pixel >> shift) & 255;
                let tone = (tint >> shift) & 255;
                ((old * (255 - opacity) + tone * opacity + 127) / 255) << shift
            };
            *pixel = 0xff00_0000 | channel(16) | channel(8) | channel(0);
        }
        Some(Self {
            tint,
            width: width as usize,
            height: height as usize,
            pixels,
            row: Vec::new(),
        })
    }

    fn paint(&mut self, surface: &macdock_native::LayeredSurface, rect: RectF, radius: f32) {
        let top = (rect.y - 0.5).ceil() as i32;
        let bottom = (rect.y + rect.height - 0.5).ceil() as i32;
        let radius = radius.min(rect.width * 0.5).min(rect.height * 0.5);
        // El fondo congelado queda fijo; al crecer la barra se prolongan sus bordes.
        let origin = (surface.width() - self.width as i32) / 2;
        self.row.resize(surface.width() as usize, 0);
        for y in top.max(0)..bottom.min(surface.height()) {
            let offset = y as f32 + 0.5 - rect.y;
            let curve = (radius - offset.min(rect.height - offset)).max(0.0);
            let inset = radius - (radius * radius - curve * curve).max(0.0).sqrt();
            let left = ((rect.x + inset - 0.5).ceil() as i32).clamp(0, surface.width());
            let right =
                ((rect.x + rect.width - inset - 0.5).ceil() as i32).clamp(left, surface.width());
            if left == right {
                continue;
            }
            let source_y = ((y - top) as usize).min(self.height - 1);
            let source = &self.pixels[source_y * self.width..][..self.width];
            let begin = (left - origin).clamp(0, self.width as i32) as usize;
            let end = (right - origin).clamp(0, self.width as i32) as usize;
            let pad = (origin - left).clamp(0, right - left) as usize;
            let row = &mut self.row[..(right - left) as usize];
            let (before, rest) = row.split_at_mut(pad);
            let (middle, after) = rest.split_at_mut(end - begin);
            before.fill(source[0]);
            middle.copy_from_slice(&source[begin..end]);
            after.fill(source[self.width - 1]);
            surface.write_argb_region(
                Rect {
                    left,
                    top: y,
                    right,
                    bottom: y + 1,
                },
                row,
            );
        }
    }
}

impl Layer {
    pub fn preview(optics: Optics) -> Option<Self> {
        let mode = optics.mode.unwrap_or(GlassMode::Static);
        if mode == GlassMode::Static {
            return None;
        }
        let profile = GlassProfile {
            mode,
            divisor: 1.0,
            blur_radius: i32::from(optics.intensity) / 15,
            blur_passes: 2,
            upscale: false,
            saturation: 1.0,
            optics,
        };
        let background = (0..48 * 32)
            .map(|i| {
                let (x, y) = (i % 48, i / 48);
                match ((x / 12) + (y / 8)) % 4 {
                    0 => 0xffef_d4b0,
                    1 => 0xff83_aec3,
                    2 => 0xffb8_caa0,
                    _ => 0xff57_637d,
                }
            })
            .collect();
        let pixels = process_glass(background, 48, 32, &profile, None)?;
        let frame = BitmapImage::from_argb_pixels(pixels.w, pixels.h, &pixels.px)?;
        Some(Self {
            hwnd: 0,
            optics,
            source: None,
            frame: Some(frame),
            pixels: Some(pixels),
            stream: CaptureStream::default(),
            rx: None,
            due: Instant::now(),
            dock_band: None,
        })
    }

    pub fn apply(slot: &mut Option<Box<Self>>, cfg: &Config, surface: Surface, hwnd: Hwnd) {
        let mode = mode(cfg, surface);
        let optics = Optics {
            mode: Some(mode),
            ..optics(cfg, surface)
        };
        Self::apply_style(slot, optics, hwnd);
    }

    pub fn apply_style(slot: &mut Option<Box<Self>>, optics: Optics, hwnd: Hwnd) {
        let mode = optics.mode.unwrap_or(GlassMode::Static);
        if mode == GlassMode::Static || crate::game_mode::effects().static_glass {
            if slot.take().is_some() {
                win32::set_window_display_affinity(hwnd, 0);
            }
            return;
        }
        if slot.as_ref().is_some_and(|old| old.optics == optics) {
            return;
        }
        if win32::set_window_display_affinity(hwnd, 0x11) {
            *slot = Some(Box::new(Self {
                hwnd,
                optics,
                source: None,
                frame: None,
                pixels: None,
                stream: CaptureStream::default(),
                rx: None,
                due: Instant::now(),
                dock_band: None,
            }));
        } else {
            *slot = None;
        }
    }

    pub fn tick(&mut self, rect: Option<Rect>) -> bool {
        self.tick_dock(rect, false)
    }

    pub(crate) fn has_frame(&self) -> bool {
        self.frame.is_some()
    }

    pub(crate) fn tick_frozen(&mut self, rect: Rect) -> bool {
        if crate::game_mode::effects().static_glass {
            return self.tick(None);
        }
        if self.has_frame() {
            self.rx = None;
            false
        } else {
            self.tick(self.source.or(Some(rect)))
        }
    }

    pub(crate) fn tick_dock(&mut self, rect: Option<Rect>, refresh: bool) -> bool {
        let profile = GlassProfile {
            mode: self.optics.mode.unwrap_or(GlassMode::Static),
            divisor: 6.0,
            blur_radius: i32::from(self.optics.intensity) / 15,
            blur_passes: 2,
            upscale: false,
            saturation: 1.0,
            optics: self.optics,
        };
        self.tick_profile_inner(rect, profile, refresh)
    }

    pub(crate) fn tick_profile(&mut self, rect: Option<Rect>, profile: GlassProfile) -> bool {
        self.tick_profile_inner(rect, profile, false)
    }

    pub(crate) fn restart_live_capture(&mut self) {
        if self.optics.mode == Some(GlassMode::Live) {
            self.rx = None;
            self.stream = CaptureStream::default();
            self.due = Instant::now();
        }
    }

    fn tick_profile_inner(
        &mut self,
        rect: Option<Rect>,
        profile: GlassProfile,
        refresh: bool,
    ) -> bool {
        let rect = rect.filter(|_| !crate::game_mode::effects().static_glass);
        let changed_rect = self.source != rect;
        if changed_rect {
            self.source = rect;
            self.frame = None;
            self.pixels = None;
            self.dock_band = None;
            self.rx = None;
            self.due = Instant::now();
        }
        let Some(rect) = rect else {
            if changed_rect {
                self.stream = CaptureStream::default();
            }
            return changed_rect;
        };
        let mut changed = changed_rect;
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(Some(frame)) => {
                    self.due = Instant::now() + rx.interval();
                    if !self
                        .pixels
                        .as_ref()
                        .is_some_and(|old| Arc::ptr_eq(old, &frame) || old.px == frame.px)
                    {
                        if let Some(bitmap) =
                            BitmapImage::from_argb_pixels(frame.w, frame.h, &frame.px)
                        {
                            self.frame = Some(bitmap);
                            self.pixels = Some(frame);
                            self.dock_band = None;
                            changed = true;
                        } else {
                            self.due = Instant::now() + CAPTURE_RETRY;
                        }
                    }
                    self.rx = None;
                }
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.due = Instant::now() + CAPTURE_RETRY;
                }
                Err(mpsc::TryRecvError::Empty) => return changed,
            }
        }
        if refresh
            || (Instant::now() >= self.due
                || profile.mode == GlassMode::Live && self.stream.hinted())
                && self.needs_capture()
        {
            self.rx = Some(self.stream.request(self.hwnd, rect, profile));
            self.due = Instant::now() + Duration::from_secs(1);
        }
        changed
    }

    fn needs_capture(&self) -> bool {
        self.source.is_some()
            && match self.optics.mode {
                Some(GlassMode::Live) => true,
                Some(GlassMode::Frosted) => self.frame.is_none(),
                _ => false,
            }
    }

    pub fn wake(&self) -> Option<u64> {
        if crate::game_mode::effects().static_glass {
            return None;
        }
        if self.rx.is_some() {
            Some(50)
        } else if self.needs_capture() {
            Some(
                if self.optics.mode == Some(GlassMode::Live) && self.stream.hinted() {
                    Instant::now()
                } else {
                    self.due
                }
                .saturating_duration_since(Instant::now())
                .as_millis()
                .max(1) as u64,
            )
        } else {
            None
        }
    }

    pub fn draw(&self, canvas: &Canvas, rect: RectF, corners: f32, tint: u32) {
        self.draw_tinted(canvas, rect, corners, self.tinted_color(tint));
    }

    fn tinted_color(&self, tint: u32) -> u32 {
        let tint_base = if self.optics.mode == Some(GlassMode::Live) {
            205
        } else {
            230
        };
        let opacity = tint_base - u32::from(self.optics.intensity);
        (tint & 0x00FF_FFFF) | (opacity << 24)
    }

    pub(crate) fn draw_frozen_dock(
        &mut self,
        surface: &macdock_native::LayeredSurface,
        rect: RectF,
        corners: f32,
        tint: u32,
    ) -> bool {
        let tint = self.tinted_color(tint);
        if self.dock_band.as_ref().is_none_or(|band| band.tint != tint) {
            self.dock_band = self
                .source
                .zip(self.frame.as_ref())
                .and_then(|(source, frame)| DockBand::compose(frame, source, tint));
        }
        let Some(band) = self.dock_band.as_mut() else {
            return false;
        };
        band.paint(surface, rect, corners);
        true
    }

    pub(crate) fn release_dock_band(&mut self) {
        self.dock_band = None;
    }

    pub(crate) fn draw_tinted(&self, canvas: &Canvas, rect: RectF, corners: f32, tint: u32) {
        let Some(frame) = &self.frame else { return };
        let clip = canvas.save();
        if let Some(path) = canvas.rounded_rect_path(rect, corners) {
            canvas.clip_path_intersect(&path);
            canvas.draw_image_rect_f(frame, rect);
            canvas.fill_rect_f(tint, rect.x, rect.y, rect.width, rect.height);
        }
        canvas.restore(clip);
    }
}

pub(crate) fn draw_preview(
    canvas: &Canvas,
    rect: RectF,
    radius: f32,
    cfg: &Config,
    surface: Surface,
    light: bool,
) {
    let tint = if light { 0xfff0_f0f0 } else { 0xff28_2828 };
    canvas.fill_rounded_rect(tint, rect, radius);
    let profile = Optics {
        mode: Some(mode(cfg, surface)),
        ..optics(cfg, surface)
    };
    if let Some(layer) = Layer::preview(profile) {
        layer.draw(canvas, rect, radius, tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_dock_band_keeps_rounded_corners_and_reuses_the_row() {
        let surface = macdock_native::LayeredSurface::create(0, 16, 8).unwrap();
        let pixels = [0xff22_2222, 0xff44_4444, 0xff66_6666, 0xff88_8888];
        let mut band = DockBand {
            tint: 0,
            width: pixels.len(),
            height: 1,
            pixels: pixels.to_vec(),
            row: Vec::new(),
        };
        let rect = RectF {
            x: 2.0,
            y: 1.0,
            width: 12.0,
            height: 6.0,
        };
        band.paint(&surface, rect, 3.0);
        let row = band.row.as_ptr();
        band.paint(&surface, rect, 3.0);
        assert_eq!(row, band.row.as_ptr());
        let (_, _, dib) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        assert_eq!(&dib[..16], &[0; 16]);
        assert_eq!(dib[16 + 2], 0);
        assert_eq!(&dib[3 * 16 + 6..3 * 16 + 10], &pixels);
        assert_eq!(dib[3 * 16 + 2], pixels[0]);
        assert_eq!(dib[3 * 16 + 13], pixels[3]);
    }

    #[test]
    fn glass_keeps_the_fallback_until_the_first_frame_and_respects_rounded_bounds() {
        let backgrounds = [
            vec![0xfff8_f8f8; 64],
            vec![0xff08_0808; 64],
            (0..64)
                .map(|i| {
                    if (i / 8 + i % 8) % 2 == 0 {
                        0xff00_0000
                    } else {
                        0xffff_ffff
                    }
                })
                .collect(),
            (0..64).map(|i| 0xff10_2040 + i * 0x0003_0201).collect(),
        ];
        for scale in [1.0, 1.25, 1.5] {
            let width = (72.0 * scale) as i32;
            let height = (40.0 * scale) as i32;
            let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
            let canvas = Canvas::from_hdc(surface.dc()).unwrap();
            let bounds = RectF {
                x: 4.0 * scale,
                y: 4.0 * scale,
                width: 64.0 * scale,
                height: 32.0 * scale,
            };
            let radius = 12.0 * scale;
            let fallback = 0xff63_676b;
            let rect = Rect {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            };
            for mode in [GlassMode::Frosted, GlassMode::Live] {
                for background in &backgrounds {
                    let (tx, rx) = mpsc::channel();
                    let mut layer = Layer {
                        hwnd: 0,
                        optics: Optics {
                            mode: Some(mode),
                            ..Default::default()
                        },
                        source: Some(rect),
                        frame: None,
                        pixels: None,
                        stream: CaptureStream::default(),
                        rx: Some(PendingCapture {
                            rx,
                            _active: Arc::new(()),
                            interval_ms: Arc::new(AtomicU64::new(250)),
                        }),
                        due: Instant::now(),
                        dock_band: None,
                    };
                    let render = |layer: &Layer| {
                        canvas.clear(0, width, height);
                        canvas.fill_rounded_rect(fallback, bounds, radius);
                        layer.draw(&canvas, bounds, radius, fallback);
                        macdock_native::capture::bitmap_to_argb(surface.dib_handle())
                            .unwrap()
                            .2
                    };
                    let before = render(&layer);
                    assert!(!layer.tick(Some(rect)));
                    tx.send(Some(Arc::new(GlassFrame {
                        w: 8,
                        h: 8,
                        px: background.clone(),
                    })))
                    .unwrap();
                    assert!(layer.tick(Some(rect)));
                    let after = render(&layer);
                    if mode == GlassMode::Frosted {
                        assert_eq!(layer.wake(), None);
                    }
                    let center = (height / 2 * width + width / 2) as usize;
                    assert_eq!(before[center], fallback);
                    assert_ne!(after[center], before[center]);
                    assert!(after
                        .iter()
                        .zip(before)
                        .all(|(actual, base)| base != 0 || *actual == 0));
                }
            }
        }
    }

    #[test]
    fn frosted_capture_retries_a_missing_first_frame_then_sleeps_without_source() {
        let rect = Rect {
            left: 0,
            top: 0,
            right: 50,
            bottom: 40,
        };
        let (tx, rx) = mpsc::channel();
        tx.send(None).unwrap();
        let mut layer = Layer {
            hwnd: 0,
            optics: Optics {
                mode: Some(GlassMode::Frosted),
                ..Default::default()
            },
            source: Some(rect),
            frame: None,
            pixels: None,
            stream: CaptureStream::default(),
            rx: Some(PendingCapture {
                rx,
                _active: Arc::new(()),
                interval_ms: Arc::new(AtomicU64::new(250)),
            }),
            due: Instant::now(),
            dock_band: None,
        };
        assert!(!layer.tick(Some(rect)));
        assert!(layer.wake().is_some_and(|ms| ms > 1_000));
        assert!(layer.tick(None));
        assert_eq!(layer.wake(), None);
    }

    #[test]
    fn live_capture_backs_off_after_a_failed_frame() {
        let rect = Rect {
            left: 0,
            top: 0,
            right: 50,
            bottom: 40,
        };
        let (tx, rx) = mpsc::channel();
        tx.send(None).unwrap();
        let mut layer = Layer {
            hwnd: 0,
            optics: Optics {
                mode: Some(GlassMode::Live),
                ..Default::default()
            },
            source: Some(rect),
            frame: None,
            pixels: None,
            stream: CaptureStream::default(),
            rx: Some(PendingCapture {
                rx,
                _active: Arc::new(()),
                interval_ms: Arc::new(AtomicU64::new(250)),
            }),
            due: Instant::now(),
            dock_band: None,
        };
        assert!(!layer.tick(Some(rect)));
        assert!(layer.wake().is_some_and(|delay| delay > 1000));
        assert!(layer.tick(None));
        assert_eq!(layer.wake(), None);
    }

    #[test]
    fn saturation_identity_and_gray() {
        let mut px = vec![0xFFC83C28u32, 0xFF102030];
        let orig = px.clone();
        adjust_saturation(&mut px, 1.0);
        assert_eq!(px, orig);
        adjust_saturation(&mut px, 0.0);
        for p in &px {
            let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
            assert_eq!(r, g);
            assert_eq!(g, b);
        }
    }

    #[test]
    fn settings_preview_distinguishes_all_profiles_in_both_themes() {
        let surface = macdock_native::LayeredSurface::create(0, 120, 80).unwrap();
        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
        for light in [true, false] {
            let images = [1, 2, 3].map(|mode| {
                canvas.clear(0, 120, 80);
                let cfg = Config::parse(&format!("Vidrio.Dock={mode},50,50,0\n"));
                draw_preview(
                    &canvas,
                    RectF {
                        x: 0.0,
                        y: 0.0,
                        width: 120.0,
                        height: 80.0,
                    },
                    10.0,
                    &cfg,
                    Surface::Dock,
                    light,
                );
                macdock_native::capture::bitmap_to_argb(surface.dib_handle())
                    .unwrap()
                    .2
            });
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                let difference: u32 = images[a]
                    .iter()
                    .zip(&images[b])
                    .map(|(&p, &q)| {
                        [0, 8, 16]
                            .into_iter()
                            .map(|shift| ((p >> shift) & 255).abs_diff((q >> shift) & 255))
                            .sum::<u32>()
                    })
                    .sum();
                assert!(difference > 3 * 120 * 80, "light={light}, perfiles={a}/{b}");
            }
        }
    }

    #[test]
    fn static_profile_never_captures() {
        let profile = GlassProfile {
            mode: GlassMode::Static,
            divisor: 4.0,
            blur_radius: 2,
            blur_passes: 2,
            upscale: true,
            saturation: 1.0,
            optics: Optics::default(),
        };
        let rect = macdock_native::Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert!(CaptureStream::default()
            .request(0, rect, profile)
            .try_recv()
            .unwrap()
            .is_none());
    }

    #[test]
    fn dropped_request_does_not_capture() {
        let (tx, queue) = mpsc::channel();
        let (reply, rx) = mpsc::channel();
        let pending = PendingCapture {
            rx,
            _active: Arc::new(()),
            interval_ms: Arc::new(AtomicU64::new(250)),
        };
        tx.send(CaptureRequest {
            hwnd: 0,
            rect: Rect {
                left: 0,
                top: 0,
                right: 32,
                bottom: 32,
            },
            profile: GlassProfile {
                mode: GlassMode::Live,
                divisor: 4.0,
                blur_radius: 2,
                blur_passes: 2,
                upscale: false,
                saturation: 1.0,
                optics: Optics::default(),
            },
            reply,
            active: Arc::downgrade(&pending._active),
            previous: None,
            interval_ms: Arc::clone(&pending.interval_ms),
            reset_cadence: false,
        })
        .unwrap();
        drop(pending);
        drop(tx);
        capture_worker(
            queue,
            |_| panic!("se intentó una captura cancelada"),
            |_| Vec::new(),
        );
    }

    #[test]
    fn shared_worker_spaces_separate_capture_regions() {
        let (tx, queue) = mpsc::channel();
        let mut pending = Vec::new();
        let profile = GlassProfile {
            mode: GlassMode::Live,
            divisor: 4.0,
            blur_radius: 2,
            blur_passes: 2,
            upscale: false,
            saturation: 1.0,
            optics: Optics::default(),
        };
        for left in [0, 10_000] {
            let (reply, rx) = mpsc::channel();
            let active = Arc::new(());
            let interval_ms = Arc::new(AtomicU64::new(250));
            tx.send(CaptureRequest {
                hwnd: 0,
                rect: Rect {
                    left,
                    top: 0,
                    right: left + 32,
                    bottom: 32,
                },
                profile,
                reply,
                active: Arc::downgrade(&active),
                previous: None,
                interval_ms: Arc::clone(&interval_ms),
                reset_cadence: false,
            })
            .unwrap();
            pending.push(PendingCapture {
                rx,
                _active: active,
                interval_ms,
            });
        }
        drop(tx);
        let times = std::cell::RefCell::new(Vec::new());
        capture_worker(
            queue,
            |_| {
                times.borrow_mut().push(Instant::now());
                None
            },
            |_| Vec::new(),
        );
        let times = times.into_inner();
        assert_eq!(times.len(), 2);
        assert!(times[1] - times[0] >= Duration::from_millis(250));
        assert!(pending
            .iter()
            .all(|request| request.try_recv().unwrap().is_none()));
    }

    #[test]
    fn unchanged_reduced_background_reuses_the_processed_frame() {
        let surface = macdock_native::LayeredSurface::create(0, 16, 16).unwrap();
        let _canvas = Canvas::from_hdc(surface.dc()).unwrap();
        let previous = Mutex::new(None);
        let profile = GlassProfile {
            mode: GlassMode::Live,
            divisor: 2.0,
            blur_radius: 1,
            blur_passes: 2,
            upscale: false,
            saturation: 1.0,
            optics: Optics::default(),
        };
        let render =
            |color| process_glass(vec![color; 256], 16, 16, &profile, Some(&previous)).unwrap();
        let first = render(0xff00_0000);
        assert!(Arc::ptr_eq(&first, &render(0xff00_0000)));
        assert!(!Arc::ptr_eq(&first, &render(0xff00_00ff)));
    }

    #[test]
    fn unchanged_probes_back_off_and_changed_or_missing_probes_capture() {
        let surface = macdock_native::LayeredSurface::create(0, 16, 16).unwrap();
        let _canvas = Canvas::from_hdc(surface.dc()).unwrap();
        let rect = Rect {
            left: 0,
            top: 0,
            right: 16,
            bottom: 16,
        };
        let profile = GlassProfile {
            mode: GlassMode::Live,
            divisor: 2.0,
            blur_radius: 1,
            blur_passes: 2,
            upscale: false,
            saturation: 1.0,
            optics: Optics::default(),
        };
        let history = Arc::new(Mutex::new(None));
        let original = process_glass(vec![0; 256], 16, 16, &profile, Some(&history)).unwrap();
        history.lock().unwrap().as_mut().unwrap().probe = Some((rect, vec![0]));
        let (tx, queue) = mpsc::channel();
        let mut pending = Vec::new();
        for _ in 0..10 {
            let (reply, rx) = mpsc::channel();
            let active = Arc::new(());
            let interval_ms = Arc::new(AtomicU64::new(250));
            tx.send(CaptureRequest {
                hwnd: 0,
                rect,
                profile,
                reply,
                active: Arc::downgrade(&active),
                previous: Some(Arc::clone(&history)),
                interval_ms: Arc::clone(&interval_ms),
                reset_cadence: false,
            })
            .unwrap();
            pending.push(PendingCapture {
                rx,
                _active: active,
                interval_ms,
            });
        }
        drop(tx);
        let checks = std::cell::Cell::new(0);
        let captures = std::cell::Cell::new(0);
        capture_worker(
            queue,
            |_| {
                captures.set(captures.get() + 1);
                Some((16, 16, vec![255; 256]))
            },
            |rects| {
                assert_eq!(rects.len(), 10);
                checks.set(rects.len());
                (0..rects.len())
                    .map(|i| (i < 9).then(|| vec![u32::from(i == 8)]))
                    .collect()
            },
        );
        assert_eq!(checks.get(), 10);
        assert_eq!(captures.get(), 1);
        let idle: Vec<_> = pending[..8]
            .iter()
            .map(|r| r.interval().as_millis())
            .collect();
        assert_eq!(idle, [250, 250, 250, 1000, 1000, 1000, 1000, 5000]);
        for reply in &pending[..8] {
            assert!(Arc::ptr_eq(&original, &reply.try_recv().unwrap().unwrap()));
        }
        assert_eq!(pending[8].interval(), Duration::from_millis(250));
        assert!(!Arc::ptr_eq(
            &original,
            &pending[8].try_recv().unwrap().unwrap()
        ));
        assert!(pending[9].try_recv().unwrap().is_some());
        assert_eq!(pending[9].interval(), Duration::from_millis(1000));
    }

    #[test]
    fn live_interval_slows_sustained_changes_without_delaying_a_first_change() {
        assert_eq!(live_interval(0, 1), 250);
        assert_eq!(live_interval(0, LIVE_BURST_CHANGES), LIVE_CHANGING_MS);
        assert_eq!(live_interval(3, LIVE_BURST_CHANGES), LIVE_CHANGING_MS);
        assert_eq!(live_interval(8, 0), 5000);
    }

    #[test]
    fn changing_surfaces_keep_the_published_global_capture_period() {
        let now = Instant::now();
        let mut cadence = CaptureCadence::new(now);
        let completed = now + Duration::from_millis(20);
        cadence.started(now);
        cadence.completed(completed);
        assert_eq!(cadence.ready(false), completed + Duration::from_millis(250));
        assert_eq!(live_interval(0, LIVE_BURST_CHANGES), 1000);
    }

    #[test]
    fn urgent_capture_bypasses_regular_wait_but_keeps_the_global_cap() {
        let now = Instant::now();
        let mut cadence = CaptureCadence::new(now);
        cadence.started(now);
        cadence.completed(now);
        assert_eq!(cadence.ready(false), now + CAPTURE_INTERVAL);
        assert_eq!(cadence.ready(true), now);
        for _ in 0..3 {
            cadence.started(now);
        }
        let cap = now + Duration::from_secs(1);
        assert_eq!(cadence.ready(true), cap);
        assert_eq!(cadence.ready(false), cap);
    }

    #[test]
    fn crop_rejects_out_of_bounds_and_overflowing_rectangles() {
        let capture = Rect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 2,
        };
        let pixels = [1, 2, 3, 4];
        assert_eq!(crop(capture, 2, &pixels, capture), Some(pixels.to_vec()));
        assert!(crop(
            capture,
            2,
            &pixels,
            Rect {
                right: 3,
                ..capture
            }
        )
        .is_none());
        assert!(crop(
            capture,
            2,
            &pixels,
            Rect {
                bottom: 3,
                ..capture
            }
        )
        .is_none());
        assert!(crop(
            capture,
            2,
            &pixels,
            Rect {
                left: i32::MIN,
                ..capture
            }
        )
        .is_none());
    }

    #[test]
    fn nearby_surfaces_share_one_capture_with_source_coordinates() {
        let original = Rect {
            left: -4,
            top: 18,
            right: 0,
            bottom: 21,
        };
        let tile = Rect {
            left: -3,
            top: 19,
            right: -1,
            bottom: 21,
        };
        assert_eq!(batch_union(original, tile), Some(original));
        assert_eq!(
            crop(original, 4, &(0..12).collect::<Vec<_>>(), tile),
            Some(vec![5, 6, 9, 10])
        );
        let distant = Rect {
            left: 4000,
            top: 4000,
            right: 4020,
            bottom: 4020,
        };
        assert_eq!(batch_union(original, distant), None);
    }

    #[test]
    fn initial_modes_preserve_static_surfaces_and_legacy_preferences() {
        let cfg = Config::parse("CentroPerfilVidrio=2\nVidrio.barra=3,80,65,12\n");
        for surface in [Surface::Dock, Surface::Island] {
            assert_eq!(mode(&cfg, surface), GlassMode::Static);
        }
        assert_eq!(mode(&cfg, Surface::Center), GlassMode::Frosted);
        assert_eq!(mode(&cfg, Surface::Bar), GlassMode::Live);
        assert_eq!(
            Config::parse(&cfg.to_ini_text()).glass_surfaces,
            cfg.glass_surfaces
        );
        let mut texels = [0xFF606060, 0xFF606060];
        apply_optics(&mut texels, 1, 2, optics(&cfg, Surface::Bar));
        assert!(texels[0] > texels[1]);
    }
}
