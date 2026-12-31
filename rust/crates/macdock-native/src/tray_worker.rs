use crate::{win32, Rect};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

#[derive(Clone, Debug)]
pub struct Request {
    pub id: u64,
    pub anchor: (i32, i32),
    pub desired: Option<bool>,
    pub notify: isize,
    pub diagnostic: bool,
}

#[derive(Debug)]
pub struct Reply {
    pub id: u64,
    pub window: Option<isize>,
    pub monitor: Option<String>,
    pub invoked: bool,
    pub error: Option<String>,
    pub placement: Option<(Rect, Rect)>,
    pub diagnostics: Vec<String>,
}

pub struct Worker {
    commands: mpsc::SyncSender<Request>,
    replies: mpsc::Receiver<Reply>,
    generation: Arc<AtomicU64>,
    busy: Arc<AtomicBool>,
}

#[cfg(feature = "test-harness")]
pub struct FixtureIcon(windows::Win32::UI::Shell::NOTIFYICONDATAW);

#[cfg(feature = "test-harness")]
impl FixtureIcon {
    pub fn add(hwnd: isize) -> Option<Self> {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::{
            Shell_NotifyIconW, NIF_ICON, NIF_TIP, NIM_ADD, NOTIFYICONDATAW,
        };
        use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, IDI_APPLICATION};
        let mut data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: HWND(hwnd as *mut _),
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP,
            hIcon: unsafe { LoadIconW(None, IDI_APPLICATION) }.ok()?,
            ..Default::default()
        };
        for (slot, c) in data
            .szTip
            .iter_mut()
            .zip("EDRIONYX · prueba aislada".encode_utf16())
        {
            *slot = c;
        }
        unsafe { Shell_NotifyIconW(NIM_ADD, &data) }
            .as_bool()
            .then_some(Self(data))
    }
}

#[cfg(feature = "test-harness")]
impl Drop for FixtureIcon {
    fn drop(&mut self) {
        use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_DELETE};
        let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &self.0) };
    }
}

impl Worker {
    pub fn start() -> std::io::Result<Self> {
        let (commands, incoming) = mpsc::sync_channel::<Request>(1);
        let (outgoing, replies) = mpsc::sync_channel(2);
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        let busy = Arc::new(AtomicBool::new(false));
        let occupied = busy.clone();
        std::thread::Builder::new()
            .name("MacDock bandeja".into())
            .spawn(move || {
                #[cfg(feature = "cpu-diagnostics")]
                crate::win32::describe_current_worker("macdock-tray-uia");
                // COM and every UIA interface stay on this worker; no interface crosses the channel.
                let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                let mut identified = None;
                while let Ok(request) = incoming.recv() {
                    let reply = if current.load(Ordering::Acquire) == request.id && com.is_ok() {
                        execute(&request, &current, &mut identified)
                    } else {
                        Reply {
                            id: request.id,
                            window: None,
                            monitor: None,
                            invoked: false,
                            error: Some(if com.is_ok() {
                                "Solicitud de bandeja caducada".into()
                            } else {
                                format!("COM de bandeja: {com:?}")
                            }),
                            placement: None,
                            diagnostics: Vec::new(),
                        }
                    };
                    occupied.store(false, Ordering::Release);
                    let _ = outgoing.try_send(reply);
                    if win32::window_process_id(request.notify) == std::process::id() {
                        crate::post_message(request.notify, 0, 0, 0);
                    }
                }
                if com.is_ok() {
                    unsafe { CoUninitialize() };
                }
            })?;
        Ok(Self {
            commands,
            replies,
            generation,
            busy,
        })
    }

    pub fn request(&self, request: Request) -> bool {
        if self.busy.swap(true, Ordering::AcqRel) {
            return false;
        }
        self.generation.store(request.id, Ordering::Release);
        if self.commands.try_send(request).is_ok() {
            return true;
        }
        self.busy.store(false, Ordering::Release);
        false
    }

    pub fn busy(&self) -> bool {
        self.busy.load(Ordering::Acquire)
    }

    pub fn receive(&self) -> Option<Reply> {
        self.replies.try_recv().ok()
    }

    pub fn invalidate(&self, generation: u64) {
        self.generation.store(generation, Ordering::Release);
    }
}

pub fn explorer_window(hwnd: isize) -> bool {
    win32::is_window(hwnd)
        && win32::process_path(win32::window_process_id(hwnd)).is_some_and(|p| {
            p.rsplit('\\')
                .next()
                .is_some_and(|n| n.eq_ignore_ascii_case("explorer.exe"))
        })
}

pub fn overflow_class(class: &str) -> bool {
    matches!(
        class,
        "TopLevelWindowForOverflowXamlIsland" | "NotifyIconOverflowWindow"
    )
}

fn visible_overflows() -> Vec<isize> {
    let mut windows = Vec::new();
    win32::enum_windows(|hwnd| {
        if overflow_class(&win32::class_name(hwnd))
            && explorer_window(hwnd)
            && win32::is_window_visible(hwnd)
            && crate::dwm::dwm_get_window_attribute_i32(hwnd, 14) == Some(0)
            && win32::get_window_rect(hwnd).is_some_and(|r| r.right > r.left && r.bottom > r.top)
        {
            windows.push(hwnd);
        }
        true
    });
    windows
}

pub fn monitor_at(anchor: (i32, i32)) -> isize {
    win32::monitor_from_point(
        crate::Point {
            x: anchor.0,
            y: anchor.1,
        },
        2,
    )
}

fn overflow_on_monitor(
    target: isize,
    windows: impl IntoIterator<Item = isize>,
    monitor_of: impl Fn(isize) -> isize,
) -> Option<isize> {
    if target == 0 {
        return None;
    }
    windows.into_iter().find(|&hwnd| monitor_of(hwnd) == target)
}

fn visible_overflow_on_monitor(target: isize) -> Option<isize> {
    overflow_on_monitor(target, visible_overflows(), |hwnd| {
        win32::monitor_from_window(hwnd, 0)
    })
}

pub fn visible_overflow_at(anchor: (i32, i32)) -> Option<isize> {
    visible_overflow_on_monitor(monitor_at(anchor))
}

#[cfg(feature = "test-harness")]
pub fn has_visible_overflow() -> bool {
    !visible_overflows().is_empty()
}

fn contains(rect: Rect, point: (i32, i32)) -> bool {
    point.0 >= rect.left && point.0 < rect.right && point.1 >= rect.top && point.1 < rect.bottom
}

pub fn placement(rect: Rect, work: Rect, anchor: (i32, i32), dpi: u32) -> Option<(i32, i32)> {
    let w = i64::from(rect.right) - i64::from(rect.left);
    let h = i64::from(rect.bottom) - i64::from(rect.top);
    let left = i64::from(work.left) + 4;
    let top = i64::from(work.top) + 4;
    let right = i64::from(work.right) - 4 - w;
    let bottom = i64::from(work.bottom) - 4 - h;
    if w <= 0 || h <= 0 || right < left || bottom < top {
        return None;
    }
    let gap = (8 * i64::from(dpi.max(96)) + 48) / 96;
    let above = i64::from(anchor.1) - h - gap;
    let y = if above >= top {
        above
    } else {
        i64::from(anchor.1) + gap
    };
    Some((
        (i64::from(anchor.0) - w / 2).clamp(left, right) as i32,
        y.clamp(top, bottom) as i32,
    ))
}

fn execute(
    request: &Request,
    generation: &AtomicU64,
    identified: &mut Option<(isize, u32, Vec<i32>)>,
) -> Reply {
    let monitors = crate::monitors();
    let monitor = monitors.iter().find(|m| contains(m.bounds, request.anchor));
    let target_monitor = monitor_at(request.anchor);
    let mut tray = None;
    win32::enum_windows(|hwnd| {
        if matches!(
            win32::class_name(hwnd).as_str(),
            "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) && explorer_window(hwnd)
            && win32::monitor_from_window(hwnd, 0) == target_monitor
            && target_monitor != 0
        {
            tray = Some(hwnd);
        }
        true
    });
    let mut reply = Reply {
        id: request.id,
        window: None,
        monitor: tray.and_then(win32::monitor_device_of),
        invoked: false,
        error: None,
        placement: None,
        diagnostics: Vec::new(),
    };
    let find = || visible_overflow_on_monitor(target_monitor);
    reply.window = find();
    let Some(desired) = request.desired else {
        return reply;
    };
    if desired == reply.window.is_some() {
        return reply;
    }
    let Some(tray) = tray else {
        reply.error = Some("No se encontró la barra del monitor".into());
        return reply;
    };
    if generation.load(Ordering::Acquire) != request.id {
        return reply;
    }
    let pid = win32::window_process_id(tray);
    let known = identified
        .as_ref()
        .filter(|(hwnd, owner, _)| (*hwnd, *owner) == (tray, pid))
        .map(|(_, _, id)| id.as_slice());
    match crate::tray_uia::invoke_initialized(
        tray,
        known,
        request.diagnostic.then_some(&mut reply.diagnostics),
        || generation.load(Ordering::Acquire) == request.id,
    ) {
        Ok((strategy, id)) => {
            *identified = id.map(|id| (tray, pid, id));
            if request.diagnostic {
                reply.diagnostics.push(format!("Invocación: {strategy}"));
            }
        }
        Err(error) => {
            reply.error = Some(error);
            return reply;
        }
    }
    reply.invoked = true;
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        if generation.load(Ordering::Acquire) != request.id {
            return reply;
        }
        reply.window = find();
        if reply.window.is_some() == desired {
            break;
        }
        if Instant::now() >= deadline {
            reply.error = Some("Plazo de confirmación de bandeja agotado".into());
            return reply;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    if let (Some(hwnd), Some(m)) = (reply.window, monitor) {
        if let Some(before) = win32::get_window_rect(hwnd) {
            if let Some((x, y)) =
                placement(before, m.work, request.anchor, crate::dpi_for_window(hwnd))
            {
                for attempt in 0..2 {
                    if generation.load(Ordering::Acquire) != request.id
                        || !win32::is_window_visible(hwnd)
                    {
                        break;
                    }
                    if !win32::set_window_pos(hwnd, 0, x, y, 0, 0, 0x0001 | 0x0004 | 0x0010) {
                        break;
                    }
                    if attempt == 0 {
                        std::thread::sleep(Duration::from_millis(80));
                    }
                    if let Some(after) = win32::get_window_rect(hwnd) {
                        reply.placement = Some((before, after));
                        if after.left == x && after.top == y {
                            break;
                        }
                    }
                }
            }
        }
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconciliation_ignores_visible_overflows_on_other_monitors() {
        let monitor_of = |hwnd| match hwnd {
            10 => 1,
            20 => 2,
            _ => 0,
        };
        for round in 0..300 {
            let windows = if round % 2 == 0 { [10, 20] } else { [20, 10] };
            assert_eq!(overflow_on_monitor(1, windows, monitor_of), Some(10));
            assert_eq!(overflow_on_monitor(2, windows, monitor_of), Some(20));
            assert_eq!(overflow_on_monitor(1, [20, 30], monitor_of), None);
            assert_eq!(overflow_on_monitor(0, [30], monitor_of), None);
        }
    }

    #[test]
    fn placement_clamps_and_flips_at_all_scales() {
        let work = Rect {
            left: -1920,
            top: -100,
            right: 0,
            bottom: 980,
        };
        for dpi in [96, 120, 144, 192] {
            let rect = Rect {
                left: 0,
                top: 0,
                right: 200,
                bottom: 100,
            };
            for point in [(-1919, -99), (-10, 970), (-900, 500)] {
                let (x, y) = placement(rect, work, point, dpi).unwrap();
                assert!(x >= work.left && x + 200 <= work.right);
                assert!(y >= work.top && y + 100 <= work.bottom);
            }
        }
    }
}
