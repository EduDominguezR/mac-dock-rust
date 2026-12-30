use macdock_native::{find_window, post_message, win32, window::WM_CLOSE, Rect};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread;
use std::time::{Duration, Instant};

pub(super) fn run(data_dir: &str) -> i32 {
    use std::io::Write;

    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let Some(_keep) = macdock_native::window::LayeredWindow::create(
        "MacDockReversalFixture",
        "",
        -32000,
        -32000,
        1,
        1,
        Box::new(|_, _, _, _| None),
    ) else {
        return 1;
    };
    let report = std::path::Path::new(data_dir).join("reversiones.csv");
    let Ok(mut report) = std::fs::File::create(report) else {
        return 1;
    };
    if writeln!(report, "ventana;plazo_ms;hwnd;reabierta;dibujada").is_err() {
        return 1;
    }
    let (x, y, w, h, scale) = crate::primary_work();
    let anchor = Rect {
        left: x + w / 2,
        top: y + h / 2,
        right: x + w / 2 + 10,
        bottom: y + h / 2 + 10,
    };
    let mut cfg = crate::load_or_create_config(data_dir);
    let mut success = true;
    for title in [
        "Centro de Control",
        "Lanzador",
        "Finder",
        "Spotlight",
        "Volumen por aplicación",
        "Periféricos",
    ] {
        for delay in [30, 80, 130] {
            if win32::session_locked() {
                return 2;
            }
            let request = Arc::new(AtomicBool::new(false));
            let consumed = Arc::new(AtomicBool::new(false));
            let driver = {
                let request = request.clone();
                let consumed = consumed.clone();
                thread::spawn(move || {
                    let own_window = || {
                        find_window(None, Some(title))
                            .filter(|&hwnd| win32::window_process_id(hwnd) == std::process::id())
                    };
                    let deadline = Instant::now() + Duration::from_secs(3);
                    let hwnd = loop {
                        if win32::session_locked() || Instant::now() >= deadline {
                            return None;
                        }
                        if let Some(hwnd) =
                            own_window().filter(|&hwnd| win32::is_window_visible(hwnd))
                        {
                            break hwnd;
                        }
                        thread::sleep(Duration::from_millis(10));
                    };
                    thread::sleep(Duration::from_millis(240));
                    if win32::session_locked() {
                        return None;
                    }
                    post_message(hwnd, WM_CLOSE, 0, 0);
                    thread::sleep(Duration::from_millis(delay));
                    if win32::session_locked() || own_window() != Some(hwnd) {
                        return Some((hwnd, false, false));
                    }
                    request.store(true, Ordering::Release);
                    post_message(hwnd, 0, 0, 0);
                    thread::sleep(Duration::from_millis(270));
                    let reopened = consumed.load(Ordering::Acquire) && own_window() == Some(hwnd);
                    let drawn =
                        reopened && crate::verify_window_surface(hwnd) == (true, true, true);
                    if !win32::session_locked() && own_window() == Some(hwnd) {
                        post_message(hwnd, WM_CLOSE, 0, 0);
                    }
                    Some((hwnd, reopened, drawn))
                })
            };
            let take_reopen = || {
                let requested = request.swap(false, Ordering::AcqRel);
                if requested {
                    consumed.store(true, Ordering::Release);
                }
                requested
            };
            match title {
                "Centro de Control" => {
                    crate::centro_window::run_centro_window(
                        &mut cfg,
                        scale,
                        true,
                        (x + w - 10, y + 40),
                        true,
                        (x, y, w, h),
                        &[],
                        &|| false,
                        data_dir,
                        &|| false,
                        &|| {},
                        &take_reopen,
                    );
                }
                "Lanzador" => {
                    crate::launcher_window::run_launcher_window(
                        data_dir,
                        &|| false,
                        &|| {},
                        &take_reopen,
                        &|| false,
                    );
                }
                "Finder" => {
                    crate::finder_window::run_finder_window_with_reopen(
                        data_dir,
                        data_dir,
                        &take_reopen,
                    );
                }
                "Spotlight" => {
                    crate::run_spotlight_window_with_reopen(data_dir, &take_reopen);
                }
                "Volumen por aplicación" => {
                    crate::volume_popup::run_volume_window(
                        anchor,
                        true,
                        &cfg,
                        &|| false,
                        &take_reopen,
                    );
                }
                _ => {
                    crate::battery_popup::run_peripherals_window(
                        &[],
                        scale,
                        true,
                        (anchor.left, anchor.top),
                        &cfg,
                        &|| false,
                        &take_reopen,
                    );
                }
            }
            let Some((hwnd, reopened, drawn)) = driver.join().ok().flatten() else {
                return if win32::session_locked() { 2 } else { 1 };
            };
            if writeln!(report, "{title};{delay};{hwnd};{reopened};{drawn}").is_err() {
                return 1;
            }
            success &= reopened && drawn;
        }
    }
    i32::from(!success)
}
