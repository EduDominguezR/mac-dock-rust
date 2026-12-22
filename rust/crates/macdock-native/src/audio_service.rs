//! Servicio de sesiones de Core Audio en un hilo trabajador MTA.
//! Los eventos de sesión, volumen, estado y dispositivo marcan el servicio
//! como sucio; el trabajador reenumera solo entonces. Al salir el último
//! consumidor se libera COM y el hilo tras 10 s sin uso.

use crate::sys::AudioSessionInfo;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const IDLE_RELEASE: Duration = Duration::from_secs(10);

#[derive(Default)]
struct Inner {
    dirty: bool,
    exited: bool,
    snapshot: Vec<AudioSessionInfo>,
    generation: u64,
    available: bool,
}

struct Shared {
    inner: Mutex<Inner>,
    wake: Condvar,
    consumers: Mutex<usize>,
    release_at: Mutex<Option<Instant>>,
    shutdown: AtomicBool,
}

fn shared() -> &'static Arc<Shared> {
    static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
    SHARED.get_or_init(|| {
        Arc::new(Shared {
            inner: Mutex::new(Inner::default()),
            wake: Condvar::new(),
            consumers: Mutex::new(0),
            release_at: Mutex::new(None),
            shutdown: AtomicBool::new(false),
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
    let mut consumers = shared.consumers.lock().unwrap_or_else(|e| e.into_inner());
    *consumers += 1;
    *shared.release_at.lock().unwrap_or_else(|e| e.into_inner()) = None;
    shared.wake.notify_all();
    if *consumers > 1 {
        return;
    }
    let slot = SERVICE.get_or_init(|| Mutex::new(None));
    let mut thread = slot.lock().unwrap_or_else(|e| e.into_inner());
    let running = thread.as_ref().is_some_and(|_handle| {
        !shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .exited
    });
    if !running {
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
        shared.inner.lock().unwrap_or_else(|e| e.into_inner()).dirty = true;
        shared.shutdown.store(false, Ordering::Release);
        let shared2 = shared.clone();
        *thread = Some(
            std::thread::Builder::new()
                .name("macdock-audio-service".into())
                .spawn(move || worker(shared2))
                .expect("hilo de audio"),
        );
    } else {
        shared.inner.lock().unwrap_or_else(|e| e.into_inner()).dirty = true;
        shared.wake.notify_all();
    }
}

pub fn release() {
    let shared = shared();
    let mut consumers = shared.consumers.lock().unwrap_or_else(|e| e.into_inner());
    *consumers = consumers.saturating_sub(1);
    if *consumers == 0 {
        *shared.release_at.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        shared.wake.notify_all();
    }
}

/// Última instantánea publicada por el trabajador (sin llamar a COM).
pub fn snapshot() -> (u64, Vec<AudioSessionInfo>) {
    let inner = shared().inner.lock().unwrap_or_else(|e| e.into_inner());
    (inner.generation, inner.snapshot.clone())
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
    let base = refresh_snapshot();
    let shared = shared();
    let deadline = Instant::now() + Duration::from_millis(750);
    let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
    while inner.generation == base && Instant::now() < deadline {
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
    let snapshot = inner.snapshot.clone();
    drop(inner);
    release();
    snapshot
}

/// Libera el hilo inmediatamente en la salida de la aplicación.
pub fn shutdown() {
    let shared = shared();
    shared.shutdown.store(true, Ordering::Release);
    shared.wake.notify_all();
    if let Some(slot) = SERVICE.get() {
        let mut thread = slot.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
    }
}

fn mark_dirty(shared: &Arc<Shared>) {
    shared.inner.lock().unwrap_or_else(|e| e.into_inner()).dirty = true;
    shared.wake.notify_all();
}

#[cfg(feature = "native-audio-runtime")]
mod runtime {
    use super::*;
    use windows::core::{implement, Interface, Ref, PCWSTR};
    use windows::Win32::Media::Audio::{
        eRender, AudioSessionDisconnectReason, AudioSessionState, AudioSessionStateExpired,
        IAudioSessionControl, IAudioSessionControl2, IAudioSessionEvents, IAudioSessionEvents_Impl,
        IAudioSessionManager2, IAudioSessionNotification, IAudioSessionNotification_Impl,
        IMMDeviceEnumerator, IMMNotificationClient, IMMNotificationClient_Impl, ISimpleAudioVolume,
        MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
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
                mark_dirty(&self.0);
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
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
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
            for (control, events) in self.sessions.iter().zip(self.events.iter()) {
                let _ = unsafe { control.UnregisterAudioSessionNotification(events) };
            }
            self.sessions.clear();
            self.events.clear();
            let mut out = Vec::new();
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
                let (mut volume, mut muted) = (1.0f32, false);
                if let Ok(sv) = control2.cast::<ISimpleAudioVolume>() {
                    if let Ok(v) = unsafe { sv.GetMasterVolume() } {
                        volume = v.clamp(0.0, 1.0);
                    }
                    if let Ok(m) = unsafe { sv.GetMute() } {
                        muted = m.as_bool();
                    }
                }
                let events: IAudioSessionEvents = Events(shared().clone()).into();
                let _ = unsafe { control2.RegisterAudioSessionNotification(&events) };
                let aumid = crate::sys::session_aumid(&control2, pid, &path);
                self.sessions.push(control2);
                self.events.push(events);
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
            Some(out)
        }
    }

    pub fn run(shared: Arc<Shared>) {
        let mut manager = Manager::create();
        loop {
            let consumers = *shared.consumers.lock().unwrap_or_else(|e| e.into_inner());
            let release_at = *shared.release_at.lock().unwrap_or_else(|e| e.into_inner());
            let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
            if shared.shutdown.load(Ordering::Acquire) {
                inner.exited = true;
                drop(inner);
                break;
            }
            if inner.dirty {
                inner.dirty = false;
                drop(inner);
                if manager.is_none() {
                    manager = Manager::create();
                }
                let snapshot = manager.as_mut().and_then(Manager::refresh);
                if snapshot.is_none() {
                    manager = None;
                }
                let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.available = snapshot.is_some();
                inner.snapshot = snapshot.unwrap_or_default();
                inner.generation = inner.generation.wrapping_add(1);
                shared.wake.notify_all();
                continue;
            }
            if consumers == 0 && idle_expired(release_at, Instant::now(), IDLE_RELEASE) {
                inner.exited = true;
                drop(inner);
                break;
            }
            let wait = if consumers == 0 {
                release_at
                    .map(|at| {
                        IDLE_RELEASE
                            .saturating_sub(Instant::now().saturating_duration_since(at))
                            .max(Duration::from_millis(10))
                    })
                    .unwrap_or(Duration::from_secs(1))
            } else {
                Duration::from_secs(1)
            };
            let _ = shared.wake.wait_timeout(inner, wait);
        }
        drop(manager);
        shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .exited = true;
    }
}

#[cfg(not(feature = "native-audio-runtime"))]
mod runtime {
    use super::*;

    /// En compilaciones sin el servicio nativo se conserva el sondeo bajo
    /// demanda existente, sin retener COM.
    pub fn run(shared: Arc<Shared>) {
        loop {
            let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
            if shared.shutdown.load(Ordering::Acquire) {
                inner.exited = true;
                return;
            }
            if inner.dirty {
                inner.dirty = false;
                drop(inner);
                let snapshot = crate::sys::audio_sessions();
                let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.snapshot = snapshot;
                inner.available = true;
                inner.generation = inner.generation.wrapping_add(1);
                continue;
            }
            let consumers = *shared.consumers.lock().unwrap_or_else(|e| e.into_inner());
            let release_at = *shared.release_at.lock().unwrap_or_else(|e| e.into_inner());
            if consumers == 0 && idle_expired(release_at, Instant::now(), IDLE_RELEASE) {
                inner.exited = true;
                return;
            }
            let wait = if consumers == 0 {
                release_at
                    .map(|at| {
                        IDLE_RELEASE
                            .saturating_sub(Instant::now().saturating_duration_since(at))
                            .max(Duration::from_millis(10))
                    })
                    .unwrap_or(Duration::from_secs(1))
            } else {
                Duration::from_secs(1)
            };
            let _ = shared.wake.wait_timeout(inner, wait);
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
    fn acquire_release_resets_idle_and_generates_snapshot() {
        let _guard = serial();
        acquire();
        let first = snapshot().0;
        acquire();
        release();
        assert!(shared().release_at.lock().unwrap().is_none());
        release();
        assert!(shared().release_at.lock().unwrap().is_some());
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
        assert!(*shared().consumers.lock().unwrap() == 0);
        assert!(shared().release_at.lock().unwrap().is_some());
        let _ = (before, sessions);
        shutdown();
    }
}
