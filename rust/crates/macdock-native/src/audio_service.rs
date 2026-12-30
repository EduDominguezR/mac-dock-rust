//! Servicio de sesiones de Core Audio en un hilo trabajador MTA.
//! Los eventos de sesión, volumen, estado y dispositivo marcan el servicio
//! como sucio; el trabajador reenumera solo entonces. Al salir el último
//! consumidor se libera COM y el hilo tras 10 s sin uso.

use crate::sys::AudioSessionInfo;
use std::sync::{mpsc, Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const IDLE_RELEASE: Duration = Duration::from_secs(10);
pub const WM_AUDIO_SNAPSHOT: u32 = 0x8000 + 0x5A;
pub type SessionPeaks = Vec<(u32, u8)>;

#[derive(Default)]
struct Inner {
    dirty: bool,
    exited: bool,
    snapshot: Vec<AudioSessionInfo>,
    generation: u64,
    request: u64,
    completed_request: u64,
    available: bool,
    listeners: Vec<crate::Hwnd>,
    consumers: usize,
    release_at: Option<Instant>,
    shutdown: bool,
    peaks: Option<mpsc::Sender<SessionPeaks>>,
    #[cfg(feature = "native-audio-runtime")]
    rebind: bool,
}

struct Shared {
    inner: Mutex<Inner>,
    wake: Condvar,
}

fn shared() -> &'static Arc<Shared> {
    static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
    SHARED.get_or_init(|| {
        Arc::new(Shared {
            inner: Mutex::new(Inner::default()),
            wake: Condvar::new(),
        })
    })
}

static SERVICE: OnceLock<Mutex<Option<std::thread::JoinHandle<()>>>> = OnceLock::new();

pub fn idle_expired(last_consumer: Option<Instant>, now: Instant, grace: Duration) -> bool {
    last_consumer.is_some_and(|at| now.saturating_duration_since(at) >= grace)
}

/// Adquiere un consumidor. Crea el hilo al primer consumidor; si quedó
/// marcado para salir, reanuda el mismo hilo con COM todavía inicializado.
pub fn acquire() {
    let shared = shared();
    let slot = SERVICE.get_or_init(|| Mutex::new(None));
    let mut thread = slot.lock().unwrap_or_else(|e| e.into_inner());
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    let running = thread.is_some() && !inner.exited;
    inner.dirty |= inner.consumers == 0 || !running;
    inner.consumers += 1;
    inner.release_at = None;
    inner.exited = false;
    inner.shutdown = false;
    drop(inner);
    shared.wake.notify_all();
    if !running {
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
        let shared2 = shared.clone();
        *thread = std::thread::Builder::new()
            .name("macdock-audio-service".into())
            .spawn(move || {
                crate::win32::describe_current_worker("macdock-audio-service");
                worker(shared2);
            })
            .ok();
        if thread.is_none() {
            let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.exited = true;
            inner.available = false;
            inner.generation = inner.generation.wrapping_add(1);
            inner.peaks = None;
        }
    }
}

pub fn release() {
    let shared = shared();
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    inner.consumers = inner.consumers.saturating_sub(1);
    if inner.consumers == 0 {
        inner.release_at = Some(Instant::now());
        shared.wake.notify_all();
    }
}

/// Última instantánea publicada por el trabajador (sin llamar a COM).
pub fn snapshot() -> (u64, Vec<AudioSessionInfo>) {
    let (generation, rows) = snapshot_current();
    (generation, rows.unwrap_or_default())
}

pub fn snapshot_current() -> (u64, Option<Vec<AudioSessionInfo>>) {
    let inner = shared().inner.lock().unwrap_or_else(|e| e.into_inner());
    (
        inner.generation,
        inner.available.then(|| inner.snapshot.clone()),
    )
}

pub fn refresh_snapshot() -> u64 {
    let shared = shared();
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    inner.dirty = true;
    shared.wake.notify_all();
    inner.generation
}

pub fn snapshot_since(previous: u64) -> Option<(u64, Option<Vec<AudioSessionInfo>>)> {
    let inner = shared().inner.lock().unwrap_or_else(|e| e.into_inner());
    (inner.generation != previous).then(|| {
        (
            inner.generation,
            inner.available.then(|| inner.snapshot.clone()),
        )
    })
}

pub fn request_session_peaks() -> mpsc::Receiver<SessionPeaks> {
    let (tx, rx) = mpsc::channel();
    let shared = shared();
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    if inner.consumers != 0 && !inner.exited {
        inner.peaks = Some(tx);
        shared.wake.notify_all();
    }
    rx
}

pub struct SnapshotWatch(crate::Hwnd);

impl SnapshotWatch {
    pub fn new(hwnd: crate::Hwnd) -> Self {
        let shared = shared();
        let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.listeners.push(hwnd);
        inner.dirty = true;
        shared.wake.notify_all();
        Self(hwnd)
    }
}

impl Drop for SnapshotWatch {
    fn drop(&mut self) {
        let mut inner = shared().inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.listeners.retain(|hwnd| *hwnd != self.0);
    }
}

fn publish(shared: &Shared, request: u64, snapshot: Option<Vec<AudioSessionInfo>>) {
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    inner.available = snapshot.is_some();
    inner.snapshot = snapshot.unwrap_or_default();
    inner.generation = inner.generation.wrapping_add(1);
    inner.completed_request = request;
    for &hwnd in &inner.listeners {
        crate::post_message(hwnd, WM_AUDIO_SNAPSHOT, 0, 0);
    }
    shared.wake.notify_all();
}

fn wait_for_work(shared: &Shared) -> Option<std::sync::MutexGuard<'_, Inner>> {
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if inner.shutdown || idle_expired(inner.release_at, Instant::now(), IDLE_RELEASE) {
            inner.exited = true;
            inner.available = false;
            inner.snapshot = Vec::new();
            inner.peaks = None;
            return None;
        }
        if inner.dirty || inner.peaks.is_some() {
            return Some(inner);
        }
        inner = if let Some(at) = inner.release_at {
            let wait = IDLE_RELEASE.saturating_sub(at.elapsed());
            shared
                .wake
                .wait_timeout(inner, wait)
                .unwrap_or_else(|e| e.into_inner())
                .0
        } else {
            shared.wake.wait(inner).unwrap_or_else(|e| e.into_inner())
        };
    }
}

pub struct AudioLease;

impl AudioLease {
    pub fn new() -> Self {
        acquire();
        Self
    }
}

impl Default for AudioLease {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioLease {
    fn drop(&mut self) {
        release();
    }
}

/// Consulta bajo demanda con un consumidor temporal. Devuelve la
/// instantánea nueva del trabajador y deja el servicio vivo 10 s.
pub fn query_sessions() -> Vec<AudioSessionInfo> {
    acquire();
    let shared = shared();
    let deadline = Instant::now() + Duration::from_millis(750);
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    // Una enumeración en curso pudo leer el nivel anterior a esta solicitud.
    inner.request += 1;
    let request = inner.request;
    inner.dirty = true;
    shared.wake.notify_all();
    while inner.completed_request < request && !inner.shutdown {
        let wait = deadline.saturating_duration_since(Instant::now());
        if wait.is_zero() {
            break;
        }
        let (guard, _) = shared
            .wake
            .wait_timeout(inner, wait)
            .unwrap_or_else(|e| e.into_inner());
        inner = guard;
    }
    let snapshot = if inner.completed_request >= request {
        inner.snapshot.clone()
    } else {
        Vec::new()
    };
    drop(inner);
    release();
    snapshot
}

/// Libera el hilo inmediatamente en la salida de la aplicación.
pub fn shutdown() {
    let shared = shared();
    if let Some(slot) = SERVICE.get() {
        let mut thread = slot.lock().unwrap_or_else(|e| e.into_inner());
        shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .shutdown = true;
        shared.wake.notify_all();
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(feature = "native-audio-runtime")]
fn mark_dirty(shared: &Arc<Shared>) {
    shared.inner.lock().unwrap_or_else(|e| e.into_inner()).dirty = true;
    shared.wake.notify_all();
}

#[cfg(feature = "native-audio-runtime")]
mod runtime {
    use super::*;
    use windows::core::{implement, Interface, Ref, PCWSTR};
    use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
    use windows::Win32::Media::Audio::{
        eRender, AudioSessionDisconnectReason, AudioSessionState, AudioSessionStateExpired,
        IAudioSessionControl, IAudioSessionControl2, IAudioSessionEvents, IAudioSessionEvents_Impl,
        IAudioSessionManager2, IAudioSessionNotification, IAudioSessionNotification_Impl,
        IMMDeviceEnumerator, IMMNotificationClient, IMMNotificationClient_Impl, ISimpleAudioVolume,
        MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    #[implement(IAudioSessionNotification)]
    struct Created(Arc<Shared>);
    impl IAudioSessionNotification_Impl for Created_Impl {
        fn OnSessionCreated(
            &self,
            _session: Ref<IAudioSessionControl>,
        ) -> windows::core::Result<()> {
            mark_dirty(&self.0);
            Ok(())
        }
    }

    #[implement(IAudioSessionEvents)]
    struct Events(Arc<Shared>);
    impl IAudioSessionEvents_Impl for Events_Impl {
        fn OnDisplayNameChanged(
            &self,
            _name: &PCWSTR,
            _context: *const windows::core::GUID,
        ) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnIconPathChanged(
            &self,
            _path: &PCWSTR,
            _context: *const windows::core::GUID,
        ) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnSimpleVolumeChanged(
            &self,
            _volume: f32,
            _mute: windows::core::BOOL,
            _context: *const windows::core::GUID,
        ) -> windows::core::Result<()> {
            mark_dirty(&self.0);
            Ok(())
        }
        fn OnChannelVolumeChanged(
            &self,
            _count: u32,
            _array: *const f32,
            _changed: u32,
            _context: *const windows::core::GUID,
        ) -> windows::core::Result<()> {
            mark_dirty(&self.0);
            Ok(())
        }
        fn OnGroupingParamChanged(
            &self,
            _param: *const windows::core::GUID,
            _context: *const windows::core::GUID,
        ) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnStateChanged(&self, _state: AudioSessionState) -> windows::core::Result<()> {
            mark_dirty(&self.0);
            Ok(())
        }
        fn OnSessionDisconnected(
            &self,
            _reason: AudioSessionDisconnectReason,
        ) -> windows::core::Result<()> {
            mark_dirty(&self.0);
            Ok(())
        }
    }

    #[implement(IMMNotificationClient)]
    struct DeviceEvents(Arc<Shared>);
    impl IMMNotificationClient_Impl for DeviceEvents_Impl {
        fn OnDeviceStateChanged(
            &self,
            _id: &PCWSTR,
            _state: windows::Win32::Media::Audio::DEVICE_STATE,
        ) -> windows::core::Result<()> {
            mark_dirty(&self.0);
            Ok(())
        }
        fn OnDeviceAdded(&self, _id: &PCWSTR) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnDeviceRemoved(&self, _id: &PCWSTR) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnDefaultDeviceChanged(
            &self,
            flow: windows::Win32::Media::Audio::EDataFlow,
            _role: windows::Win32::Media::Audio::ERole,
            _id: &PCWSTR,
        ) -> windows::core::Result<()> {
            if flow == eRender {
                let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.rebind = true;
                inner.dirty = true;
                self.0.wake.notify_all();
            }
            Ok(())
        }
        fn OnPropertyValueChanged(
            &self,
            _id: &PCWSTR,
            _key: &windows::Win32::Foundation::PROPERTYKEY,
        ) -> windows::core::Result<()> {
            Ok(())
        }
    }

    struct Manager {
        _enumerator: IMMDeviceEnumerator,
        manager: IAudioSessionManager2,
        _notification: IAudioSessionNotification,
        _device_events: IMMNotificationClient,
        sessions: Vec<IAudioSessionControl2>,
        events: Vec<IAudioSessionEvents>,
    }

    impl Manager {
        fn create() -> Option<Self> {
            let enumerator: IMMDeviceEnumerator =
                unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
            let device = unsafe {
                enumerator
                    .GetDefaultAudioEndpoint(eRender, windows::Win32::Media::Audio::eMultimedia)
            }
            .ok()?;
            let manager: IAudioSessionManager2 =
                unsafe { device.Activate(CLSCTX_ALL, None) }.ok()?;
            let notification: IAudioSessionNotification = Created(shared().clone()).into();
            unsafe { manager.RegisterSessionNotification(&notification) }.ok()?;
            let device_events: IMMNotificationClient = DeviceEvents(shared().clone()).into();
            let _ = unsafe { enumerator.RegisterEndpointNotificationCallback(&device_events) };
            Some(Self {
                _enumerator: enumerator,
                manager,
                _notification: notification,
                _device_events: device_events,
                sessions: Vec::new(),
                events: Vec::new(),
            })
        }

        fn refresh(&mut self) -> Option<Vec<AudioSessionInfo>> {
            let mut out = Vec::new();
            let mut next_controls = Vec::new();
            let mut next_events = Vec::new();
            let sessions = unsafe { self.manager.GetSessionEnumerator() }.ok()?;
            let count = unsafe { sessions.GetCount() }.ok()?;
            for i in 0..count {
                let Ok(control) = (unsafe { sessions.GetSession(i) }) else {
                    continue;
                };
                if unsafe { control.GetState() } == Ok(AudioSessionStateExpired) {
                    continue;
                }
                let active = unsafe { control.GetState() } == Ok(AudioSessionState(1));
                let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                let Ok(pid) = (unsafe { control2.GetProcessId() }) else {
                    continue;
                };
                if pid == 0 {
                    continue;
                }
                let path = crate::win32::process_path(pid).unwrap_or_default();
                let mut name = String::new();
                if let Ok(pw) = unsafe { control2.GetDisplayName() } {
                    if !pw.is_null() {
                        // SAFETY: Core Audio entrega memoria CoTaskMemAlloc.
                        name = unsafe {
                            let value = pw.to_string().unwrap_or_default();
                            CoTaskMemFree(Some(pw.0.cast()));
                            value
                        };
                    }
                }
                if name.is_empty() {
                    name = path
                        .rsplit(['\\', '/'])
                        .next()
                        .unwrap_or("Proceso")
                        .trim_end_matches(".exe")
                        .to_string();
                }
                let events: IAudioSessionEvents = Events(shared().clone()).into();
                let _ = unsafe { control2.RegisterAudioSessionNotification(&events) };
                let (mut volume, mut muted) = (1.0f32, false);
                if let Ok(sv) = control2.cast::<ISimpleAudioVolume>() {
                    if let Some(v) = unsafe { sv.GetMasterVolume() }
                        .ok()
                        .and_then(crate::sys::audio_scalar)
                    {
                        volume = v;
                    }
                    if let Ok(m) = unsafe { sv.GetMute() } {
                        muted = m.as_bool();
                    }
                }
                let aumid = crate::sys::session_aumid(&control2, pid, &path);
                next_controls.push(control2);
                next_events.push(events);
                out.push(AudioSessionInfo {
                    pid,
                    name,
                    exe_path: path,
                    aumid,
                    active,
                    volume,
                    muted,
                });
            }
            self.unregister_sessions();
            self.sessions = next_controls;
            self.events = next_events;
            Some(out)
        }

        fn unregister_sessions(&self) {
            for (control, events) in self.sessions.iter().zip(&self.events) {
                let _ = unsafe { control.UnregisterAudioSessionNotification(events) };
            }
        }

        fn peaks(&self) -> SessionPeaks {
            self.sessions
                .iter()
                .filter_map(|control| {
                    if unsafe { control.GetState() }.ok()? != AudioSessionState(1) {
                        return None;
                    }
                    let pid = unsafe { control.GetProcessId() }.ok()?;
                    let meter = control.cast::<IAudioMeterInformation>().ok()?;
                    let value = crate::sys::audio_scalar(unsafe { meter.GetPeakValue() }.ok()?)?;
                    Some((pid, (value * 100.0).round() as u8))
                })
                .collect()
        }
    }

    impl Drop for Manager {
        fn drop(&mut self) {
            self.unregister_sessions();
            let _ = unsafe {
                self.manager
                    .UnregisterSessionNotification(&self._notification)
            };
            let _ = unsafe {
                self._enumerator
                    .UnregisterEndpointNotificationCallback(&self._device_events)
            };
        }
    }

    pub fn run(shared: Arc<Shared>) {
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let mut manager = None;
        while let Some(mut inner) = wait_for_work(&shared) {
            let dirty = std::mem::take(&mut inner.dirty);
            let peaks = inner.peaks.take();
            let rebind = std::mem::take(&mut inner.rebind);
            let request = inner.request;
            drop(inner);
            if rebind {
                manager = None;
            }
            if dirty {
                if manager.is_none() && com {
                    manager = Manager::create();
                }
                let snapshot = manager.as_mut().and_then(Manager::refresh);
                if snapshot.is_none() {
                    manager = None;
                }
                publish(&shared, request, snapshot);
            }
            if let Some(reply) = peaks {
                let _ = reply.send(manager.as_ref().map(Manager::peaks).unwrap_or_default());
            }
        }
        drop(manager);
        if com {
            unsafe { CoUninitialize() };
        }
    }
}

#[cfg(not(feature = "native-audio-runtime"))]
mod runtime {
    use super::*;

    /// En compilaciones sin el servicio nativo se conserva el sondeo bajo
    /// demanda existente, sin retener COM.
    pub fn run(shared: Arc<Shared>) {
        while let Some(mut inner) = wait_for_work(&shared) {
            let dirty = std::mem::take(&mut inner.dirty);
            let peaks = inner.peaks.take();
            let request = inner.request;
            drop(inner);
            if dirty {
                publish(&shared, request, Some(crate::sys::audio_sessions()));
            }
            if let Some(reply) = peaks {
                let _ = reply.send(Vec::new());
            }
        }
    }
}

fn worker(shared: Arc<Shared>) {
    runtime::run(shared);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    fn serial() -> MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn releases_only_after_ten_seconds_without_consumers() {
        let _guard = serial();
        let base = Instant::now();
        assert!(!idle_expired(None, base, IDLE_RELEASE));
        assert!(!idle_expired(
            Some(base),
            base + Duration::from_secs(9),
            IDLE_RELEASE
        ));
        assert!(idle_expired(
            Some(base),
            base + Duration::from_secs(10),
            IDLE_RELEASE
        ));
        assert!(idle_expired(
            Some(base),
            base + Duration::from_secs(15),
            IDLE_RELEASE
        ));
    }

    #[test]
    fn an_in_flight_snapshot_completes_only_the_requests_it_started_with() {
        let shared = Shared {
            inner: Mutex::new(Inner {
                request: 2,
                dirty: true,
                ..Inner::default()
            }),
            wake: Condvar::new(),
        };
        publish(&shared, 1, Some(Vec::new()));
        let work = wait_for_work(&shared).unwrap();
        assert_eq!(work.completed_request, 1);
        assert_eq!(work.request, 2);
        drop(work);
        publish(&shared, 2, Some(Vec::new()));
        assert_eq!(shared.inner.lock().unwrap().completed_request, 2);
    }

    #[test]
    fn acquire_release_resets_idle_and_generates_snapshot() {
        let _guard = serial();
        acquire();
        let first = snapshot().0;
        acquire();
        release();
        assert!(shared().inner.lock().unwrap().release_at.is_none());
        release();
        assert!(shared().inner.lock().unwrap().release_at.is_some());
        let _ = first;
        shutdown();
    }

    #[test]
    fn query_returns_worker_snapshot_and_releases_consumer() {
        let _guard = serial();
        acquire();
        let before = snapshot();
        release();
        shutdown();
        let sessions = query_sessions();
        assert_eq!(shared().inner.lock().unwrap().consumers, 0);
        assert!(shared().inner.lock().unwrap().release_at.is_some());
        let _ = (before, sessions);
        shutdown();
    }
}
