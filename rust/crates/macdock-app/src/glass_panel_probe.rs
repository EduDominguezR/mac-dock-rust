use crate::glass_engine::{bench_counters, mode, GlassMode};
use macdock_core::glass::Surface;
use macdock_native::{win32, Hwnd};
use macdock_render::FrameStats;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use std::time::{Duration, Instant};

static PAINTS: Mutex<Option<FrameStats>> = Mutex::new(None);

pub(crate) fn painted(started: Instant) {
    if let Some(stats) = PAINTS.lock().unwrap().as_mut() {
        stats.push(started.elapsed().as_secs_f64() * 1000.0);
    }
}

fn foreground_owned() -> bool {
    win32::window_process_id(win32::foreground_window()) == std::process::id()
}

fn sample(hwnd: Hwnd, hover: bool) -> Option<([u64; 7], FrameStats)> {
    let bounds = win32::get_window_rect(hwnd)?;
    *PAINTS.lock().unwrap() = Some(FrameStats::new());
    let start = bench_counters();
    for index in 0..120 {
        if !foreground_owned() || !win32::is_window_visible(hwnd) {
            break;
        }
        if hover {
            let w = bounds.right - bounds.left;
            let h = bounds.bottom - bounds.top;
            let x = w * (1 + index % 8) / 9;
            let y = h * (1 + index / 8) / 16;
            if !macdock_native::post_message(hwnd, 0x0200, 0, ((y << 16) | x) as isize) {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(16));
        if index == 119 && foreground_owned() {
            let end = bench_counters();
            let stats = PAINTS.lock().unwrap().take()?;
            return Some((std::array::from_fn(|i| end[i] - start[i]), stats));
        }
    }
    PAINTS.lock().unwrap().take();
    None
}

fn compare(
    title: &str,
    class: &str,
    profile: GlassMode,
    scale: f32,
    open: impl FnOnce(&AtomicBool),
) -> Option<(String, bool)> {
    let finished = AtomicBool::new(false);
    let before = bench_counters();
    std::thread::scope(|scope| {
        let sampler = scope.spawn(|| {
            let started = Instant::now();
            let mut window = None;
            while started.elapsed() < Duration::from_secs(5) {
                window = crate::owned_test_window(class).filter(|_| foreground_owned());
                if window.is_some() || finished.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(16));
            }
            let result = window.and_then(|hwnd| {
                std::thread::sleep(Duration::from_millis(800));
                let warm = bench_counters();
                let (idle, idle_paints) = sample(hwnd, false)?;
                let (hover, hover_paints) = sample(hwnd, true)?;
                let dpi = (96.0 * scale).round() as u32;
                let line = format!(
                    "{title} {profile:?}: reposo={idle:?}; hover={hover:?}\n  pintura reposo: {}\n  pintura hover: {}",
                    idle_paints.summary_line(f64::from(scale), dpi),
                    hover_paints.summary_line(f64::from(scale), dpi),
                );
                let ok = match profile {
                    GlassMode::Static => hover[0] == 0 && hover[2] == 0 && hover[5] == 0,
                    GlassMode::Frosted => {
                        warm[2] > before[2] && idle[0] == 0 && hover[0] == 0 && hover[5] == 0
                    }
                    GlassMode::Live => warm[2] > before[2] && hover[0] <= idle[0] + 8,
                };
                Some((line, ok))
            });
            finished.store(true, Ordering::Relaxed);
            result
        });
        open(&finished);
        finished.store(true, Ordering::Relaxed);
        sampler.join().ok().flatten()
    })
}

pub(crate) fn run(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let mut cfg = crate::load_or_create_config(data_dir);
    cfg.centro_estilo = 1;
    let (_, _, _, _, scale) = crate::primary_work();
    let screen = crate::primary_bounds();
    let light = macdock_native::registry::system_uses_light_theme();
    if std::env::var_os("MACDOCK_TEST_MIXER_WARMUPS").is_some() {
        return i32::from(!crate::volume_popup::live_warmups(&cfg, light, data_dir));
    }
    let Some(anchor) = macdock_native::window::LayeredWindow::create_opaque(
        "MacDockPanelProbe",
        "",
        screen.0 + screen.2 / 2,
        screen.1 + 4,
        8,
        8,
        Box::new(|_, _, _, _| None),
    ) else {
        return 1;
    };
    let launcher = compare(
        "Lanzador",
        "MacDockLauncher",
        mode(&cfg, Surface::Launcher),
        scale,
        |done| {
            crate::launcher_window::run_launcher_window(
                data_dir,
                &|| done.load(Ordering::Relaxed),
                &|| {},
                &|| false,
                &|| false,
            );
        },
    );
    let center_profile = mode(&cfg, Surface::Center);
    let center = compare(
        "Centro de Control",
        "MacDockCentro",
        center_profile,
        scale,
        |done| {
            let mut center_cfg = cfg.clone();
            crate::centro_window::run_centro_window(
                &mut center_cfg,
                scale,
                light,
                (screen.0 + screen.2 - 10, screen.1 + 40),
                true,
                screen,
                &[],
                &|| done.load(Ordering::Relaxed),
                data_dir,
                &|| false,
                &|| {},
                &|| false,
            );
        },
    );
    anchor.show_no_activate();
    anchor.activate();
    let popup = compare(
        "Volumen por aplicación",
        "MacDockAppVolume",
        center_profile,
        scale,
        |done| {
            crate::volume_popup::run_glass_hover(&cfg, light, done);
        },
    );
    let mut ok = true;
    let mut report = String::from(
        "solicitudes,sondas,capturas,procesados,captura_us,desenfoques,desenfoque_us\n",
    );
    for (title, result) in [
        ("Lanzador", launcher),
        ("Centro de Control", center),
        ("Volumen por aplicación", popup),
    ] {
        if let Some((line, passed)) = result {
            report.push_str(&format!("{line}; aprobado={passed}\n"));
            ok &= passed;
        } else {
            report.push_str(&format!("{title}: muestra incompleta\n"));
            ok = false;
        }
    }
    let path = std::path::Path::new(data_dir).join("hover-paneles.txt");
    i32::from(std::fs::write(path, report).is_err() || !ok)
}
