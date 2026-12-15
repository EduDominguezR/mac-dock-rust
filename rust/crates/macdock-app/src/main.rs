//! `Program.Main` (`Dock.cs`): mismo orden de banderas —
//! `--datos` primero (exit 2 si es inválido), sonda de batería,
//! `--finder/--spotlight/--exit/--trim` por mensaje a la ventana,
//! instalador/desinstalador por bandera o por nombre del .exe, la
//! instancia única y, sin banderas, el bucle real del Dock (Ola 0).

mod anim_engine;
mod battery_popup;
mod centro_window;
mod dock_window;
mod finder_window;
mod island_window;
mod menubar_window;

use macdock_battery::pnp::scan_pnp;
use macdock_core::config::Config;
use macdock_core::datadir::use_data_dir;
use macdock_native::{find_window, post_message, register_window_message, shell_execute_open};
use std::path::PathBuf;
use std::process::exit;

// Fuentes Inter embebidas (equivalente a los /resource de build.ps1);
// `#[used]` evita que el enlazador las descarte sin uso en la GUI aún.
#[used]
static INTER_REGULAR: &[u8] = include_bytes!("../../../../src/fonts/Inter-Regular.ttf");
#[used]
static INTER_MEDIUM: &[u8] = include_bytes!("../../../../src/fonts/Inter-Medium.ttf");
#[used]
static INTER_SEMIBOLD: &[u8] = include_bytes!("../../../../src/fonts/Inter-SemiBold.ttf");

const USAGE: &str = "\
MacDock 3.7.0 (Rust) — puerto en curso del MacDock de C#
Uso: MacDock [--datos <carpeta absoluta>] [opción]

  --datos <carpeta>   Datos aislados para pruebas (rechaza la carpeta real)
  --battery-probe     Lectura de baterías Bluetooth presentes (PnP)
  --finder            Abrir el Finder (mensaje a la ventana; si no hay, Explorer)
  --spotlight         Abrir Spotlight (mensaje a la ventana)
  --exit              Cerrar MacDock (mensaje a la ventana)
  --trim              Recortar memoria de la instancia en curso (mensaje)
  --install           Instalar (pendiente: solo en seco, ver docs)
  --uninstall         Desinstalar (pendiente: solo en seco, ver docs)
  --help, --version   Esta ayuda / versión

Sin opción arranca el Dock y permanece activo hasta --exit.
Se aceptan las variables MACDOCK_TEST_* conocidas (arnés de pruebas).
";

fn out(text: &str) {
    macdock_native::win32::console_println(text);
}

fn real_data_dir() -> String {
    match std::env::var_os("LOCALAPPDATA") {
        Some(base) => PathBuf::from(base)
            .join("MacDock")
            .to_string_lossy()
            .into_owned(),
        None => "MacDock".to_string(),
    }
}

fn battery_probe() -> i32 {
    let mut errors: Vec<String> = Vec::new();
    let readings = match scan_pnp() {
        Ok(r) => r,
        Err(e) => {
            errors.push(e);
            Vec::new()
        }
    };
    for error in &errors {
        out(error);
    }
    for d in &readings {
        let level = match d.porcentaje {
            Some(p) => format!("{p}%"),
            None => d
                .nivel
                .clone()
                .unwrap_or_else(|| "sin lectura actualizada".to_string()),
        };
        out(&format!(
            "{}: {} ({}), batería: {}",
            d.origen, d.nombre, d.id, level
        ));
    }
    if readings.is_empty() {
        out("BatteryHub: ningún periférico con lectura.");
    }
    if errors.is_empty() {
        0
    } else {
        1
    }
}

fn message_to_dock(message_name: Option<&str>, plain: Option<u32>) -> bool {
    let Some(hwnd) = find_window(None, Some("MacDockWindow")) else {
        return false;
    };
    let msg = match (message_name, plain) {
        (Some(name), _) => register_window_message(name),
        (_, Some(m)) => m,
        _ => return false,
    };
    post_message(hwnd, msg, 0, 0)
}

/// Linea con marca de tiempo local (dia/mes/ano hora:min:seg), como Program.Log.
fn log_timestamp() -> String {
    let (y, mo, d, _dow, hh, mm, ss) = macdock_native::win32::local_time();
    format!("{d:02}/{mo:02}/{y} {hh:02}:{mm:02}:{ss:02}")
}

/// Append a un registro en la carpeta de datos; rota error.log a
/// error.log.old al pasar de 256 KiB (Dock.cs:117-136).
fn append_log(data_dir: &str, file: &str, text: &str) {
    use std::io::Write;
    let dir = std::path::PathBuf::from(data_dir);
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(file);
    if file == "error.log" {
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.len() > 256 * 1024 {
                let old = dir.join("error.log.old");
                let _ = std::fs::remove_file(&old);
                let _ = std::fs::rename(&path, &old);
            }
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "{}  {}\r", log_timestamp(), text);
    }
}

/// Pánico del hilo principal a error.log (equivalente ligero del handler
/// de excepciones de Program.Main, Dock.cs:243-246).
fn install_crash_log(data_dir: &str) {
    let dir = data_dir.to_string();
    std::panic::set_hook(Box::new(move |info| {
        append_log(&dir, "error.log", &format!("panic: {info}"));
    }));
}

fn load_or_create_config(data_dir: &str) -> Config {
    let path = PathBuf::from(data_dir).join("config.ini");
    match std::fs::read_to_string(&path) {
        Ok(text) => Config::parse(&text),
        Err(_) => {
            // Como el ctor de Config: sin archivo, anclados iniciales y Save().
            let cfg = Config {
                lanzador_anclados_iniciales: true,
                ..Default::default()
            };
            if std::fs::create_dir_all(data_dir).is_ok() {
                let _ = std::fs::write(&path, cfg.to_ini_text());
            }
            cfg
        }
    }
}

fn main() {
    let raw_args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let real = real_data_dir();
    let (args, data_dir) = match use_data_dir(&raw_args, &real) {
        Ok(v) => v,
        Err(_) => exit(2),
    };

    // Las variables del arnés (MACDOCK_TEST_*) se conservan: están
    // aceptadas y no cambian el comportamiento sin la GUI instrumentada.
    let _test_arnes = std::env::vars().any(|(k, _)| k.starts_with("MACDOCK_TEST_"));

    macdock_native::win32::attach_parent_console();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        out(USAGE.trim_end());
        return;
    }
    if args.iter().any(|a| a == "--version") {
        out("MacDock 3.7.0 (Rust)");
        return;
    }
    if !args.is_empty() && args[0] == "--battery-probe" {
        exit(battery_probe());
    }
    if !args.is_empty() && (args[0] == "--finder" || args[0] == "--spotlight") {
        let name = if args[0] == "--finder" {
            "MacDockOpenFinder"
        } else {
            "MacDockOpenSpotlight"
        };
        if !message_to_dock(Some(name), None) && args[0] == "--finder" {
            shell_execute_open(std::path::Path::new("explorer.exe"));
        }
        return;
    }
    if !args.is_empty() && args[0] == "--exit" {
        message_to_dock(None, Some(0x0010)); // WM_CLOSE
        return;
    }
    if !args.is_empty() && args[0] == "--trim" {
        message_to_dock(Some("MacDockTrim"), None);
        return;
    }

    // Captura de un rectángulo de pantalla (puerta visual, tools/visual-diff.ps1).
    if let Ok(spec) = std::env::var("MACDOCK_TEST_CAPTURE_RECT") {
        let fields: Vec<&str> = spec.splitn(5, ',').collect();
        if fields.len() == 5 {
            let nums: Vec<i32> = fields[..4].iter().filter_map(|f| f.parse().ok()).collect();
            if nums.len() == 4 {
                let rect = macdock_native::Rect {
                    left: nums[0],
                    top: nums[1],
                    right: nums[0] + nums[2],
                    bottom: nums[1] + nums[3],
                };
                match macdock_native::capture::capture_rect(rect) {
                    Some((w, h, pixels)) => {
                        let bmp = macdock_native::capture::encode_bmp_argb(w, h, &pixels);
                        match std::fs::write(fields[4], bmp) {
                            Ok(()) => exit(0),
                            Err(_) => exit(1),
                        }
                    }
                    None => exit(1),
                }
            }
        }
        exit(2);
    }
    // Sondas de red (WinHTTP) y ventanas de prueba aisladas (Olas 1c/2).
    if !args.is_empty() && args[0] == "--lyrics-probe" {
        exit(lyrics_probe(&args[1..], &data_dir));
    }
    if !args.is_empty() && args[0] == "--weather-probe" {
        exit(weather_probe(&args[1..], &data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_GEOMETRY").is_some() {
        macdock_native::set_process_dpi_awareness_per_monitor_v2();
        let (gx, gy, gw, gh, gs, gex, gdl) = dock_window::dock_geometry(&data_dir);
        let _ = std::fs::write(
            std::path::Path::new(&data_dir).join("dock-geometry.txt"),
            format!("{gx},{gy},{gw},{gh},{gs},{gex},{gdl}"),
        );
        out(&format!("GEOMETRY {gx},{gy},{gw},{gh},{gs},{gex},{gdl}"));
        return;
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_WINDOW").is_some() {
        exit(dock_window::run_dock_test(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_BATTERY_POPUP_WINDOW").is_some() {
        exit(battery_popup::run_battery_popup_test(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_FINDER_WINDOW").is_some() {
        exit(finder_window::run_finder_test(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_ISLA_WINDOW").is_some() {
        exit(island_window::run_island_test(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_GLASS_LIGHT").is_some() {
        exit(test_glass_light(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_GLASS_GPU").is_some() {
        exit(test_glass_gpu(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_ANIM_WINDOW").is_some() {
        exit(test_anim_window(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_SPOTLIGHT_WINDOW").is_some() {
        exit(test_spotlight_window(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_QUICKLOOK_WINDOW").is_some() {
        exit(test_quicklook_window(&data_dir));
    }
    if std::env::var_os("MACDOCK_TEST_IDLE").is_some() {
        exit(test_idle_window());
    }
    if let Ok(stage) = std::env::var("MACDOCK_TEST_FLOOR") {
        exit(test_floor_stage(&stage));
    }

    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let uninstall =
        (!args.is_empty() && args[0] == "--uninstall") || exe_name == "desinstalar macdock";
    let install = !uninstall
        && ((!args.is_empty() && args[0] == "--install") || exe_name == "instalar macdock");
    if uninstall || install {
        out(&format!(
            "{}: implementación pendiente en el puerto Rust (Fase 4, solo en seco).",
            if uninstall { "Desinstalar" } else { "Instalar" }
        ));
        exit(3);
    }

    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _singleton = match macdock_native::Singleton::try_create("MacDock_Singleton_v1") {
        Some(s) => s,
        None => return, // ya hay una instancia, como el Mutex de Program.Main
    };
    install_crash_log(&data_dir);
    append_log(&data_dir, "arranque.log", "arranque");
    exit(dock_window::run_dock_window(&data_dir));
}

fn lyrics_probe(rest: &[String], data_dir: &str) -> i32 {
    let (title, artist) = if rest.len() == 1 {
        match rest[0].split_once('|') {
            Some((t, a)) => (t.to_string(), a.to_string()),
            None => (rest[0].clone(), String::new()),
        }
    } else if rest.len() >= 2 {
        (rest[0].clone(), rest[1..].join(" "))
    } else {
        out("Uso: --lyrics-probe \"Título|Artista\"");
        return 2;
    };
    let cache = macdock_media::lyrics::LyricsCache::new();
    let lines = cache.load(
        std::path::Path::new(data_dir),
        &title,
        &artist,
        &|| false,
        &macdock_media::lyrics::WinHttpLyricsFetcher,
    );
    if lines.is_empty() {
        out("sin letras");
        return 1;
    }
    for line in lines.iter().take(3) {
        out(&format!("[{:.2}] {}", line.at, line.text));
    }
    0
}

fn weather_probe(rest: &[String], data_dir: &str) -> i32 {
    let city = rest.join(" ");
    if city.trim().is_empty() {
        out("Uso: --weather-probe <ciudad>");
        return 2;
    }
    let path = macdock_media::weather::cache_path(std::path::Path::new(data_dir));
    let _ = std::fs::create_dir_all(data_dir);
    let fetched = macdock_media::weather::WinHttpWeatherFetcher::new();
    match macdock_media::weather::try_load(
        &path,
        &city,
        macdock_media::weather::now_ticks(),
        &fetched,
    ) {
        Some(w) => {
            out(&format!("{}: {}° código {}", city, w.temperature, w.code));
            0
        }
        None => {
            out("sin clima");
            1
        }
    }
}

/// Límites completos del monitor primario (la MenuBar usa Bounds, no
/// el área de trabajo: reserva su franja con AppBar).
fn primary_bounds() -> (i32, i32, i32, i32) {
    let monitors = macdock_native::monitors();
    let m = monitors
        .iter()
        .find(|m| m.primary)
        .or_else(|| monitors.first());
    match m {
        Some(m) => (
            m.bounds.left,
            m.bounds.top,
            m.bounds.right - m.bounds.left,
            m.bounds.bottom - m.bounds.top,
        ),
        None => (0, 0, 1920, 1080),
    }
}

fn primary_work() -> (i32, i32, i32, i32, f32) {
    let monitors = macdock_native::monitors();
    let m = monitors
        .iter()
        .find(|m| m.primary)
        .or_else(|| monitors.first());
    match m {
        Some(m) => (
            m.work.left,
            m.work.top,
            m.work.right - m.work.left,
            m.work.bottom - m.work.top,
            m.scale(),
        ),
        None => (0, 0, 1920, 1040, 1.0),
    }
}

fn save_capture(hwnd: macdock_native::Hwnd, path: &std::path::Path) -> bool {
    match macdock_native::capture::capture_window(hwnd) {
        Some((w, h, pixels)) => {
            let bmp = macdock_native::capture::encode_bmp_argb(w, h, &pixels);
            std::fs::write(path, bmp).is_ok()
        }
        None => false,
    }
}

fn draw_spotlight(
    canvas: &macdock_render::canvas::Canvas,
    width: i32,
    height: i32,
    s: f32,
    query: &str,
) {
    use macdock_native::gdiplus::RectF;
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        0xF228282C,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        18.0 * s,
    );
    let pad = (24.0 * s) as i32;
    let cy = height / 2;
    let r = (9.0 * s) as i32;
    canvas.stroke_ellipse(0xFF9696A0, 2.0 * s, pad, cy - r, r * 2, r * 2);
    canvas.draw_line(
        0xFF9696A0,
        2.0 * s,
        pad + r + (r / 2),
        cy + r - r / 3,
        pad + r + r,
        cy + r + (r / 2),
    );
    canvas.draw_text(
        if query.is_empty() { "Buscar" } else { query },
        macdock_render::canvas::FontKind::Regular,
        20.0 * s,
        RectF {
            x: (pad + (34.0 * s) as i32) as f32,
            y: (cy - (14.0 * s) as i32) as f32,
            width: 300.0 * s,
            height: 30.0 * s,
        },
        0xFFECECF0,
        false,
    );
    canvas.draw_text(
        "Alt + Espacio",
        macdock_render::canvas::FontKind::Regular,
        12.0 * s,
        RectF {
            x: (width as f32) - 150.0 * s,
            y: (cy - (9.0 * s) as i32) as f32,
            width: 126.0 * s,
            height: 20.0 * s,
        },
        0xFF9696A0,
        true,
    );
}

/// Spotlight persistente del runtime (Ola 0/F): ventana de entrada con
/// texto real; Esc o WM_CLOSE la cierra y destruye.
pub fn run_spotlight_window(data_dir: &str) -> i32 {
    use macdock_native::window::{pump_for, wait_for_message, LayeredWindow, WM_CLOSE};
    use std::cell::RefCell;
    use std::rc::Rc;
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_CHAR: u32 = 0x0102;
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let (wl, wt, ww, wh, scale) = primary_work();
    let width = (640.0 * scale) as i32;
    let height = (120.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh * 22) / 100;
    struct SpotState {
        query: String,
        closed: bool,
        dirty: bool,
    }
    let state = Rc::new(RefCell::new(SpotState {
        query: String::new(),
        closed: false,
        dirty: true,
    }));
    let handler_state = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockSpotlight",
        "Spotlight",
        x,
        y,
        width,
        height,
        Box::new(move |_hwnd, msg, w, _l| {
            let mut st = handler_state.borrow_mut();
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    match w {
                        0x1B => st.closed = true, // VK_ESCAPE
                        0x08 => {
                            st.query.pop();
                        } // VK_BACK
                        _ => {}
                    }
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    window.show_no_activate();
    draw_spotlight(&canvas, width, height, scale, "");
    state.borrow_mut().dirty = false;
    window.present(x, y, 255);
    loop {
        {
            let st = state.borrow();
            if st.closed {
                break;
            }
            if st.dirty {
                let q = st.query.clone();
                drop(st);
                draw_spotlight(&canvas, width, height, scale, &q);
                window.present(x, y, 255);
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        if wait_for_message(Some(250)) {
            pump_for(0, &mut || {});
        }
    }
    window.destroy();
    0
}

/// Ola 2: ventana Spotlight en capa con GDI+, banco de 60 fotogramas y
/// captura BMP en la carpeta de datos aislada para el diff visual.
fn test_spotlight_window(data_dir: &str) -> i32 {
    use macdock_native::window::{pump_for, LayeredWindow};
    if let Ok(n) = std::env::var("MACDOCK_TEST_SPOTLIGHT_CYCLES") {
        if let Ok(cycles) = n.parse::<usize>() {
            if cycles > 1 {
                return test_window_cycles(cycles, data_dir);
            }
        }
    }
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let (wl, wt, ww, wh, scale) = primary_work();
    let width = (640.0 * scale) as i32;
    let height = (120.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh * 22) / 100;
    let Some(mut window) = LayeredWindow::create(
        "MacDockSpotlightTest",
        "Spotlight",
        x,
        y,
        width,
        height,
        Box::new(|_, _, _, _| None),
    ) else {
        out("SPOTLIGHT_WINDOW_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        out("SPOTLIGHT_WINDOW_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) else {
        out("SPOTLIGHT_WINDOW_FAIL sin canvas GDI+");
        return 1;
    };
    window.show_no_activate();
    let s = scale;
    let mut stats = macdock_render::FrameStats::new();
    for _ in 0..60 {
        let started = std::time::Instant::now();
        draw_spotlight(&canvas, width, height, s, "");
        window.present(x, y, 255);
        stats.push(started.elapsed().as_secs_f64() * 1000.0);
        pump_for(2, &mut || {});
    }
    let _ = std::fs::create_dir_all(data_dir);
    let bmp_path = std::path::Path::new(data_dir).join("spotlight.bmp");
    let captured = save_capture(window.hwnd(), &bmp_path);
    let dpi = (scale * 96.0).round() as u32;
    out(&format!(
        "Fotogramas (prueba): {}",
        stats.summary_line(scale as f64, dpi)
    ));
    out(&format!(
        "SPOTLIGHT_WINDOW_{} {} ({}x{})",
        if captured { "OK" } else { "FAIL captura" },
        bmp_path.display(),
        width,
        height
    ));
    window.destroy();
    if captured {
        0
    } else {
        1
    }
}

/// Ola 2: Quick Look de texto en capa (sin handlers COM todavía).
fn test_quicklook_window(data_dir: &str) -> i32 {
    use macdock_native::gdiplus::RectF;
    use macdock_native::window::{pump_for, LayeredWindow};
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let dir = std::path::Path::new(data_dir);
    let _ = std::fs::create_dir_all(dir);
    let file = std::env::var_os("MACDOCK_TEST_QUICKLOOK_FILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| dir.join("quicklook-test.txt"));
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => {
            let sample = "Vista previa de texto\nSegunda línea con acentos: áéíóú ñ\nTercera línea de Quick Look\n".repeat(4);
            let _ = std::fs::write(&file, &sample);
            sample
        }
    };
    let (wl, wt, ww, wh, scale) = primary_work();
    let width = (560.0 * scale) as i32;
    let height = (380.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let Some(mut window) = LayeredWindow::create(
        "MacDockQuickLookTest",
        "Quick Look",
        x,
        y,
        width,
        height,
        Box::new(|_, _, _, _| None),
    ) else {
        out("QUICKLOOK_WINDOW_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        out("QUICKLOOK_WINDOW_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) else {
        out("QUICKLOOK_WINDOW_FAIL sin canvas GDI+");
        return 1;
    };
    window.show_no_activate();
    let mut stats = macdock_render::FrameStats::new();
    for _ in 0..30 {
        let started = std::time::Instant::now();
        canvas.clear(0, width, height);
        canvas.fill_rounded_rect(
            0xFFF6F6F8,
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            12.0 * scale,
        );
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        canvas.draw_text(
            &name,
            macdock_render::canvas::FontKind::SemiBold,
            15.0 * scale,
            RectF {
                x: 20.0 * scale,
                y: 14.0 * scale,
                width: width as f32 - 40.0 * scale,
                height: 24.0 * scale,
            },
            0xFF1C1C1E,
            false,
        );
        for (i, line) in text.lines().take(14).enumerate() {
            canvas.draw_text(
                line,
                macdock_render::canvas::FontKind::Regular,
                15.0 * scale,
                RectF {
                    x: 20.0 * scale,
                    y: (52.0 + i as f32 * 24.0) * scale,
                    width: width as f32 - 40.0 * scale,
                    height: 22.0 * scale,
                },
                0xFF1C1C20,
                false,
            );
        }
        window.present(x, y, 255);
        stats.push(started.elapsed().as_secs_f64() * 1000.0);
        pump_for(2, &mut || {});
    }
    let bmp_path = dir.join("quicklook.bmp");
    let captured = save_capture(window.hwnd(), &bmp_path);
    let dpi = (scale * 96.0).round() as u32;
    out(&format!(
        "Fotogramas (prueba): {}",
        stats.summary_line(scale as f64, dpi)
    ));
    out(&format!(
        "QUICKLOOK_WINDOW_{} {}",
        if captured { "OK" } else { "FAIL captura" },
        bmp_path.display()
    ));
    window.destroy();
    if captured {
        0
    } else {
        1
    }
}

/// Ola A: ventana de prueba animada (apertura → Genie → cierre) con el
/// motor real, captura a mitad del Genie y banco de fotogramas.
fn test_anim_window(data_dir: &str) -> i32 {
    use macdock_dock::animations::WindowAnimationConfig;
    use macdock_native::gdiplus::RectF;
    use macdock_native::window::{pump_for, LayeredWindow};
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let (wl, wt, ww, wh, scale) = primary_work();
    let width = (480.0 * scale) as i32;
    let height = (220.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let Some(mut target) = LayeredWindow::create(
        "MacDockAnimTestTarget",
        "Prueba",
        x,
        y,
        width,
        height,
        Box::new(|_, _, _, _| None),
    ) else {
        out("ANIM_WINDOW_FAIL crear destino");
        return 1;
    };
    let Some(dc) = target.dc() else {
        out("ANIM_WINDOW_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) else {
        out("ANIM_WINDOW_FAIL sin canvas");
        return 1;
    };
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        0xFFF6F6F8,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        14.0 * scale,
    );
    canvas.fill_rect(
        0xFF0A84FF,
        (20.0 * scale) as i32,
        (64.0 * scale) as i32,
        (180.0 * scale) as i32,
        (28.0 * scale) as i32,
    );
    canvas.draw_text(
        "Ventana de prueba",
        macdock_render::canvas::FontKind::SemiBold,
        22.0 * scale,
        RectF {
            x: 20.0 * scale,
            y: 20.0 * scale,
            width: width as f32 - 40.0 * scale,
            height: 30.0 * scale,
        },
        0xFF1C1C1E,
        false,
    );
    target.present(x, y, 255);
    target.show_no_activate();
    pump_for(500, &mut || {});

    let mut engine = anim_engine::AnimEngine::new(WindowAnimationConfig {
        anim_ventanas: true,
        ..WindowAnimationConfig::default()
    });
    engine.log = true;
    engine.fallback_target = (wl + ww / 2, wt + wh - (28.0 * scale) as i32);
    let hwnd = target.hwnd();
    if !engine.test_capture(hwnd) {
        out("ANIM_WINDOW_FAIL captura inicial");
        return 1;
    }
    // La ventana real se oculta y el overlay hace la apertura.
    macdock_native::win32::show_window(hwnd, 0);
    engine.test_start_open(hwnd);
    run_engine_until_done(&mut engine);

    engine.test_start_genie(hwnd);
    // Captura a mitad del Genie.
    let genie_started = std::time::Instant::now();
    let mut captured = false;
    while engine.active_count() > 0 && genie_started.elapsed().as_millis() < 1500 {
        pump_for(2, &mut || engine.tick());
        if !captured && genie_started.elapsed().as_millis() > 120 {
            if let Some(oh) = engine.overlay_hwnds().first().copied() {
                let bmp = std::path::Path::new(data_dir).join("anim-genie.bmp");
                captured = save_capture(oh, &bmp);
            }
        }
    }

    engine.test_start_close(hwnd);
    run_engine_until_done(&mut engine);

    let dpi = (scale * 96.0).round() as u32;
    let summary = engine.stats.summary_line(scale as f64, dpi);
    out(&format!("Fotogramas (prueba): {summary}"));
    let report = std::path::Path::new(data_dir).join("anim-frames.txt");
    let _ = std::fs::write(
        &report,
        format!(
            "{summary}\ncaptura_genie={captured}\nframes={}\n",
            engine.stats.len()
        ),
    );
    engine.destroy_all();
    target.destroy();
    if captured && !engine.stats.is_empty() {
        out("ANIM_WINDOW_OK");
        0
    } else {
        out("ANIM_WINDOW_FAIL sin captura o sin fotogramas");
        1
    }
}

fn run_engine_until_done(engine: &mut anim_engine::AnimEngine) {
    let started = std::time::Instant::now();
    while engine.active_count() > 0 && started.elapsed().as_millis() < 3000 {
        macdock_native::window::pump_for(2, &mut || engine.tick());
    }
}

/// 60 ciclos crear/dibujar/destruir (fugas: handles y Private planos).
fn test_window_cycles(cycles: usize, data_dir: &str) -> i32 {
    let log_path = std::path::Path::new(data_dir).join("cycles.log");
    let _ = std::fs::create_dir_all(data_dir);
    let log = |line: &str| {
        out(line);
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = writeln!(f, "{line}");
        }
    };
    use macdock_native::gdiplus::RectF;
    use macdock_native::window::{pump_for, LayeredWindow};
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let (wl, wt, _, _, scale) = primary_work();
    let width = (320.0 * scale) as i32;
    let height = (80.0 * scale) as i32;
    let h0 = macdock_native::win32::process_handle_count();
    let p0 = macdock_native::win32::process_private_bytes();
    log(&format!(
        "CICLOS inicio handles={h0} private={}",
        p0 as f64 / 1048576.0
    ));
    for i in 0..cycles {
        let Some(mut window) = LayeredWindow::create(
            "MacDockCycleTest",
            "Ciclo",
            wl + 10,
            wt + 10,
            width,
            height,
            Box::new(|_, _, _, _| None),
        ) else {
            log("CICLOS_FAIL crear ventana");
            return 1;
        };
        if let Some(dc) = window.dc() {
            if let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) {
                canvas.fill_rounded_rect(
                    0xFF28282C,
                    RectF {
                        x: 0.0,
                        y: 0.0,
                        width: width as f32,
                        height: height as f32,
                    },
                    12.0 * scale,
                );
                canvas.draw_text(
                    "ciclo",
                    macdock_render::canvas::FontKind::Regular,
                    16.0 * scale,
                    RectF {
                        x: 16.0 * scale,
                        y: 16.0 * scale,
                        width: 200.0 * scale,
                        height: 24.0 * scale,
                    },
                    0xFFECECF0,
                    false,
                );
            }
        }
        window.show_no_activate();
        window.present(wl + 10, wt + 10, 255);
        pump_for(2, &mut || {});
        window.destroy();
        drop(window);
        if (i + 1) % 10 == 0 || i + 1 == cycles {
            let h = macdock_native::win32::process_handle_count();
            let p = macdock_native::win32::process_private_bytes();
            log(&format!(
                "CICLOS {} handles={} private={:.2}",
                i + 1,
                h,
                p as f64 / 1048576.0
            ));
        }
    }
    let _ = p0;
    0
}

/// Proceso inactivo con ventana oculta para medir el coste base con
/// tools/medir.ps1 (no es el reposo del Dock: NO VERIFICADO como tal).
/// Etapas del piso de memoria (docs/RUST-MEMORIA.md): a = bucle vacío,
/// b = +GDI+ (token + lienzo 1×1 + fuente), c = + ventana en capa del
/// tamaño del Dock. La (d) es el runtime real con 13 iconos.
fn test_floor_stage(stage: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let ms: u64 = std::env::var("MACDOCK_TEST_FLOOR_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300_000);
    let tid = macdock_native::window::current_thread_id();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        macdock_native::window::post_quit_to_thread(tid);
    });
    match stage {
        "a" => {
            macdock_native::window::run_blocking();
            0
        }
        "b" => {
            let surf = macdock_native::LayeredSurface::create(0, 1, 1);
            if let Some(s) = &surf {
                if let Some(c) = macdock_render::canvas::Canvas::from_hdc(s.dc()) {
                    c.draw_text(
                        "Medir",
                        macdock_render::canvas::FontKind::Regular,
                        14.0,
                        macdock_native::gdiplus::RectF {
                            x: 0.0,
                            y: 0.0,
                            width: 100.0,
                            height: 20.0,
                        },
                        0xFF000000,
                        false,
                    );
                }
            }
            macdock_native::window::run_blocking();
            0
        }
        "c" => {
            use macdock_native::window::LayeredWindow;
            let Some(mut window) = LayeredWindow::create(
                "MacDockFloorTest",
                "floor",
                300,
                800,
                1302,
                193,
                Box::new(|_, _, _, _| None),
            ) else {
                return 1;
            };
            window.show_no_activate();
            if let Some(dc) = window.dc() {
                if let Some(c) = macdock_render::canvas::Canvas::from_hdc(dc) {
                    c.clear(0, 1302, 193);
                }
            }
            window.present(300, 800, 255);
            macdock_native::window::run_blocking();
            window.destroy();
            0
        }
        _ => 2,
    }
}

// ---------- K0: experimento del cristal (T2) ----------

fn glass_blur(px: &[u32], w: i32, h: i32, radius: i32, passes: usize) -> Vec<u32> {
    let (w, h) = (w.max(1) as usize, h.max(1) as usize);
    let mut cur: Vec<u32> = px.to_vec();
    let mut tmp = vec![0u32; w * h];
    let chan = |v: u32, shift: u32| -> i32 { ((v >> shift) & 0xFF) as i32 };
    for _ in 0..passes {
        // Horizontal
        for y in 0..h {
            for x in 0..w {
                let (mut sa, mut sr, mut sg, mut sb, mut n) = (0i32, 0i32, 0i32, 0i32, 0i32);
                for k in -radius..=radius {
                    let xx = (x as i32 + k).clamp(0, w as i32 - 1) as usize;
                    let v = cur[y * w + xx];
                    sa += chan(v, 24);
                    sr += chan(v, 16);
                    sg += chan(v, 8);
                    sb += chan(v, 0);
                    n += 1;
                }
                tmp[y * w + x] = (((sa / n) as u32) << 24)
                    | (((sr / n) as u32) << 16)
                    | (((sg / n) as u32) << 8)
                    | ((sb / n) as u32);
            }
        }
        std::mem::swap(&mut cur, &mut tmp);
        // Vertical
        for y in 0..h {
            for x in 0..w {
                let (mut sa, mut sr, mut sg, mut sb, mut n) = (0i32, 0i32, 0i32, 0i32, 0i32);
                for k in -radius..=radius {
                    let yy = (y as i32 + k).clamp(0, h as i32 - 1) as usize;
                    let v = cur[yy * w + x];
                    sa += chan(v, 24);
                    sr += chan(v, 16);
                    sg += chan(v, 8);
                    sb += chan(v, 0);
                    n += 1;
                }
                tmp[y * w + x] = (((sa / n) as u32) << 24)
                    | (((sr / n) as u32) << 16)
                    | (((sg / n) as u32) << 8)
                    | ((sb / n) as u32);
            }
        }
        std::mem::swap(&mut cur, &mut tmp);
    }
    cur
}

fn glass_downscale_avg(px: &[u32], w: i32, h: i32, f: i32) -> (Vec<u32>, i32, i32) {
    let (w, h, f) = (w.max(1), h.max(1), f.max(1));
    let (ow, oh) = ((w + f - 1) / f, (h + f - 1) / f);
    let mut out = vec![0u32; (ow * oh) as usize];
    for oy in 0..oh {
        for ox in 0..ow {
            let (mut sa, mut sr, mut sg, mut sb, mut n) = (0i64, 0i64, 0i64, 0i64, 0i64);
            for dy in 0..f {
                for dx in 0..f {
                    let (x, y) = (ox * f + dx, oy * f + dy);
                    if x < w && y < h {
                        let v = px[(y * w + x) as usize];
                        sa += ((v >> 24) & 0xFF) as i64;
                        sr += ((v >> 16) & 0xFF) as i64;
                        sg += ((v >> 8) & 0xFF) as i64;
                        sb += (v & 0xFF) as i64;
                        n += 1;
                    }
                }
            }
            out[(oy * ow + ox) as usize] = (((sa / n.max(1)) as u32) << 24)
                | (((sr / n.max(1)) as u32) << 16)
                | (((sg / n.max(1)) as u32) << 8)
                | ((sb / n.max(1)) as u32);
        }
    }
    (out, ow, oh)
}

/// Referencia de fidelidad: difiere >8 por canal entre la salida del
/// pipeline (pequeña desenfocada reescalada lineal) y el desenfoque a
/// resolución completa equivalente (radio × factor).
fn glass_fidelity(
    small_blurred: &[u32],
    sw: i32,
    sh: i32,
    full_ref_blurred: &[u32],
    w: i32,
    h: i32,
) -> f64 {
    let mut out = 0usize;
    let mut tot = 0usize;
    for y in 0..h {
        for x in 0..w {
            let sx = (x * sw / w).min(sw - 1).max(0) as usize;
            let sy = (y * sh / h).min(sh - 1).max(0) as usize;
            let a = small_blurred[sy * sw as usize + sx];
            let b = full_ref_blurred[(y * w + x) as usize];
            tot += 1;
            // Solo RGB: la captura de pantalla trae alfa 0 en GDI.
            let d = (0..3).map(|s| ((a >> (s * 8)) & 0xFF).abs_diff((b >> (s * 8)) & 0xFF));
            if d.max().unwrap_or(0) > 8 {
                out += 1;
            }
        }
    }
    100.0 * out as f64 / tot.max(1) as f64
}

/// Sonda WDA_EXCLUDEFROMCAPTURE sobre la ventana del experimento:
/// rellena magenta, activa la exclusión y captura el centro por GDI
/// (BitBlt). Devuelve (con exclusión no se ve magenta, sin ella sí).
fn glass_wda_probe(
    window: &macdock_native::window::LayeredWindow,
    canvas: &macdock_render::canvas::Canvas,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> (bool, bool) {
    let center = macdock_native::Rect {
        left: x + w / 2 - 5,
        top: y + h / 2 - 5,
        right: x + w / 2 + 5,
        bottom: y + h / 2 + 5,
    };
    let sample = |capture: &dyn Fn() -> Option<Vec<u32>>| -> bool {
        match capture() {
            Some(px) => {
                let c = px[px.len() / 2];
                (c & 0xFF) > 200 && ((c >> 8) & 0xFF) < 80 && ((c >> 16) & 0xFF) > 200
            }
            None => false,
        }
    };
    canvas.fill_rect(0xFFFF00FF, 0, 0, w, h);
    window.present(x, y, 255);
    macdock_native::window::pump_for(150, &mut || {});
    let excluded_ok = macdock_native::win32::set_window_display_affinity(window.hwnd(), 0x11);
    macdock_native::window::pump_for(300, &mut || {});
    let with_excl = sample(&|| macdock_native::capture::capture_rect(center).map(|(_, _, p)| p));
    macdock_native::win32::set_window_display_affinity(window.hwnd(), 0);
    macdock_native::window::pump_for(300, &mut || {});
    let without_excl = sample(&|| macdock_native::capture::capture_rect(center).map(|(_, _, p)| p));
    (excluded_ok && !with_excl, without_excl)
}

#[allow(clippy::too_many_arguments)] // espejo de la presentación con rect
fn glass_present_blurred(
    canvas: &macdock_render::canvas::Canvas,
    window: &macdock_native::window::LayeredWindow,
    small: &[u32],
    sw: i32,
    sh: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> bool {
    let Some(img) = macdock_native::gdiplus::BitmapImage::from_argb_pixels(sw, sh, small) else {
        return false;
    };
    canvas.clear(0, w, h);
    canvas.graphics().set_interpolation_high_quality_bicubic();
    canvas.draw_image_rect_f(
        &img,
        macdock_native::gdiplus::RectF {
            x: 0.0,
            y: 0.0,
            width: w as f32,
            height: h as f32,
        },
    );
    window.present(x, y, 255)
}

/// K0 ligera: captura reducida por GDI (StretchBlt HALFTONE) +
/// desenfoque en baja resolución en CPU + reescalado bicúbico.
fn test_glass_light(data_dir: &str) -> i32 {
    use macdock_native::window::LayeredWindow;
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let dir = std::path::Path::new(data_dir);
    let (gx, gy, gw, gh, _gs, _ex, _dl) = dock_window::dock_geometry(data_dir);
    let factor: i32 = 8;
    let (sw, sh) = (
        ((gw + factor - 1) / factor).max(1),
        ((gh + factor - 1) / factor).max(1),
    );
    let rect = macdock_native::Rect {
        left: gx,
        top: gy,
        right: gx + gw,
        bottom: gy + gh,
    };
    let Some(mut window) = LayeredWindow::create(
        "MacDockGlassLight",
        "Cristal ligero",
        gx,
        gy,
        gw,
        gh,
        Box::new(|_, _, _, _| None),
    ) else {
        out("GLASS_LIGHT_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        out("GLASS_LIGHT_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) else {
        out("GLASS_LIGHT_FAIL sin canvas");
        return 1;
    };
    window.show_no_activate();
    // Sin autocaptura durante el bucle (la ventana se excluye de la
    // captura de pantalla; probado en la sonda WDA posterior).
    macdock_native::win32::set_window_display_affinity(window.hwnd(), 0x11);
    let p_before = macdock_native::win32::process_private_bytes();
    let (mut t_cap, mut t_blur, mut t_comp) = (0.0f64, 0.0f64, 0.0f64);
    let mut frames = 0usize;
    let mut last_small: Vec<u32> = Vec::new();
    for _ in 0..30 {
        let t0 = std::time::Instant::now();
        let got = macdock_native::capture::capture_rect_scaled(rect, sw, sh);
        t_cap += t0.elapsed().as_secs_f64() * 1000.0;
        let Some((_w, _h, mut small)) = got else {
            continue;
        };
        for px in small.iter_mut() {
            *px |= 0xFF00_0000;
        }
        let t1 = std::time::Instant::now();
        let blurred = glass_blur(&small, sw, sh, 3, 2);
        t_blur += t1.elapsed().as_secs_f64() * 1000.0;
        let t2 = std::time::Instant::now();
        if glass_present_blurred(&canvas, &window, &blurred, sw, sh, gx, gy, gw, gh) {
            frames += 1;
            last_small = blurred;
        }
        t_comp += t2.elapsed().as_secs_f64() * 1000.0;
        macdock_native::window::pump_for(33, &mut || {});
    }
    // Coste de la captura completa 1:1 (BitBlt) como referencia para
    // la variante de producción (BitBlt + reducción en CPU).
    let t_full0 = std::time::Instant::now();
    let mut full_ok = 0usize;
    for _ in 0..10 {
        if macdock_native::capture::capture_rect(rect).is_some() {
            full_ok += 1;
        }
    }
    let full_ms = t_full0.elapsed().as_secs_f64() * 1000.0 / 10.0;
    let _ = full_ok;
    let p_after = macdock_native::win32::process_private_bytes();
    // Fidelidad primero (la sonda WDA repinta la ventana de magenta).
    let fidelity = match macdock_native::capture::capture_rect(rect) {
        Some((_w2, _h2, full)) if !last_small.is_empty() => {
            let ref_blur = glass_blur(&full, gw, gh, 3 * factor, 2);
            glass_fidelity(&last_small, sw, sh, &ref_blur, gw, gh)
        }
        _ => -1.0,
    };
    let (wda_excl, wda_control) = glass_wda_probe(&window, &canvas, gx, gy, gw, gh);
    let _ = crate::save_capture(window.hwnd(), &dir.join("glass-light.bmp"));
    let line = format!(
        "GLASS_LIGHT frames={frames} cap_ms={:.2} cap_full_bitblt_ms={:.2} blur_ms={:.2} comp_ms={:.2} privado_delta={} wda_excluida={} wda_control={} fidelidad_fuera8={:.2}%",
        t_cap / 30.0,
        full_ms,
        t_blur / 30.0,
        t_comp / 30.0,
        p_after as i64 - p_before as i64,
        wda_excl,
        wda_control,
        fidelity
    );
    out(&line);
    let _ = std::fs::write(
        dir.join("glass-light.txt"),
        format!("{line}\nprivado_antes={p_before}\nprivado_despues={p_after}\n"),
    );
    window.destroy();
    if frames >= 25 {
        out("GLASS_LIGHT_OK");
        0
    } else {
        out("GLASS_LIGHT_FAIL");
        1
    }
}

/// K0 GPU: DXGI Desktop Duplication + D3D11 (un dispositivo, staging).
fn test_glass_gpu(data_dir: &str) -> i32 {
    use macdock_native::window::LayeredWindow;
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let dir = std::path::Path::new(data_dir);
    let (gx, gy, gw, gh, _gs, _ex, _dl) = dock_window::dock_geometry(data_dir);
    let p_before = macdock_native::win32::process_private_bytes();
    let Some(mut dup) = macdock_native::deskdup::DeskDup::create() else {
        out("GLASS_GPU_FAIL sin dispositivo D3D11/DXGI");
        return 1;
    };
    let p_device = macdock_native::win32::process_private_bytes();
    let Some(mut window) = LayeredWindow::create(
        "MacDockGlassGpu",
        "Cristal GPU",
        gx,
        gy,
        gw,
        gh,
        Box::new(|_, _, _, _| None),
    ) else {
        out("GLASS_GPU_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        out("GLASS_GPU_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dc) else {
        out("GLASS_GPU_FAIL sin canvas");
        return 1;
    };
    window.show_no_activate();
    let factor: i32 = 8;
    let (mut t_acq, mut t_proc) = (0.0f64, 0.0f64);
    let mut frames = 0usize;
    let mut last_small: Vec<u32> = Vec::new();
    let (mut sw_u, mut sh_u) = (0i32, 0i32);
    for _ in 0..30 {
        let t0 = std::time::Instant::now();
        let got = dup.acquire_region((gx, gy, gx + gw, gy + gh), 50);
        t_acq += t0.elapsed().as_secs_f64() * 1000.0;
        let Some(full) = got else {
            macdock_native::window::pump_for(16, &mut || {});
            continue;
        };
        let t1 = std::time::Instant::now();
        let (small, sw, sh) = glass_downscale_avg(&full, gw, gh, factor);
        let blurred = glass_blur(&small, sw, sh, 3, 2);
        (sw_u, sh_u) = (sw, sh);
        if glass_present_blurred(&canvas, &window, &blurred, sw, sh, gx, gy, gw, gh) {
            frames += 1;
            last_small = blurred;
        }
        t_proc += t1.elapsed().as_secs_f64() * 1000.0;
        macdock_native::window::pump_for(16, &mut || {});
    }
    let p_after = macdock_native::win32::process_private_bytes();
    let fidelity = match macdock_native::capture::capture_rect(macdock_native::Rect {
        left: gx,
        top: gy,
        right: gx + gw,
        bottom: gy + gh,
    }) {
        Some((_w2, _h2, full)) if !last_small.is_empty() => {
            let ref_blur = glass_blur(&full, gw, gh, 3 * factor, 2);
            glass_fidelity(&last_small, sw_u, sh_u, &ref_blur, gw, gh)
        }
        _ => -1.0,
    };
    // Sonda WDA con Desktop Duplication: magenta excluido o capturado.
    let center_at = |dup: &mut macdock_native::deskdup::DeskDup| -> bool {
        match dup.acquire_region((gx, gy, gx + gw, gy + gh), 250) {
            Some(px) => {
                let c = px[px.len() / 2];
                (c & 0xFF) > 200 && ((c >> 8) & 0xFF) < 80 && ((c >> 16) & 0xFF) > 200
            }
            None => false,
        }
    };
    canvas.fill_rect(0xFFFF00FF, 0, 0, gw, gh);
    window.present(gx, gy, 255);
    macdock_native::window::pump_for(300, &mut || {});
    let wda_set = macdock_native::win32::set_window_display_affinity(window.hwnd(), 0x11);
    macdock_native::window::pump_for(300, &mut || {});
    let gpu_wda_excluded = wda_set && !center_at(&mut dup);
    macdock_native::win32::set_window_display_affinity(window.hwnd(), 0);
    macdock_native::window::pump_for(300, &mut || {});
    let gpu_wda_control = center_at(&mut dup);
    let _ = crate::save_capture(window.hwnd(), &dir.join("glass-gpu.bmp"));
    let line = format!(
        "GLASS_GPU frames={frames} acq_ms={:.2} proc_ms={:.2} privado_dispositivo={} privado_total={} fidelidad_fuera8={:.2}% wda_excluida={} wda_control={}",
        t_acq / 30.0,
        t_proc / 30.0,
        p_device as i64 - p_before as i64,
        p_after as i64 - p_before as i64,
        fidelity,
        gpu_wda_excluded,
        gpu_wda_control
    );
    out(&line);
    let _ = std::fs::write(
        dir.join("glass-gpu.txt"),
        format!("{line}\nprivado_antes={p_before}\nprivado_despues={p_after}\n"),
    );
    window.destroy();
    if frames >= 10 {
        out("GLASS_GPU_OK");
        0
    } else {
        out("GLASS_GPU_FAIL sin fotogramas");
        1
    }
}

fn test_idle_window() -> i32 {
    use macdock_native::window::LayeredWindow;
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let ms: u64 = std::env::var("MACDOCK_TEST_IDLE_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(60_000);
    let Some(mut window) = LayeredWindow::create(
        "MacDockIdleTest",
        "",
        -100,
        -100,
        1,
        1,
        Box::new(|_, _, _, _| None),
    ) else {
        out("IDLE_FAIL crear ventana");
        return 1;
    };
    out("IDLE_RUNNING");
    // Despierta el bucle bloqueante al cabo de `ms` (como un WM_CLOSE retardado).
    let tid = macdock_native::window::current_thread_id();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        macdock_native::window::post_quit_to_thread(tid);
    });
    macdock_native::window::run_blocking();
    window.destroy();
    out("IDLE_OK");
    0
}
