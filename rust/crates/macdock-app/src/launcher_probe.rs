use super::*;
use std::io::Write;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

pub(super) const PING: u32 = 0x8001;
const LIMIT: Duration = Duration::from_millis(500);
static STEP: Mutex<Option<String>> = Mutex::new(None);

pub(super) fn mark(label: impl FnOnce() -> String) {
    let mut step = STEP.lock().unwrap();
    if step.is_some() {
        *step = Some(label());
    }
}

pub(super) fn delay_icon() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DELAYED: AtomicBool = AtomicBool::new(false);
    if std::env::var_os("MACDOCK_TEST_LAUNCHER_STEPS").is_some()
        && std::env::var_os("MACDOCK_TEST_SLOW_LAUNCHER_ICON").is_some()
        && !DELAYED.swap(true, Ordering::Relaxed)
    {
        std::thread::sleep(Duration::from_millis(750));
    }
}

struct Frame {
    catalog: usize,
    icons: usize,
    query: String,
    row: usize,
    cell: Option<isize>,
    scale: f32,
}

enum Reply {
    Frame(Frame),
    Clicked(bool),
    Closed,
}

pub(super) struct Probe {
    tx: mpsc::Sender<Reply>,
    driver: std::thread::JoinHandle<i32>,
}

impl Probe {
    pub(super) fn reply(&self, state: &LauncherState, width: i32, height: i32, scale: f32) {
        let cols = grid_cols(width, scale);
        let x = (30.0 * scale) as i32;
        let y = (grid_top(state, width, scale) + 12.0 * scale) as i32;
        let cell = (state.scroll_row * cols < state.filtered.len()
            && y < height - (FOOTER_H * scale) as i32)
            .then_some(((y as isize) << 16) | x as isize);
        let _ = self.tx.send(Reply::Frame(Frame {
            catalog: state.entries.len(),
            icons: state.icons.values().filter(|icon| icon.is_some()).count(),
            query: state.query.clone(),
            row: state.scroll_row,
            cell,
            scale,
        }));
    }

    pub(super) fn clicked(&self, app: bool) {
        let _ = self.tx.send(Reply::Clicked(app));
    }

    pub(super) fn finish(self) -> i32 {
        let _ = self.tx.send(Reply::Closed);
        self.driver.join().unwrap_or(1)
    }
}

fn query_pixels(hwnd: macdock_native::Hwnd, s: f32) -> Option<Vec<u32>> {
    use macdock_native::{capture::capture_rect, win32::get_window_rect, Rect};
    let rect = get_window_rect(hwnd)?;
    let region = Rect {
        left: rect.left + (56.0 * s) as i32,
        top: rect.top + (22.0 * s) as i32,
        right: rect.right - (84.0 * s) as i32,
        bottom: rect.top + (44.0 * s) as i32,
    };
    capture_rect(region).map(|(_, _, pixels)| pixels)
}

pub(super) fn start(
    data_dir: &str,
    hwnd: macdock_native::Hwnd,
    opened_at: Instant,
) -> Option<Probe> {
    std::env::var_os("MACDOCK_TEST_LAUNCHER_STEPS")?;
    *STEP.lock().unwrap() = Some("crear/dibujar ventana".into());
    let (tx, rx) = mpsc::channel();
    let trace = Path::new(data_dir).join("launcher-steps.txt");
    let driver = std::thread::spawn(move || {
        let mut file = std::fs::File::create(trace).unwrap();
        let mut wait = |label: &str, began: Instant| {
            let reply = rx.recv_timeout(LIMIT.saturating_sub(began.elapsed()));
            let elapsed = began.elapsed();
            writeln!(
                file,
                "{label}: {} ms, UI={}",
                elapsed.as_millis(),
                STEP.lock().unwrap().as_deref().unwrap_or("-"),
            )
            .unwrap();
            if elapsed >= LIMIT || reply.is_err() {
                std::process::exit(1);
            }
            reply.unwrap()
        };
        let mut frame = |label, began| {
            macdock_native::post_message(hwnd, PING, 0, 0);
            match wait(label, began) {
                Reply::Frame(frame) => frame,
                _ => std::process::exit(1),
            }
        };
        let mut current = frame("abrir", opened_at);
        let catalog_deadline = Instant::now() + Duration::from_secs(8);
        while current.catalog == 0 && Instant::now() < catalog_deadline {
            std::thread::sleep(Duration::from_millis(60));
            current = frame("catálogo/iconos", Instant::now());
        }
        if current.catalog == 0 {
            writeln!(file, "sin entradas del catálogo real").unwrap();
            macdock_native::post_message(hwnd, WM_CLOSE, 0, 0);
            return 1;
        }
        let began = Instant::now();
        let empty_pixels = query_pixels(hwnd, current.scale);
        macdock_native::post_message(hwnd, WM_KEYDOWN, 0x41, 1 | (0x1e << 16));
        let mut typed = frame("escribir", began);
        while typed.query.is_empty() && began.elapsed() < Duration::from_millis(350) {
            typed = frame("esperar texto traducido", began);
        }
        let changed_pixels = empty_pixels
            .zip(query_pixels(hwnd, typed.scale))
            .map(|(a, b)| {
                a.iter()
                    .zip(&b)
                    .filter(|(left, right)| left != right)
                    .count()
            })
            .unwrap_or(0);
        if typed.query.is_empty() || changed_pixels == 0 {
            writeln!(file, "píxeles de búsqueda distintos: {changed_pixels}").unwrap();
            macdock_native::post_message(hwnd, WM_CLOSE, 0, 0);
            return 1;
        }
        let began = Instant::now();
        macdock_native::post_message(hwnd, WM_MOUSEWHEEL, (-120i16 as u16 as usize) << 16, 0);
        let mut scrolled = frame("desplazar", began);
        while scrolled.icons == 0 && Instant::now() < catalog_deadline {
            std::thread::sleep(Duration::from_millis(60));
            scrolled = frame("esperar iconos sin bloquear", Instant::now());
        }
        let Some(cell) = scrolled.cell else {
            writeln!(file, "sin celda de aplicación visible").unwrap();
            macdock_native::post_message(hwnd, WM_CLOSE, 0, 0);
            return 1;
        };
        let began = Instant::now();
        macdock_native::post_message(hwnd, WM_LBUTTONDOWN, 1, cell);
        macdock_native::post_message(hwnd, 0x0202, 0, cell);
        let clicked = matches!(wait("clic", began), Reply::Clicked(true));
        let closed = matches!(wait("cerrar", began), Reply::Closed);
        writeln!(file, "píxeles de búsqueda distintos: {changed_pixels}").unwrap();
        writeln!(
            file,
            "entradas={} iconos={} consulta={:?} fila={} clic={} cerrado={}",
            scrolled.catalog, scrolled.icons, typed.query, scrolled.row, clicked, closed,
        )
        .unwrap();
        i32::from(
            scrolled.icons == 0
                || typed.query != "a"
                || scrolled.row <= typed.row
                || !clicked
                || !closed,
        )
    });
    Some(Probe { tx, driver })
}
