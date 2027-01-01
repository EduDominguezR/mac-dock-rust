//! `Program.Main` (`Dock.cs`): mismo orden de banderas —
//! `--datos` primero (exit 2 si es inválido), sonda de batería,
//! `--finder/--spotlight/--exit/--trim` por mensaje a la ventana,
//! instalador/desinstalador por bandera o por nombre del .exe, la
//! instancia única y, sin banderas, el bucle real del Dock (Ola 0).

// Sin el arnés de pruebas quedan ayudantes de sonda sin uso en
// release; se silencian solo en esa configuración (P3).
#![cfg_attr(not(feature = "test-harness"), allow(dead_code))]

mod anim_engine;
mod battery_popup;
mod centro_drawer;
mod centro_window;
mod context_menu;
#[cfg(feature = "test-harness")]
mod crash_stack;
mod desktop_menu;
mod dock_utilities;
mod dock_window;
mod finder_window;
mod game_mode;
mod glass_engine;
mod island_window;
mod launcher_window;
mod menubar_window;
mod mixer;
mod modal_loop;
mod panel_motion;
mod player_window;
mod power_ui;
mod settings_icons;
mod settings_window;
mod settings_windows;
mod taskbar;
mod tray_controller;
mod ui_worker;
mod volume_hud;
mod volume_popup;
mod widgets;
mod windows_tuning_backend;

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
EDRIONYX 3.7.0 (Rust)
Uso: Edrionyx.exe [--datos <carpeta absoluta>] [opción]

  --datos <carpeta>   Datos aislados para pruebas (rechaza la carpeta real)
  --primer-plano     Activar el Dock de diagnóstico con --datos bajo TEMP
  --battery-probe     Lectura de baterías Bluetooth presentes (PnP)
  --finder            Abrir el Finder (mensaje a la ventana; si no hay, Explorer)
  --spotlight         Abrir Spotlight (mensaje a la ventana)
  --launcher          Abrir el Lanzador (mensaje a la ventana)
  --settings          Abrir Ajustes (mensaje a la ventana)
  --exit              Cerrar EDRIONYX (mensaje a la ventana)
  --trim              Recortar memoria de la instancia en curso (mensaje)
  --install           Instalar para el usuario actual
  --uninstall         Desinstalar (pendiente: solo en seco, ver docs)
  --help, --version   Esta ayuda / versión

Sin opción arranca el Dock y permanece activo hasta --exit.
Se aceptan las variables del arnés de pruebas conocidas.
";

fn out(text: &str) {
    macdock_native::win32::console_println(text);
}

#[cfg(feature = "test-harness")]
const TEST_PREFIX: &str = "MACDOCK_TEST_";
#[cfg(not(feature = "test-harness"))]
const TEST_PREFIX: &str = "__macdock_sin_arnes__";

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
    let Some(hwnd) =
        find_window(None, Some("EDRIONYX")).or_else(|| find_window(None, Some("MacDockWindow")))
    else {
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

/// Dedup de `Program.Log` (Dock.cs:94-115): cola de 60 s, máximo 30
/// entradas; el mismo texto dentro de 5 s se descarta sin encolar.
struct LogDedup {
    recent: std::collections::VecDeque<(i64, String)>,
}

impl LogDedup {
    const fn new() -> Self {
        Self {
            recent: std::collections::VecDeque::new(),
        }
    }

    fn offer(&mut self, text: &str, now_ms: i64) -> bool {
        while let Some((t, _)) = self.recent.front() {
            if now_ms - *t >= 60_000 {
                self.recent.pop_front();
            } else {
                break;
            }
        }
        if self.recent.len() >= 30 {
            return false;
        }
        if self
            .recent
            .iter()
            .any(|(t, v)| now_ms - *t < 5_000 && v == text)
        {
            return false;
        }
        self.recent.push_back((now_ms, text.to_string()));
        true
    }
}

static LOG_DEDUP: std::sync::Mutex<LogDedup> = std::sync::Mutex::new(LogDedup::new());
static LOG_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn log_now_ms() -> i64 {
    LOG_START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as i64
}

/// Línea de `Program.Log`/`WriteLog`: marca, dos espacios, texto y
/// doble CRLF (Dock.cs:113).
fn format_log_line(timestamp: &str, text: &str) -> String {
    format!("{timestamp}  {text}\r\n\r\n")
}

/// Escribe `raw` en un registro de la carpeta de datos; rota error.log a
/// error.log.old al pasar de 256 KiB (Dock.cs:117-136).
fn isolated_diagnostic_dir(data_dir: &str) -> Option<std::path::PathBuf> {
    let root = std::env::temp_dir().join("opencode").canonicalize().ok()?;
    let dir = std::path::Path::new(data_dir).canonicalize().ok()?;
    (dir != root && dir.starts_with(root)).then_some(dir)
}

fn write_log_file(data_dir: &str, file: &str, raw: &str) {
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
        let _ = f.write_all(raw.as_bytes());
        if file == "error.log" {
            let _ = f.sync_data();
        }
    }
}

/// Append con marca a un registro (arranque.log; sin dedup, como
/// `LogTrayAppearance` del juez).
fn append_log(data_dir: &str, file: &str, text: &str) {
    write_log_file(
        data_dir,
        file,
        &format!("{}  {}\r\n", log_timestamp(), text),
    );
}

/// `Program.Log`: aplica el dedup antes de escribir en error.log.
fn log_error(data_dir: &str, text: &str) {
    let accepted = {
        let mut guard = match LOG_DEDUP.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.offer(text, log_now_ms())
    };
    if !accepted {
        return;
    }
    write_log_file(
        data_dir,
        "error.log",
        &format_log_line(&log_timestamp(), text),
    );
}

/// Pánicos de cualquier hilo, incluso cuando el perfil termina por abort.
fn install_crash_log(data_dir: &str) {
    let dir = data_dir.to_string();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("sin nombre");
        let trace = std::backtrace::Backtrace::force_capture();
        log_error(&dir, &format!("panic: {info}\r\nHilo: {name}\r\n{trace}"));
        // Como el `UnhandledException` del juez: devolver la gamma.
        macdock_native::sys::restore_gamma();
    }));
}

fn load_or_create_config(data_dir: &str) -> Config {
    let path = PathBuf::from(data_dir).join("config.ini");
    let error = match std::fs::read_to_string(&path) {
        Ok(text) => return Config::parse(&text),
        Err(error) => error,
    };
    let cfg = Config {
        lanzador_anclados_iniciales: true,
        ..Default::default()
    };
    if error.kind() != std::io::ErrorKind::NotFound {
        log_error(data_dir, &format!("No se pudo leer config.ini: {error}"));
        return cfg;
    }
    let created = std::fs::create_dir_all(data_dir).and_then(|()| {
        use std::io::Write;

        std::fs::File::create_new(&path)?.write_all(cfg.to_ini_text().as_bytes())
    });
    if let Err(error) = created {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            if let Ok(text) = std::fs::read_to_string(&path) {
                return Config::parse(&text);
            }
        }
        log_error(data_dir, &format!("No se pudo crear config.ini: {error}"));
    }
    cfg
}

/// Carpetas Windows/System para el respaldo de iconos.
#[cfg(feature = "herramientas-elevadas")]
pub(crate) fn shell_windows_dirs() -> (String, String) {
    let win = std::env::var("SystemRoot")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("windir").ok())
        .unwrap_or_default();
    let sys = format!("{}\\System32", win.trim_end_matches('\\'));
    (win, sys)
}

/// Valor actual de un icono del shell en HKLM (sin expandir).
#[cfg(feature = "herramientas-elevadas")]
pub(crate) fn read_shell_icon(name: &str) -> Option<macdock_installer::Original> {
    let (kind, bytes) = macdock_native::registry::read_hklm_value_raw(
        macdock_installer::shell_icon_recovery::SHELL_ICONS_KEY,
        name,
    )?;
    Some(macdock_installer::shell_icon_recovery::original_from_raw(
        kind, &bytes,
    ))
}

/// Icono instalado por MacDock (carpeta-azul.ico en la pública).
#[cfg(feature = "herramientas-elevadas")]
pub(crate) fn installed_shell_icon() -> Result<macdock_installer::Original, String> {
    use macdock_installer::shell_icon_recovery as sir;
    let public =
        macdock_native::public_folder().ok_or_else(|| sir::ERR_PUBLIC_FOLDER.to_string())?;
    Ok(macdock_installer::Original {
        kind: "String",
        value: macdock_installer::RegValue::Text(sir::macdock_icon_value(
            &public.to_string_lossy(),
        )),
    })
}

/// `LegacySettings.WriteValue` sobre HKLM: mismo-si-igual, borrar si
/// None, crear si falta, y verificar releyendo.
#[cfg(feature = "herramientas-elevadas")]
fn write_shell_icon(name: &str, value: Option<&macdock_installer::Original>) -> bool {
    use macdock_installer::shell_icon_recovery as sir;
    if sir::same_original(read_shell_icon(name).as_ref(), value) {
        return true;
    }
    let ok = match value {
        None => macdock_native::registry::delete_hklm_value(sir::SHELL_ICONS_KEY, name),
        Some(o) => match &o.value {
            macdock_installer::RegValue::Text(t) => macdock_native::registry::write_hklm_text(
                sir::SHELL_ICONS_KEY,
                name,
                t,
                o.kind == "ExpandString",
            ),
            _ => false,
        },
    };
    ok && sir::same_original(read_shell_icon(name).as_ref(), value)
}

/// Solicitud elevada válida: tamaño, edad (≤3 min), pid+digest y
/// solicitante vivo con el mismo exe (del juez).
#[cfg(feature = "herramientas-elevadas")]
fn valid_shell_request(data_dir: &str, digest: &str) -> bool {
    use macdock_installer::shell_icon_recovery as sir;
    let path = PathBuf::from(data_dir).join(sir::REQUEST_NAME);
    let Ok(meta) = std::fs::symlink_metadata(&path) else {
        return false;
    };
    if meta.len() > 128 {
        return false;
    }
    let Ok(modified) = meta.modified() else {
        return false;
    };
    if !sir::request_age_ok(modified, std::time::SystemTime::now()) {
        return false;
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return false;
    };
    let Some(pid) = sir::parse_request(&text, digest) else {
        return false;
    };
    if pid == std::process::id() {
        return false;
    }
    let Some(caller) = macdock_native::win32::process_path(pid) else {
        return false;
    };
    let Ok(mine) = std::env::current_exe() else {
        return false;
    };
    caller.eq_ignore_ascii_case(&mine.to_string_lossy())
}

/// `ShellIconRecovery.RunElevated`: proceso elevado con
/// `--restore-shell-icons`; devuelve el código de salida del juez.
#[cfg(feature = "herramientas-elevadas")]
fn run_shell_icon_recovery(data_dir: &str) -> i32 {
    use macdock_installer::shell_icon_recovery as sir;
    if !macdock_native::sys::is_elevated() {
        return 1;
    }
    let show = |e: &str| macdock_native::win32::message_box_error(e, "Restaurar Carpetas azules");
    let (win, sysd) = shell_windows_dirs();
    let backup = match sir::read_backup(data_dir, &win, &sysd) {
        Ok(Some(b)) => b,
        Ok(None) => return 1,
        Err(e) => {
            show(&e);
            return 1;
        }
    };
    let installed = match installed_shell_icon() {
        Ok(v) => v,
        Err(e) => {
            show(&e);
            return 1;
        }
    };
    if !valid_shell_request(data_dir, &backup.digest) {
        return 1;
    }
    match sir::needs_recovery(&backup, &read_shell_icon, &installed) {
        Ok(false) => 0,
        Ok(true) => {
            for (i, name) in sir::NAMES.iter().enumerate() {
                if !valid_shell_request(data_dir, &backup.digest) {
                    return 1;
                }
                if let Err(e) = sir::needs_recovery(&backup, &read_shell_icon, &installed) {
                    show(&e);
                    return 1;
                }
                if !write_shell_icon(name, backup.values[i].as_ref()) {
                    show("Windows no confirmó el valor de registro.");
                    return 1;
                }
            }
            match sir::needs_recovery(&backup, &read_shell_icon, &installed) {
                Ok(false) => {
                    macdock_native::sys::sh_change_notify_associations();
                    0
                }
                Ok(true) => 1,
                Err(e) => {
                    show(&e);
                    1
                }
            }
        }
        Err(e) => {
            show(&e);
            1
        }
    }
}

fn main() {
    #[cfg(feature = "test-harness")]
    if std::env::var_os("MACDOCK_TEST_CRASH_STACK").is_some() {
        crash_stack::install();
    }
    let raw_args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let real = real_data_dir();
    let (args, data_dir) = match use_data_dir(&raw_args, &real) {
        Ok(v) => v,
        Err(_) => exit(2),
    };

    // La instancia nueva espera a que la actual cierre antes de tomar
    // el único puesto (AdminRestart.WaitForParent del juez).
    #[cfg(feature = "herramientas-elevadas")]
    let args: Vec<String> =
        if args.len() >= 2 && args[0] == macdock_installer::admin_restart::ARGUMENT {
            if let Some(pid) =
                macdock_installer::admin_restart::parse_wait_parent(args.get(1).map(|s| s.as_str()))
            {
                macdock_native::sys::wait_for_parent(pid, 15_000);
            }
            Vec::new()
        } else {
            args
        };

    #[cfg(feature = "herramientas-elevadas")]
    if args.len() == 1 && args[0] == macdock_installer::shell_icon_recovery::ARGUMENT {
        exit(run_shell_icon_recovery(&data_dir));
    }
    #[cfg(not(feature = "herramientas-elevadas"))]
    if matches!(
        args.first().map(String::as_str),
        Some("--admin" | "--restore-shell-icons")
    ) {
        exit(2);
    }

    // Las variables del arnés (MACDOCK_TEST_*) se conservan: están
    // aceptadas y no cambian el comportamiento sin la GUI instrumentada.
    let _test_arnes = std::env::vars().any(|(k, _)| k.starts_with(TEST_PREFIX));

    macdock_native::win32::attach_parent_console();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        out(USAGE.trim_end());
        return;
    }
    if args.iter().any(|a| a == "--version") {
        out("EDRIONYX 3.7.0 (Rust)");
        return;
    }
    #[cfg(feature = "test-harness")]
    if std::env::var("MACDOCK_TEST_DOCK_UTILS").as_deref() == Ok("probe") {
        exit(dock_utilities::run_harness_probe(&data_dir));
    }
    if !args.is_empty() && args[0] == "--battery-probe" {
        exit(battery_probe());
    }
    if !args.is_empty()
        && (args[0] == "--finder"
            || args[0] == "--spotlight"
            || args[0] == "--launcher"
            || args[0] == "--settings")
    {
        let name = if args[0] == "--finder" {
            "MacDockOpenFinder"
        } else if args[0] == "--launcher" {
            "MacDockOpenLauncher"
        } else if args[0] == "--settings" {
            "MacDockOpenSettings"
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

    #[cfg(feature = "test-harness")]
    {
        if std::env::var_os("MACDOCK_TEST_SETTINGS_ISLAND").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            macdock_native::set_process_dpi_awareness_per_monitor_v2();
            install_crash_log(&data_dir);
            exit(dock_window::run_dock_window(&data_dir, false, false));
        }
        if std::env::var("MACDOCK_TEST_MODULE_TRACE").as_deref() == Ok("sonda") {
            if raw_args.first().map(String::as_str) != Some("--datos") {
                exit(2);
            }
            let Some(isolated) = isolated_diagnostic_dir(&data_dir) else {
                exit(2);
            };
            exit(crash_stack::trace_graphics_loads(
                || i32::from(macdock_native::deskdup::DeskDup::create().is_none()),
                &isolated.join("carga-dll.txt"),
            ));
        }
        if let Ok(surface) = std::env::var("MACDOCK_TEST_REPOSO") {
            let Some(isolated) = isolated_diagnostic_dir(&data_dir) else {
                exit(2);
            };
            if raw_args.first().map(String::as_str) != Some("--datos")
                || !matches!(
                    surface.as_str(),
                    "dock" | "centro" | "lanzador" | "memoria" | "medicion" | "medicion-selector"
                )
            {
                exit(2);
            }
            let run = || {
                macdock_native::set_process_dpi_awareness_per_monitor_v2();
                dock_window::run_dock_window(
                    &data_dir,
                    false,
                    matches!(surface.as_str(), "medicion" | "medicion-selector"),
                )
            };
            if std::env::var_os("MACDOCK_TEST_MODULE_TRACE").is_some() {
                exit(crash_stack::trace_graphics_loads(
                    run,
                    &isolated.join("carga-dll.txt"),
                ));
            }
            exit(run());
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
            let reorder = std::env::var_os("MACDOCK_TEST_DOCK_REORDER").is_some();
            let taskbar = std::env::var_os("MACDOCK_TEST_DOCK_TASKBAR").is_some();
            let game = std::env::var_os("MACDOCK_TEST_GAME_MODE").is_some();
            let overflow = std::env::var_os("MACDOCK_TEST_TRAY_DESKTOP").is_some();
            if (reorder
                || taskbar
                || game
                || overflow
                || std::env::var_os("MACDOCK_TEST_DOCK_REAL_INPUTS").is_some()
                || std::env::var_os("MACDOCK_TEST_DOCK_GLASS_BENCH").is_some())
                && raw_args.first().map(String::as_str) != Some("--datos")
            {
                exit(2);
            }
            if (reorder
                || taskbar
                || game
                || overflow
                || std::env::var_os("MACDOCK_TEST_DOCK_GLASS_BENCH").is_some()
                || std::env::var_os("MACDOCK_TEST_DOCK_PREVIEW_TARGET").is_some())
                && isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            exit(dock_window::run_dock_test(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_LAUNCHER_STEPS").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos") {
                exit(2);
            }
            exit(dock_window::run_dock_window(&data_dir, false, false));
        }
        if std::env::var_os("MACDOCK_TEST_BATTERY_POPUP_WINDOW").is_some() {
            exit(battery_popup::run_battery_popup_test(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_SETTINGS_TEXT").is_some() {
            exit(settings_window::run_settings_window(
                &data_dir,
                &|| false,
                &|_| {},
            ));
        }
        if std::env::var_os("MACDOCK_TEST_FINDER_WINDOW").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            if std::env::var_os("MACDOCK_TEST_FINDER_SCROLL").is_some() {
                let fixture = std::path::Path::new(&data_dir).join("finder-scroll");
                if std::fs::create_dir(&fixture).is_err()
                    || (0..2048)
                        .any(|i| std::fs::write(fixture.join(format!("{i:04}.txt")), b"").is_err())
                {
                    exit(1);
                }
                exit(finder_window::run_finder_window_at(
                    &data_dir,
                    &fixture.to_string_lossy(),
                ));
            }
            exit(finder_window::run_finder_test(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_FINDER_OPERATIONS").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            match finder_window::run_finder_operations_test(std::path::Path::new(&data_dir)) {
                Ok(()) => out("FINDER_OPERACIONES copia/movimiento/renombrado/borrado: OK"),
                Err(error) => {
                    out(&format!("FINDER_OPERACIONES fallo: {error}"));
                    exit(1);
                }
            }
            exit(0);
        }
        if std::env::var_os("MACDOCK_TEST_ISLA_WINDOW").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos") {
                exit(2);
            }
            let Some(isolated) = isolated_diagnostic_dir(&data_dir) else {
                exit(2);
            };
            let panic_path = isolated.join("isla-panic.txt");
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                let trace = std::backtrace::Backtrace::force_capture();
                let _ = std::fs::write(&panic_path, format!("{info}\n{trace}\n"));
                previous(info);
            }));
            let cycles = match std::env::var("MACDOCK_TEST_ISLA_WINDOW").as_deref() {
                Ok("ciclos") => 300,
                _ => 0,
            };
            exit(island_window::run_island_test(&data_dir, cycles));
        }
        if std::env::var_os("MACDOCK_TEST_GLASS_LIGHT").is_some() {
            exit(test_glass_light(&data_dir));
        }
        let center_corners = std::env::var_os("MACDOCK_TEST_CENTER_CORNERS").is_some();
        let capture_lab = std::env::var("MACDOCK_TEST_CAPTURE_LAB").ok();
        if center_corners
            || capture_lab.is_some()
            || std::env::var_os("MACDOCK_TEST_GLASS_PANELS").is_some()
        {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            exit(if center_corners {
                centro_window::run_corner_probe(std::path::Path::new(&data_dir))
            } else if let Some(fixture) = capture_lab {
                macdock_native::set_process_dpi_awareness_per_monitor_v2();
                i32::from(
                    fixture
                        .split_once(',')
                        .and_then(|(pid, hwnd)| {
                            glass_engine::capture_lab(
                                pid.parse().ok()?,
                                hwnd.parse().ok()?,
                                &data_dir,
                            )
                        })
                        .is_none(),
                )
            } else {
                glass_panel_probe::run(&data_dir)
            });
        }
        if std::env::var_os("MACDOCK_TEST_GLASS_GPU").is_some() {
            exit(test_glass_gpu(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_ANIM_WINDOW").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            if std::env::var("MACDOCK_TEST_ANIM_WINDOW").as_deref() == Ok("fuera") {
                exit(test_anim_offscreen(&data_dir));
            }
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
        if let Ok(n) = std::env::var("MACDOCK_TEST_STABILITY_CYCLES") {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            let cycles: usize = n.parse().unwrap_or(0);
            exit(test_stability_cycles(cycles, &data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_STABILITY_SWITCH").is_some() {
            exit(test_stability_switch(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_PANEL_REVERSALS").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            exit(panel_reversal_probe::run(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_READ_ONLY").is_some() {
            if raw_args.first().map(String::as_str) != Some("--datos")
                || isolated_diagnostic_dir(&data_dir).is_none()
            {
                exit(2);
            }
            exit(test_read_only_hardware(&data_dir));
        }
        if std::env::var_os("MACDOCK_TEST_Q2_TICKS").is_some() {
            exit(test_q2_modal_ticks(&data_dir));
        }
        if let Ok(stage) = std::env::var("MACDOCK_TEST_FLOOR") {
            exit(test_floor_stage(&stage));
        }
    }

    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let uninstall = (!args.is_empty() && args[0] == "--uninstall")
        || matches!(
            exe_name.as_str(),
            "desinstalar edrionyx" | "desinstalar macdock"
        );
    let install = !uninstall
        && ((!args.is_empty() && args[0] == "--install")
            || matches!(exe_name.as_str(), "instalar edrionyx" | "instalar macdock"));
    if uninstall || install {
        let dir = real_data_dir();
        if args.iter().any(|arg| arg == "--dry-run") {
            let exe = macdock_installer::setup_plan::exe_path(&dir);
            if uninstall {
                out(&format!("Desinstalar EDRIONYX (modo seco): retirar los accesos propios y el registro de desinstalación. Retirar {exe} solo si coincide con el SHA-256 registrado y no es el ejecutable en uso."));
            } else {
                out(&format!("Instalar EDRIONYX (modo seco): copiar a {exe} si el destino está libre o pertenece a EDRIONYX, registrar la aplicación y crear los accesos propios del menú Inicio. Inicio con Windows es opcional."));
            }
            out("Menú Inicio: EDRIONYX, Desinstalar EDRIONYX y Finder de EDRIONYX.");
            out("Se conservan la configuración y los respaldos.");
            exit(0);
        }
        let user_registration = data_dir.eq_ignore_ascii_case(&dir);
        let window_exists = macdock_native::find_window(None, Some("EDRIONYX")).is_some()
            || macdock_native::find_window(None, Some("MacDockWindow")).is_some();
        let dir_is_link = std::fs::symlink_metadata(&dir)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);
        if let Some(err) = macdock_installer::setup_plan::maintenance_error(
            user_registration,
            window_exists,
            dir_is_link,
        ) {
            out(&err);
            exit(1);
        }
        {
            let maintenance = (|| -> std::io::Result<()> {
                let _guard = macdock_native::Singleton::try_create("MacDock_Singleton_v1")
                    .ok_or_else(|| std::io::Error::other("Cierra EDRIONYX antes de continuar."))?;
                let executable = std::env::current_exe()?;
                let mut windows = macdock_installer::setup::Windows::for_user(PathBuf::from(&dir))?;
                let message = if uninstall {
                    "¿Quitar EDRIONYX para este usuario? Se conservarán la configuración y los respaldos."
                } else {
                    "¿Instalar EDRIONYX para este usuario? Se conservarán la configuración y los respaldos."
                };
                if !macdock_native::win32::message_box_yes_no(message, "EDRIONYX") {
                    return Ok(());
                }
                if uninstall {
                    let remaining = macdock_installer::setup::uninstall(&mut windows, &executable)?;
                    if remaining {
                        macdock_native::win32::message_box_warning(
                            "Se quitaron los accesos y el registro. Se conservó Edrionyx.exe.",
                            "EDRIONYX",
                        );
                    }
                } else {
                    let startup = macdock_native::win32::message_box_yes_no(
                        "¿Iniciar EDRIONYX al entrar en Windows?",
                        "EDRIONYX",
                    );
                    macdock_installer::setup::install(&mut windows, &executable, startup)?;
                }
                Ok(())
            })();
            if let Err(error) = maintenance {
                out(&error.to_string());
                macdock_native::win32::message_box_error(&error.to_string(), "EDRIONYX");
                exit(1);
            }
            exit(0);
        }
    }

    let foreground = args.as_slice() == ["--primer-plano"];
    if foreground
        && (raw_args.first().map(String::as_str) != Some("--datos")
            || isolated_diagnostic_dir(&data_dir).is_none())
    {
        exit(2);
    }
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _singleton = match macdock_native::Singleton::try_create("MacDock_Singleton_v1") {
        Some(s) => s,
        None => return, // ya hay una instancia, como el Mutex de Program.Main
    };
    install_crash_log(&data_dir);
    if !foreground {
        macdock_native::sys::gamma_init(&data_dir);
    }
    append_log(&data_dir, "arranque.log", "arranque");
    let code = dock_window::run_dock_window(&data_dir, !foreground, foreground);
    if !foreground {
        macdock_native::sys::restore_gamma();
    }
    exit(code);
}

fn stability_fixture() -> bool {
    #[cfg(feature = "test-harness")]
    return std::env::var_os("MACDOCK_TEST_STABILITY_CYCLES").is_some()
        || std::env::var_os("MACDOCK_TEST_GLASS_PANELS").is_some()
        || std::env::var_os("MACDOCK_TEST_PANEL_REVERSALS").is_some();
    #[cfg(not(feature = "test-harness"))]
    false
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

/// Resultado de Spotlight (Kind del juez: 0 app, 1 archivo,
/// 2 carpeta, 3 cálculo, 4 ajuste).
#[derive(Clone, Debug)]
pub struct SpotResult {
    pub title: String,
    pub sub: String,
    pub path: String,
    pub kind: i32,
}

const SPOT_SETTINGS: &[(&str, &str)] = &[
    ("Configuración", "ms-settings:"),
    ("Wi-Fi", "ms-settings:network-wifi"),
    ("Bluetooth", "ms-settings:bluetooth"),
    ("Pantalla y brillo", "ms-settings:display"),
    ("Sonido", "ms-settings:sound"),
    ("Batería y energía", "ms-settings:batterysaver"),
    ("Notificaciones", "ms-settings:notifications"),
    (
        "Fondo de pantalla",
        "ms-settings:personalization-background",
    ),
    ("Aplicaciones instaladas", "ms-settings:appsfeatures"),
    ("Actualizaciones de Windows", "ms-settings:windowsupdate"),
    ("Impresoras", "ms-settings:printers"),
    ("Almacenamiento", "ms-settings:storagesense"),
    ("Fecha y hora", "ms-settings:dateandtime"),
    ("Administrador de tareas", "taskmgr.exe"),
    ("Panel de control", "control.exe"),
    ("Papelera de reciclaje", "shell:RecycleBinFolder"),
];

/// Índices de accesos directos (menú Inicio recursivo, Escritorio
/// y `<datos>/Apps` superficiales): título, ruta y carpeta de
/// primer nivel bajo la raíz (categorías del Lanzador, como
/// `FirstFolder` del juez; "" si está en la raíz) de cada
/// .lnk/.url, sin desinstaladores ni ayudas, dedup por título.
pub fn collect_shortcuts(data_dir: &str) -> Vec<(String, String, String)> {
    if stability_fixture() {
        return Vec::new();
    }
    fn folder_of(root: &str, path: &str) -> String {
        let prefix = format!("{}\\", root.trim_end_matches('\\'));
        if path.len() > prefix.len() && path[..prefix.len()].eq_ignore_ascii_case(&prefix) {
            let rest = &path[prefix.len()..];
            match rest.find('\\') {
                Some(i) => rest[..i].to_string(),
                None => String::new(),
            }
        } else {
            String::new()
        }
    }
    fn safe_find(
        dir: &str,
        root: &str,
        deep: bool,
        depth_p: usize,
        out: &mut Vec<(String, String)>,
    ) {
        let rd = match std::fs::read_dir(dir) {
            Ok(r) => r,
            Err(_) => return,
        };
        let mut subdirs: Vec<String> = Vec::new();
        for e in rd.flatten() {
            let path = e.path().to_string_lossy().into_owned();
            let is_lnk =
                path.to_lowercase().ends_with(".lnk") || path.to_lowercase().ends_with(".url");
            if e.file_type().map(|f| f.is_dir()).unwrap_or(false) {
                subdirs.push(path);
            } else if is_lnk {
                let folder = folder_of(root, &path);
                out.push((path, folder));
            }
        }
        if !deep || depth_p > 6 {
            return;
        }
        for d in subdirs {
            // Saltar enlaces antiguos (reparse points) como el juez.
            let is_link = std::fs::symlink_metadata(&d)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false);
            if !is_link {
                safe_find(&d, root, deep, depth_p + 1, out);
            }
        }
    }
    let mut dirs: Vec<(String, bool)> = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        dirs.push((format!(r"{pd}\Microsoft\Windows\Start Menu\Programs"), true));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        dirs.push((format!(r"{ad}\Microsoft\Windows\Start Menu\Programs"), true));
    }
    if let Some(desktop) = macdock_native::desktop_folder() {
        dirs.push((desktop.to_string_lossy().into_owned(), false));
    }
    dirs.push((format!(r"{data_dir}\Apps"), false));
    let mut files: Vec<(String, String)> = Vec::new();
    for (d, deep) in &dirs {
        if std::path::Path::new(d).is_dir() {
            safe_find(d, d, *deep, 0, &mut files);
        }
    }
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for (f, folder) in files {
        let name = std::path::Path::new(&f)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let low = name.to_lowercase();
        if low.contains("uninstall")
            || low.contains("desinstal")
            || low.contains("readme")
            || low.contains("léame")
            || low.contains("help")
            || low.contains("ayuda")
        {
            continue;
        }
        if seen.iter().any(|x| x.eq_ignore_ascii_case(&name)) {
            continue;
        }
        seen.push(name.clone());
        out.push((name, f, folder));
    }
    out
}

/// Normalización del juez (`Norm`): sin acentos ni separadores,
/// minúsculas, espacios colapsados.
fn spot_norm(text: &str) -> String {
    let mut sb = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        let mapped: &str = match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => "a",
            'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => "a",
            'é' | 'è' | 'ë' | 'ê' => "e",
            'É' | 'È' | 'Ë' | 'Ê' => "e",
            'í' | 'ì' | 'ï' | 'î' => "i",
            'Í' | 'Ì' | 'Ï' | 'Î' => "i",
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => "o",
            'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => "o",
            'ú' | 'ù' | 'ü' | 'û' => "u",
            'Ú' | 'Ù' | 'Ü' | 'Û' => "u",
            'ñ' => "n",
            'Ñ' => "n",
            'ç' => "c",
            'Ç' => "c",
            'ß' => "ss",
            '_' | '-' | '.' | '·' | '/' | '\\' => " ",
            _ => "",
        };
        if mapped == " " {
            if !space && !sb.is_empty() {
                sb.push(' ');
            }
            space = true;
            continue;
        }
        if mapped.is_empty() {
            if c == ' ' {
                if !space && !sb.is_empty() {
                    sb.push(' ');
                }
                space = true;
            } else {
                for l in c.to_lowercase() {
                    sb.push(l);
                }
                space = false;
            }
        } else {
            sb.push_str(mapped);
            space = false;
        }
    }
    sb.trim_end().to_string()
}

fn spot_term_score(title: &str, term: &str) -> i32 {
    if title == term {
        return 100;
    }
    if title.starts_with(term) {
        return 85;
    }
    let words: Vec<&str> = title.split(' ').collect();
    for w in &words {
        if *w == term {
            return 75;
        }
    }
    for w in &words {
        if w.starts_with(term) {
            return 60;
        }
    }
    if title.contains(term) {
        return 45;
    }
    if term.chars().count() >= 2 {
        // Iniciales de palabras al principio / en orden (juez).
        let tchars: Vec<char> = term.chars().collect();
        let mut i = 0usize;
        let mut word_start = true;
        let mut all = true;
        for c in title.chars() {
            if c == ' ' {
                word_start = true;
                continue;
            }
            if !word_start {
                continue;
            }
            if i >= tchars.len() {
                break;
            }
            if c != tchars[i] {
                all = false;
                break;
            }
            i += 1;
        }
        if all && i == tchars.len() {
            return 40;
        }
        let mut j = 0usize;
        for c in title.chars() {
            if c == ' ' {
                continue;
            }
            if j < tchars.len() && c == tchars[j] {
                j += 1;
            }
        }
        if j == tchars.len() {
            return 25;
        }
    }
    0
}

fn spot_score(title: &str, q_norm: &str) -> i32 {
    if q_norm.is_empty() {
        return 0;
    }
    let t = spot_norm(title);
    if t.is_empty() {
        return 0;
    }
    let terms: Vec<&str> = q_norm.split(' ').filter(|s| !s.is_empty()).collect();
    if terms.is_empty() {
        return 0;
    }
    let mut total = 0;
    for term in &terms {
        let part = spot_term_score(&t, term);
        if part == 0 {
            return 0;
        }
        total += part;
    }
    let mut score = total / terms.len() as i32;
    if t == q_norm {
        score += 40;
    } else if t.starts_with(q_norm) {
        score += 15;
    }
    score
}

fn spot_rank(items: &[SpotResult], q: &str) -> Vec<SpotResult> {
    let k = spot_norm(q);
    let mut scored: Vec<(i32, usize, SpotResult)> = items
        .iter()
        .enumerate()
        .map(|(i, r)| (spot_score(&r.title, &k), i, r.clone()))
        .filter(|(s, _, _)| *s > 0)
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.2.title.len().cmp(&b.2.title.len()))
            .then_with(|| a.1.cmp(&b.1))
    });
    scored.into_iter().map(|(_, _, r)| r).collect()
}

fn spot_local_path(path: &str, kind: i32) -> bool {
    let b = path.as_bytes();
    if b.len() < 3 || b[1] != b':' || b[2] != b'\\' {
        return false;
    }
    let ty = macdock_native::win32::drive_type(&path[..3]);
    if !matches!(ty, 2..=5) {
        return false;
    }
    if kind == 2 {
        std::path::Path::new(path).is_dir()
    } else {
        std::path::Path::new(path).is_file()
    }
}

fn spot_read_history(data_dir: &str) -> Vec<SpotResult> {
    if !load_or_create_config(data_dir).spotlight_history {
        return Vec::new();
    }
    let file = PathBuf::from(data_dir).join("recientes.txt");
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(tab) = line.find('\t') else { continue };
        let Ok(kind) = line[..tab].parse::<i32>() else {
            continue;
        };
        if !(0..=2).contains(&kind) {
            continue;
        }
        let path = &line[tab + 1..];
        if path.is_empty() || seen.iter().any(|x| x.eq_ignore_ascii_case(path)) {
            continue;
        }
        seen.push(path.to_string());
        if !spot_local_path(path, kind) {
            continue;
        }
        let title = std::path::Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        out.push(SpotResult {
            title,
            sub: "Reciente".into(),
            path: path.to_string(),
            kind,
        });
        if out.len() >= 50 {
            break;
        }
    }
    out
}

fn spot_remember_history(data_dir: &str, kind: i32, path: &str) {
    if !load_or_create_config(data_dir).spotlight_history
        || !(0..=2).contains(&kind)
        || path.is_empty()
        || !spot_local_path(path, kind)
    {
        return;
    }
    let file = PathBuf::from(data_dir).join("recientes.txt");
    let mut lines: Vec<String> = vec![format!("{kind}\t{path}")];
    if let Ok(text) = std::fs::read_to_string(&file) {
        for line in text.lines() {
            let Some(tab) = line.find('\t') else { continue };
            let Ok(old) = line[..tab].parse::<i32>() else {
                continue;
            };
            if !(0..=2).contains(&old) {
                continue;
            }
            let p = &line[tab + 1..];
            if p.eq_ignore_ascii_case(path) || !spot_local_path(p, old) {
                continue;
            }
            lines.push(line.to_string());
            if lines.len() >= 50 {
                break;
            }
        }
    }
    let _ = std::fs::create_dir_all(data_dir);
    let tmp = file.with_extension("txt.tmp");
    if std::fs::write(&tmp, lines.join("\n")).is_ok() {
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::rename(&tmp, &file);
    }
}

/// Búsqueda de archivos en el HOME (sustituye al índice OLE DB del
/// juez: nombres que contienen la consulta, recientes primero,
/// sin AppData/node_modules/.git). Corre en un hilo corto.
fn spot_search_files(q: &str) -> Vec<SpotResult> {
    let Some(home) = macdock_native::KnownFolder::Profile.path() else {
        return Vec::new();
    };
    let home = home.to_string_lossy();
    let ql = q.to_lowercase();
    let mut hits: Vec<(i64, String, bool)> = Vec::new();
    let mut stack = vec![home.to_string()];
    let mut visited = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            visited += 1;
            if visited > 40_000 {
                break;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().map(|f| f.is_dir()).unwrap_or(false);
            let is_link = e.file_type().map(|f| f.is_symlink()).unwrap_or(false);
            if is_dir && !is_link {
                let low = name.to_lowercase();
                if low != "appdata" && low != "node_modules" && low != ".git" {
                    stack.push(e.path().to_string_lossy().into_owned());
                }
            }
            if name.to_lowercase().contains(&ql) {
                let modified = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_millis() as i64);
                hits.push((modified, e.path().to_string_lossy().into_owned(), is_dir));
            }
        }
        if visited > 40_000 {
            break;
        }
    }
    hits.sort_by_key(|a| std::cmp::Reverse(a.0));
    hits.truncate(12);
    hits.into_iter()
        .map(|(_, path, is_dir)| {
            let folder = std::path::Path::new(&path)
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let folder =
                if folder.len() >= home.len() && folder[..home.len()].eq_ignore_ascii_case(&home) {
                    format!("~{}", &folder[home.len()..])
                } else {
                    folder
                };
            SpotResult {
                title: std::path::Path::new(&path)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                sub: format!("{}{folder}", if is_dir { "Carpeta · " } else { "" }),
                path,
                kind: if is_dir { 2 } else { 1 },
            }
        })
        .collect()
}

struct SpotState {
    query: String,
    results: Vec<SpotResult>,
    quick: Vec<SpotResult>,
    sel: usize,
    top: usize,
    closed: bool,
    dirty: bool,
    light: bool,
    apps: Vec<SpotResult>,
    recent: Vec<SpotResult>,
    icons: std::collections::HashMap<String, macdock_native::gdiplus::BitmapImage>,
    file_rx: Option<std::sync::mpsc::Receiver<(u64, Vec<SpotResult>)>>,
    seq: u64,
    pending_run: Option<(SpotResult, bool)>,
    pending_quicklook: Option<String>,
}

impl SpotState {
    fn recompute(&mut self) {
        self.seq += 1;
        self.sel = 0;
        self.top = 0;
        let q = self.query.trim().to_string();
        if q.is_empty() {
            self.results = self.recent.clone();
            self.quick.clear();
            self.file_rx = None;
        } else {
            let mut quick: Vec<SpotResult> = Vec::new();
            if let Some(calc) = macdock_core::calc::try_eval(&q) {
                quick.push(SpotResult {
                    title: format!("= {calc}"),
                    sub: "Calculadora · Enter para copiar".into(),
                    path: calc,
                    kind: 3,
                });
            }
            quick.extend(spot_rank(&self.apps, &q).into_iter().take(5));
            let settings: Vec<SpotResult> = SPOT_SETTINGS
                .iter()
                .map(|(t, p)| SpotResult {
                    title: t.to_string(),
                    sub: "Ajuste de Windows".into(),
                    path: p.to_string(),
                    kind: 4,
                })
                .collect();
            quick.extend(spot_rank(&settings, &q));
            self.results = quick.clone();
            self.quick = quick;
            if q.chars().count() >= 2 {
                let (tx, rx) = std::sync::mpsc::channel();
                self.file_rx = Some(rx);
                let seq = self.seq;
                let qq = q.clone();
                std::thread::spawn(move || {
                    macdock_native::win32::describe_current_worker("macdock-spotlight-search");
                    let _ = tx.send((seq, spot_search_files(&qq)));
                });
            } else {
                self.file_rx = None;
            }
        }
        self.load_icons();
        self.dirty = true;
    }
    fn load_icons(&mut self) {
        let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        for r in self.results.iter().take(12).cloned().collect::<Vec<_>>() {
            if r.kind == 3 || self.icons.contains_key(&r.path) {
                continue;
            }
            let icon_path = if r.kind == 4 {
                if r.path.to_lowercase().starts_with("ms-settings") {
                    format!(r"{sysroot}\System32\control.exe")
                } else {
                    r.path.clone()
                }
            } else {
                r.path.clone()
            };
            let flags = if r.kind == 1 { 0 } else { 4 };
            if let Some((iw, ih, px)) = macdock_native::shell_com::shell_icon(&icon_path, 48, flags)
            {
                if let Some(img) =
                    macdock_native::gdiplus::BitmapImage::from_argb_pixels(iw, ih, &px)
                {
                    self.icons.insert(r.path.clone(), img);
                }
            }
        }
    }
    fn move_sel(&mut self, d: i32) {
        if self.results.is_empty() {
            return;
        }
        let cur = self.sel as i32;
        self.sel = (cur + d).clamp(0, self.results.len() as i32 - 1) as usize;
        if self.sel < self.top {
            self.top = self.sel;
        }
        if self.sel >= self.top + 8 {
            self.top = self.sel - 7;
        }
        self.dirty = true;
    }
}

fn draw_spotlight_full(
    canvas: &macdock_render::canvas::Canvas,
    st: &SpotState,
    width: i32,
    height: i32,
    s: f32,
) {
    use macdock_native::gdiplus::RectF;
    let (bg, fg, sub, border) = if st.light {
        (0xFFF6F6F8, 0xFF1C1C1E, 0xFF5D5D67, 0xFFD8D8DE)
    } else {
        (0xFF28282C, 0xFFECECF0, 0xFF9696A0, 0xFF3A3A40)
    };
    let accent = 0xFF0A84FF;
    let box_h = 58.0 * s;
    let row_h = 44.0 * s;
    let rows_y = box_h + 5.0 * s;
    let rows = 8.min(st.results.len());
    let total_h = if st.results.is_empty() {
        box_h
    } else {
        rows_y + rows as f32 * row_h + 5.0 * s
    };
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: total_h,
        },
        12.0 * s,
    );
    // Lupa.
    let cx = 26.0 * s;
    let cy = box_h / 2.0 - 2.0 * s;
    let r = 8.0 * s;
    canvas.stroke_ellipse(
        sub,
        2.2 * s,
        (cx - r) as i32,
        (cy - r) as i32,
        (r * 2.0) as i32,
        (r * 2.0) as i32,
    );
    canvas.draw_line(
        sub,
        2.2 * s,
        (cx + r * 0.7) as i32,
        (cy + r * 0.7) as i32,
        (cx + r * 1.6) as i32,
        (cy + r * 1.6) as i32,
    );
    if st.query.is_empty() {
        canvas.draw_text(
            "Búsqueda Spotlight",
            macdock_render::canvas::FontKind::Regular,
            19.0 * s,
            RectF {
                x: 52.0 * s - 2.0,
                y: (box_h - 28.0 * s) / 2.0,
                width: width as f32 - 70.0 * s,
                height: 28.0 * s,
            },
            sub,
            false,
        );
    } else {
        canvas.draw_text_named_styled(
            &st.query,
            "Inter",
            19.0 * s,
            0,
            RectF {
                x: 52.0 * s,
                y: (box_h - 28.0 * s) / 2.0,
                width: width as f32 - 70.0 * s,
                height: 28.0 * s,
            },
            fg,
            false,
            true,
        );
    }
    if st.results.is_empty() {
        return;
    }
    canvas.fill_rect(border, 0, (box_h - 1.0) as i32, width, 1);
    let end = (st.top + rows).min(st.results.len());
    for i in st.top..end {
        let r = &st.results[i];
        let y = rows_y + (i - st.top) as f32 * row_h;
        let on = i == st.sel;
        if on {
            canvas.fill_rounded_rect(
                accent,
                RectF {
                    x: 6.0 * s,
                    y: y + 2.0 * s,
                    width: width as f32 - 12.0 * s,
                    height: row_h - 4.0 * s,
                },
                8.0 * s,
            );
        }
        let ix = 16.0 * s;
        let isz = 28.0 * s;
        let tx = ix + isz + 12.0 * s;
        if r.kind == 3 {
            canvas.draw_text_named_styled(
                "=",
                "Inter SemiBold",
                18.0 * s,
                0,
                RectF {
                    x: ix + 6.0 * s,
                    y: y + 6.0 * s,
                    width: 20.0 * s,
                    height: 24.0 * s,
                },
                if on { 0xFF000000 } else { fg },
                false,
                false,
            );
        } else if let Some(img) = st.icons.get(&r.path) {
            canvas.graphics().draw_image_full(
                img,
                (
                    ix as i32,
                    (y + (row_h - isz) / 2.0 - s) as i32,
                    isz as i32,
                    isz as i32,
                ),
            );
        }
        let row_fg = if on { 0xFF000000 } else { fg };
        let row_sub = if on { 0xFF000000 } else { sub };
        canvas.draw_text_named_default(
            &r.title,
            "Inter",
            14.0 * s,
            RectF {
                x: tx,
                y: y + 4.0 * s,
                width: width as f32 - tx - 16.0 * s,
                height: 20.0 * s,
            },
            row_fg,
            false,
            false,
            true,
        );
        canvas.draw_text_named_default(
            &r.sub,
            "Inter",
            11.5 * s,
            RectF {
                x: tx,
                y: y + 22.0 * s,
                width: width as f32 - tx - 16.0 * s,
                height: 18.0 * s,
            },
            row_sub,
            false,
            false,
            true,
        );
    }
}

/// Spotlight del runtime (Ola F): calc + apps + ajustes al
/// instante, archivos en hilo corto (índice del HOME), recientes
/// persistidos. Esc limpia o cierra; perder el foco cierra (juez).
#[cfg(feature = "test-harness")]
pub fn run_spotlight_window(data_dir: &str) -> i32 {
    run_spotlight_window_with_reopen(data_dir, &|| false)
}

pub(crate) fn run_spotlight_window_with_reopen(
    data_dir: &str,
    take_reopen: &dyn Fn() -> bool,
) -> i32 {
    use macdock_native::window::{LayeredWindow, WM_CLOSE};
    use std::cell::RefCell;
    use std::rc::Rc;
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_CHAR: u32 = 0x0102;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_MOUSEWHEEL: u32 = 0x020A;
    const WM_KILLFOCUS: u32 = 0x0008;
    use macdock_native::window::message_key_down as key_down;
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let cfg = load_or_create_config(data_dir);
    let (wl, wt, ww, wh, scale) = primary_work();
    let width = (680.0 * scale).min(ww as f32) as i32;
    let height = (425.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh * 22) / 100;
    let apps: Vec<SpotResult> = collect_shortcuts(data_dir)
        .into_iter()
        .map(|(t, p, _folder)| SpotResult {
            title: t,
            sub: "Aplicación".into(),
            path: p,
            kind: 0,
        })
        .collect();
    let state = Rc::new(RefCell::new(SpotState {
        query: String::new(),
        results: Vec::new(),
        quick: Vec::new(),
        sel: 0,
        top: 0,
        closed: false,
        dirty: true,
        light: macdock_native::registry::system_uses_light_theme(),
        apps,
        recent: spot_read_history(data_dir),
        icons: std::collections::HashMap::new(),
        file_rx: None,
        seq: 0,
        pending_run: None,
        pending_quicklook: None,
    }));
    state.borrow_mut().recompute();
    let handler_state = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockSpotlight",
        "Spotlight de EDRIONYX",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut st = handler_state.try_borrow_mut().ok()?;
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_KILLFOCUS => {
                    st.closed = true;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    macdock_native::window::activate_window(hwnd);
                    let px = (l & 0xFFFF) as i16 as i32 as f32;
                    let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
                    let rows_y = 63.0 * scale;
                    if px >= 6.0 * scale && px < width as f32 - 6.0 * scale && py >= rows_y {
                        let slot = ((py - rows_y) / (44.0 * scale)) as usize;
                        let idx = st.top + slot;
                        if slot < 8 && idx < st.results.len() {
                            let r = st.results[idx].clone();
                            st.pending_run = Some((r, false));
                        }
                    }
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    let px = (l & 0xFFFF) as i16 as i32 as f32;
                    let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
                    let rows_y = 63.0 * scale;
                    if px >= 6.0 * scale && px < width as f32 - 6.0 * scale && py >= rows_y {
                        let slot = ((py - rows_y) / (44.0 * scale)) as usize;
                        let idx = st.top + slot;
                        if slot < 8 && idx < st.results.len() && idx != st.sel {
                            st.sel = idx;
                            st.dirty = true;
                        }
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                    st.move_sel(if d > 0 { -1 } else { 1 });
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    match w {
                        0x1B => {
                            if !st.query.is_empty() {
                                st.query.clear();
                                st.recompute();
                            } else {
                                st.closed = true;
                            }
                        }
                        0x08 => {
                            st.query.pop();
                            st.recompute();
                        }
                        0x26 => st.move_sel(-1), // VK_UP
                        0x28 => st.move_sel(1),  // VK_DOWN
                        0x20 if key_down(0x10) => {
                            // Shift+Espacio: Quick Look (Kind 1/2).
                            if let Some(r) = st.results.get(st.sel).cloned() {
                                if r.kind == 1 || r.kind == 2 {
                                    st.pending_quicklook = Some(r.path.clone());
                                    st.closed = true;
                                }
                            }
                        }
                        0x43 if key_down(0x11) => {
                            if let Some(r) = st.results.get(st.sel).cloned() {
                                macdock_native::ole::clipboard_set_text(&r.path);
                            }
                        }
                        0x0D => {
                            if let Some(r) = st.results.get(st.sel).cloned() {
                                let reveal = key_down(0x11);
                                st.pending_run = Some((r, reveal));
                            }
                        }
                        _ => {}
                    }
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                        st.recompute();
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
    draw_spotlight_full(&canvas, &state.borrow(), width, height, scale);
    state.borrow_mut().dirty = false;
    let animate = panel_motion::allowed(&cfg);
    let mut motion = panel_motion::PanelMotion::opening(animate, -8.0 * scale);
    let mut frame = motion.frame();
    let present = |frame: panel_motion::Frame| {
        window.present(x, y + frame.dy, frame.alpha);
    };
    present(frame);
    window.show_no_activate();
    window.activate();
    let mut quicklook_path: Option<String> = None;
    let mut faded = false;
    loop {
        motion.advance(&cfg, &mut frame, present);
        // Resultados de archivos del hilo corto (si siguen vigentes).
        let arrived = {
            let mut st = state.borrow_mut();
            match &st.file_rx {
                Some(rx) => match rx.try_recv() {
                    Ok((seq, files)) => {
                        st.file_rx = None;
                        if seq == st.seq {
                            let quick = st.quick.clone();
                            st.results = quick;
                            st.results.extend(files);
                            if st.sel >= st.results.len() {
                                st.sel = st.results.len().saturating_sub(1);
                            }
                            st.load_icons();
                            st.dirty = true;
                        }
                        true
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        st.file_rx = None;
                        true
                    }
                    Err(_) => false,
                },
                None => false,
            }
        };
        let _ = arrived;
        // Apertura pedida por teclado/ratón: fuera del handler.
        let run = state.borrow_mut().pending_run.take();
        if let Some((r, reveal)) = run {
            spot_remember_history(data_dir, r.kind, &r.path);
            match r.kind {
                3 => {
                    macdock_native::ole::clipboard_set_text(&r.path);
                }
                4 if r.path.to_lowercase().starts_with("shell:") => {
                    macdock_native::shell_execute_open_args(
                        std::path::Path::new("explorer.exe"),
                        &r.path,
                    );
                }
                4 => {
                    macdock_native::shell_execute_open(std::path::Path::new(&r.path));
                }
                0 => {
                    macdock_native::shell_execute_open(std::path::Path::new(&r.path));
                }
                _ => {
                    if reveal {
                        macdock_native::fileops::show_in_explorer(&r.path);
                    } else {
                        macdock_native::shell_execute_open(std::path::Path::new(&r.path));
                    }
                }
            }
            break;
        }
        if state.borrow().pending_quicklook.is_some() {
            quicklook_path = state.borrow_mut().pending_quicklook.take();
            break;
        }
        let closed = state.borrow().closed;
        if closed {
            if !animate
                || !motion.close_or_reopen(|| panel_motion::allowed(&cfg), take_reopen, present)
            {
                faded = true;
                break;
            }
            state.borrow_mut().closed = false;
            window.activate();
        } else if take_reopen() {
            window.activate();
        }
        {
            let st = state.borrow();
            if st.dirty {
                drop(st);
                draw_spotlight_full(&canvas, &state.borrow(), width, height, scale);
                present(frame);
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        if !crate::modal_loop::pump(motion.wake().unwrap_or(120)) {
            if take_reopen() {
                window.activate();
                continue;
            }
            break;
        }
    }
    if animate && !faded {
        motion.close(|| panel_motion::allowed(&cfg), present);
    }
    window.destroy();
    if let Some(p) = quicklook_path {
        let light = state.borrow().light;
        finder_window::run_quicklook(&p, light);
    }
    0
}

/// Ola S: ciclos de apertura/cierre del Lanzador y del Centro con
/// cierre automático (WM_CLOSE tras ver la ventana 200 ms). Imprime
/// el tiempo de cada ciclo; el máximo es el coste de apertura.
#[cfg(feature = "test-harness")]
fn verify_window_surface(hwnd: macdock_native::Hwnd) -> (bool, bool, bool) {
    let visible = macdock_native::win32::is_window_visible(hwnd);
    let nonzero = macdock_native::win32::get_window_rect(hwnd)
        .map(|r| r.right > r.left && r.bottom > r.top)
        .unwrap_or(false);
    let drawn = if visible && nonzero {
        let painted = |cap: Option<(i32, i32, Vec<u32>)>| {
            cap.is_some_and(|(w, h, pixels)| {
                if w <= 0 || h <= 0 || pixels.is_empty() {
                    return false;
                }
                let mut colors = std::collections::HashSet::new();
                for px in pixels.iter().step_by(7) {
                    colors.insert(*px);
                }
                colors.len() > 8
            })
        };
        // WDA_EXCLUDEFROMCAPTURE (Cápsulas con cristal vivo) oculta la
        // ventana a PrintWindow, pero su DC conserva lo pintado.
        painted(macdock_native::capture::capture_window(hwnd))
            || painted(macdock_native::capture::capture_window_dc(hwnd))
    } else {
        false
    };
    (visible, nonzero, drawn)
}

#[cfg(feature = "test-harness")]
mod glass_panel_probe;

#[cfg(feature = "test-harness")]
mod panel_reversal_probe;

#[cfg(feature = "test-harness")]
fn test_read_only_hardware(data_dir: &str) -> i32 {
    use macdock_native::sys;
    let brightness = sys::panel_brightness().map(|v| (v * 100.0).round() as u32);
    let battery = sys::system_battery().filter(|(_, _, present)| *present);
    let output_count = sys::audio_outputs().len();
    let power = sys::power_active_scheme();
    let report = format!(
        "brillo_panel={brightness:?}\nbateria={battery:?}\nvolumen_maestro={:?}\nsalidas_activas={output_count}\nradios={:?}\nenergia={}\n",
        sys::master_volume(), sys::radio_states(), power.as_deref().unwrap_or("sin lectura"),
    );
    i32::from(std::fs::write(std::path::Path::new(data_dir).join("lecturas.txt"), report).is_err())
}

#[cfg(feature = "test-harness")]
fn test_stability_cycles(cycles: usize, data_dir: &str) -> i32 {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    if cycles == 0 {
        return 2;
    }
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let reentry = std::env::var_os("MACDOCK_TEST_REENTRY_ALL").is_some();
    if reentry {
        macdock_native::window::begin_reentry_probe();
    }
    let log_path = std::path::Path::new(data_dir).join("stability.txt");
    let completed: std::collections::HashSet<String> = if cycles == 320 && !reentry {
        std::fs::read_to_string(&log_path)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.strip_prefix("FASE_COMPLETA,").map(str::to_owned))
            .collect()
    } else {
        Default::default()
    };
    let locked = std::cell::Cell::new(false);
    let phase = |label: &str| {
        let end = if completed.contains(label) { 0 } else { cycles };
        (0..end).take_while(|_| {
            locked.set(locked.get() || macdock_native::win32::session_locked());
            !locked.get()
        })
    };
    let emit = |line: &str| {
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
    let sample = |label: &str, cycle| {
        #[cfg(target_pointer_width = "64")]
        if [0, 9, 49, 199].contains(&cycle) {
            emit(&format!(
                "TIPOS,{label},{},{:?}",
                cycle + 1,
                macdock_native::win32::own_handle_types()
            ));
        }
        if (cycles >= 260 && cycle >= cycles - 60) || (cycles == 60 && label == "Lanzador") {
            use macdock_native::win32 as w;
            emit(&format!(
                "RECURSOS,{label},{},{},{},{},{}",
                cycle + 1,
                w::process_handle_count(),
                w::process_gdi_count(),
                w::process_user_count(),
                w::process_private_bytes()
            ));
        }
    };
    // Windows 11 CoreMessaging falla (0xE0464645) si el proceso se queda sin
    // ventanas entre ciclos; el producto conserva el Dock y el arnés no.
    let _anchor = macdock_native::window::LayeredWindow::create(
        "MacDockHarnessAnchor",
        "",
        -32000,
        -32000,
        1,
        1,
        Box::new(|_, _, _, _| None),
    );
    let done = Arc::new(AtomicBool::new(false));
    let (verify_tx, verify_rx) = std::sync::mpsc::channel::<(String, bool, bool, bool)>();
    let closer = {
        let done = done.clone();
        std::thread::spawn(move || {
            let mut seen: Option<(macdock_native::Hwnd, std::time::Instant, &'static str)> = None;
            while !done.load(Ordering::Relaxed) {
                if macdock_native::win32::session_locked() {
                    seen = None;
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    continue;
                }
                let panels = [
                    ("Lanzador", "MacDockLauncher"),
                    ("Centro de Control", "MacDockCentro"),
                    ("Finder", "MacDockFinder"),
                    ("Spotlight", "MacDockSpotlight"),
                    ("Ajustes", "MacDockSettings"),
                    ("Quick Look", "MacDockQuickLook"),
                    ("Periféricos", "MacDockBatteryPopupRt"),
                    ("Volumen por aplicación", "MacDockVolume"),
                ];
                let found = panels
                    .into_iter()
                    .find_map(|(title, class)| owned_test_window(class).map(|hwnd| (hwnd, title)));
                match found {
                    Some((h, title)) => match seen {
                        Some((hh, t, tt)) if hh == h && tt == title => {
                            if t.elapsed().as_millis() >= 200 {
                                let (visible, nonzero, drawn) = verify_window_surface(h);
                                let _ =
                                    verify_tx.send((title.to_string(), visible, nonzero, drawn));
                                if !macdock_native::win32::session_locked() {
                                    macdock_native::post_message(h, 0x0010, 0, 0);
                                }
                                seen = None;
                            }
                        }
                        _ => seen = Some((h, std::time::Instant::now(), title)),
                    },
                    None => seen = None,
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        })
    };
    let mut failures = 0usize;
    let mut verified = std::collections::HashMap::<&'static str, usize>::new();
    let mut successes = std::collections::HashMap::<&'static str, usize>::new();
    let mut collect = |label: &'static str, cycle: usize, profile: &'static str| {
        let profile = if profile.is_empty() { label } else { profile };
        sample(profile, cycle);
        let mut verified_now = 0usize;
        let mut clean = true;
        while let Ok((title, visible, nonzero, drawn)) = verify_rx.try_recv() {
            let ok = visible && nonzero && drawn;
            if title == label {
                verified_now += 1;
                *verified.entry(label).or_default() += 1;
                if !ok {
                    clean = false;
                    failures += 1;
                    emit(&format!(
                        "STABILITY FAIL {label} {cycle} visible={visible} nonzero={nonzero} drawn={drawn}"
                    ));
                } else {
                    emit(&format!(
                        "STABILITY VERIFY {label} {cycle} visible=1 nonzero=1 drawn=1"
                    ));
                }
            }
        }
        if verified_now == 0 {
            failures += 1;
            emit(&format!(
                "STABILITY FAIL {label} {cycle} sin-ventana-verificada"
            ));
        }
        if cycles == 320 && clean && verified_now == 1 {
            let count = successes.entry(profile).or_default();
            *count += 1;
            emit(&format!(
                "CICLO,{profile},{},{}",
                std::process::id(),
                cycle + 1
            ));
            if *count == cycles {
                emit(&format!("FASE_COMPLETA,{profile}"));
            }
        }
    };
    let mut worst_l = 0u128;
    if std::env::var_os("MACDOCK_TEST_ONLY_AJUSTES").is_some() {
        let mut worst = 0u128;
        for i in phase("Ajustes") {
            let t0 = std::time::Instant::now();
            let rc = settings_window::run_settings_window(data_dir, &|| false, &|_| {});
            collect("Ajustes", i, "");
            let ms = t0.elapsed().as_millis();
            worst = worst.max(ms);
            emit(&format!("STABILITY ajustes {i} {ms} ms rc={rc}"));
        }
        done.store(true, Ordering::Relaxed);
        let _ = closer.join();
        emit(&format!(
            "STABILITY only-ajustes ciclos={cycles} peor={worst} ms fallos={failures} verificadas={verified:?}"
        ));
        return i32::from(failures != 0);
    }
    let mut game_load = crate::game_mode::Runtime::default();
    let load_worker = if std::env::var_os("MACDOCK_TEST_GAME_LOAD").is_some() {
        game_load.update(
            &macdock_core::game_mode::Options {
                mode: macdock_core::game_mode::Mode::Always,
                ..Default::default()
            },
            false,
        );
        let done = done.clone();
        Some(std::thread::spawn(move || {
            let Some(dib) = macdock_native::LayeredSurface::create(0, 64, 64) else {
                return false;
            };
            let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(dib.dc()) else {
                return false;
            };
            while !done.load(Ordering::Relaxed) {
                let frame = std::time::Instant::now();
                while frame.elapsed().as_millis() < 2 {
                    canvas.clear(0xFF242424, 64, 64);
                    canvas.graphics().flush();
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            true
        }))
    } else {
        None
    };
    for i in phase("Lanzador") {
        let t0 = std::time::Instant::now();
        let rc =
            launcher_window::run_launcher_window(data_dir, &|| false, &|| {}, &|| false, &|| false);
        collect("Lanzador", i, "");
        let ms = t0.elapsed().as_millis();
        worst_l = worst_l.max(ms);
        emit(&format!("STABILITY lanzador {i} {ms} ms rc={rc}"));
    }
    let mut cfg = load_or_create_config(data_dir);
    let (_wl, _wt, _ww, _wh, scale) = primary_work();
    let light = macdock_native::registry::system_uses_light_theme();
    let screen = primary_bounds();
    let mut worst_c = 0u128;
    for i in phase("Centro clásico") {
        let t0 = std::time::Instant::now();
        let changed = crate::centro_window::run_centro_window(
            &mut cfg,
            scale,
            light,
            (screen.0 + screen.2 - 10, screen.1 + 40),
            true,
            screen,
            &[],
            &|| false,
            data_dir,
            &|| false,
            &|| {},
            &|| false,
        );
        collect("Centro de Control", i, "Centro clásico");
        let ms = t0.elapsed().as_millis();
        worst_c = worst_c.max(ms);
        emit(&format!("STABILITY centro {i} {ms} ms tema={changed}"));
    }
    let mut worst_settings = 0u128;
    for i in phase("Ajustes") {
        let t0 = std::time::Instant::now();
        let rc = settings_window::run_settings_window(data_dir, &|| false, &|_| {});
        collect("Ajustes", i, "");
        let ms = t0.elapsed().as_millis();
        worst_settings = worst_settings.max(ms);
        emit(&format!("STABILITY ajustes {i} {ms} ms rc={rc}"));
    }
    let finder_fixture =
        std::path::Path::new(data_dir).join(format!("finder-ciclos-{}", std::process::id()));
    if std::fs::create_dir(&finder_fixture).is_err() {
        return 1;
    }
    for i in 0..2048 {
        if std::fs::write(finder_fixture.join(format!("{i:04}.txt")), b"").is_err() {
            let _ = std::fs::remove_dir_all(&finder_fixture);
            return 1;
        }
    }
    let mut worst_finder = 0u128;
    for i in phase("Finder") {
        let t0 = std::time::Instant::now();
        let rc = finder_window::run_finder_window_at(data_dir, &finder_fixture.to_string_lossy());
        collect("Finder", i, "");
        let ms = t0.elapsed().as_millis();
        worst_finder = worst_finder.max(ms);
        emit(&format!("STABILITY finder {i} {ms} ms rc={rc}"));
    }
    let mut worst_spot = 0u128;
    for i in phase("Spotlight") {
        let t0 = std::time::Instant::now();
        let rc = run_spotlight_window(data_dir);
        collect("Spotlight", i, "");
        let ms = t0.elapsed().as_millis();
        worst_spot = worst_spot.max(ms);
        emit(&format!("STABILITY spotlight {i} {ms} ms rc={rc}"));
    }
    let quick_path = std::path::Path::new(data_dir).join("q2-quicklook.txt");
    let _ = std::fs::write(&quick_path, "MacDock Q2");
    let mut worst_quick = 0u128;
    for i in phase("Quick Look") {
        let t0 = std::time::Instant::now();
        let rc = finder_window::run_quicklook(&quick_path.to_string_lossy(), true);
        collect("Quick Look", i, "");
        let ms = t0.elapsed().as_millis();
        worst_quick = worst_quick.max(ms);
        emit(&format!("STABILITY quicklook {i} {ms} ms rc={rc}"));
    }
    let mut worst_battery = 0u128;
    for i in phase("Periféricos") {
        let t0 = std::time::Instant::now();
        let rc = battery_popup::run_battery_popup_window(&[], scale, true, (100, 100));
        collect("Periféricos", i, "");
        let ms = t0.elapsed().as_millis();
        worst_battery = worst_battery.max(ms);
        emit(&format!("STABILITY perifericos {i} {ms} ms rc={rc}"));
    }
    let _ = worst_settings;
    let _ = worst_finder;
    let _ = worst_spot;
    let _ = worst_quick;
    let _ = worst_battery;
    let mut worst_mixer = 0u128;
    let mut mixer_cfg = cfg.clone();
    mixer_cfg.centro_estilo = 1;
    std::env::set_var("MACDOCK_TEST_CENTRO_MIXER", "1");
    for i in phase("Cápsulas") {
        let t0 = std::time::Instant::now();
        let changed = crate::centro_window::run_centro_window(
            &mut mixer_cfg,
            scale,
            light,
            (screen.0 + screen.2 - 10, screen.1 + 40),
            true,
            screen,
            &[],
            &|| false,
            data_dir,
            &|| false,
            &|| {},
            &|| false,
        );
        collect("Centro de Control", i, "Cápsulas");
        let ms = t0.elapsed().as_millis();
        worst_mixer = worst_mixer.max(ms);
        emit(&format!(
            "STABILITY centro-mezclador {i} {ms} ms tema={changed}"
        ));
    }
    std::env::remove_var("MACDOCK_TEST_CENTRO_MIXER");
    let mut worst_volume = 0u128;
    for i in phase("Volumen por aplicación") {
        let t0 = std::time::Instant::now();
        let anchor = macdock_native::Rect {
            left: screen.0 + screen.2 / 2,
            top: screen.1 + screen.3 / 2,
            right: screen.0 + screen.2 / 2 + 10,
            bottom: screen.1 + screen.3 / 2 + 10,
        };
        let rc = crate::volume_popup::run_volume_window(anchor, light, &cfg, &|| false, &|| false);
        collect("Volumen por aplicación", i, "");
        let ms = t0.elapsed().as_millis();
        worst_volume = worst_volume.max(ms);
        emit(&format!(
            "STABILITY clasico-aplicaciones {i} {ms} ms rc={rc}"
        ));
    }
    if !locked.get() && !crate::volume_popup::stability_cycles(cycles, light, &emit) {
        failures += 1;
        emit("STABILITY FAIL selector");
    }
    let mut worst_widgets = 0u128;
    let mut widget_cfg = cfg.clone();
    widget_cfg.widgets_above = false;
    for widget in &mut widget_cfg.widgets {
        widget.enabled = true;
    }
    for i in phase("Widgets") {
        let t0 = std::time::Instant::now();
        crate::widgets::apply(&widget_cfg, data_dir, &[]);
        macdock_native::window::pump_for(120, &mut || {});
        let titles = ["Reloj", "Calendario", "Batería de periféricos"];
        let mut ok = true;
        for title in titles {
            let found = desktop_test_window(&format!("{title} de EDRIONYX"));
            let surface = found
                .map(verify_window_surface)
                .unwrap_or((false, false, false));
            ok &= surface.0 && surface.1 && surface.2;
        }
        crate::widgets::close();
        sample("Widgets", i);
        let ms = t0.elapsed().as_millis();
        worst_widgets = worst_widgets.max(ms);
        if !ok {
            failures += 1;
            emit(&format!("STABILITY FAIL widgets {i}"));
        } else {
            emit(&format!(
                "STABILITY VERIFY widgets {i} visible=1 nonzero=1 drawn=1"
            ));
        }
    }
    let mut worst_player = 0u128;
    let mut player_cfg = cfg.clone();
    player_cfg.widgets_above = false;
    player_cfg.musica_ventana = true;
    for i in phase("Reproductor") {
        let t0 = std::time::Instant::now();
        crate::player_window::apply((&player_cfg).into(), data_dir, false);
        for _ in 0..12 {
            let _ = crate::player_window::tick();
            macdock_native::window::pump_for(16, &mut || {});
        }
        let found = desktop_test_window("Reproductor de EDRIONYX");
        let (visible, nonzero, drawn) = found
            .map(verify_window_surface)
            .unwrap_or((false, false, false));
        crate::player_window::close();
        sample("Reproductor", i);
        let ok = visible && nonzero && drawn;
        let ms = t0.elapsed().as_millis();
        worst_player = worst_player.max(ms);
        if ok {
            emit(&format!(
                "STABILITY VERIFY reproductor {i} visible=1 nonzero=1 drawn=1"
            ));
        } else {
            failures += 1;
            emit(&format!(
                "STABILITY FAIL reproductor {i} found={} visible={visible} nonzero={nonzero} drawn={drawn}",
                found.is_some()
            ));
        }
    }
    let mut island_cfg = cfg.clone();
    island_cfg.isla_media = false;
    island_cfg.isla_clima = false;
    island_cfg.isla_expandir_hover = false;
    for i in phase("Isla") {
        let drawn = island_window::create_runtime(
            &island_cfg,
            scale,
            light,
            (screen.0, screen.1, screen.2, screen.3),
            Vec::new(),
            false,
            false,
            0,
            data_dir,
        )
        .is_some_and(|mut island| {
            macdock_native::window::pump_for(120, &mut || island.tick());
            let result = verify_window_surface(island.hwnd());
            island.destroy();
            result == (true, true, true)
        });
        sample("Isla", i);
        if drawn {
            emit(&format!(
                "STABILITY VERIFY Isla {i} visible=1 nonzero=1 drawn=1"
            ));
        } else {
            failures += 1;
            emit(&format!("STABILITY FAIL Isla {i}"));
        }
    }
    emit(&format!(
        "STABILITY extras peor-mezclador={worst_mixer} ms peor-clasico-aplicaciones={worst_volume} ms peor-widgets={worst_widgets} ms peor-reproductor={worst_player} ms"
    ));
    done.store(true, Ordering::Relaxed);
    let _ = closer.join();
    if locked.get() {
        emit("NO VERIFICADA (sesión bloqueada)");
        return 2;
    }
    if reentry {
        let bar = crate::menubar_window::MenuBarWin::create(
            &cfg,
            scale,
            light,
            (screen.0, screen.1, screen.2),
        );
        drop(bar);
        let _ = crate::context_menu::run_context_menu(
            screen.0 + 100,
            screen.1 + 100,
            &[crate::context_menu::CtxItem::new("Prueba")],
            light,
        );
        let classes = macdock_native::window::finish_reentry_probe();
        let expected_rounds = macdock_native::window::reentry_probe_rounds();
        for class in [
            "MacDockSettings",
            "MacDockLauncher",
            "MacDockCentro",
            "MacDockCentroCapsulas",
            "MacDockFinder",
            "MacDockSpotlight",
            "MacDockQuickLook",
            "MacDockIsland",
            "MacDockMenuBar",
            "MacDockVolume",
            "MacDockAppVolume",
            "MacDockBatteryPopupRt",
            "MacDockPlayer",
            "MacDockWidget",
            "MacDockContextMenu",
        ] {
            let count = classes.get(class).copied().unwrap_or_default();
            emit(&format!("REENTRADA,{class},{count}"));
            failures += usize::from(count != expected_rounds);
        }
    }
    if let Some(load) = load_worker {
        if !matches!(load.join(), Ok(true)) {
            failures += 1;
            emit("STABILITY FAIL carga sintética");
        }
    }
    if let Err(error) = std::fs::remove_dir_all(&finder_fixture) {
        failures += 1;
        emit(&format!(
            "STABILITY FAIL Finder no pudo retirar su carpeta de prueba: {error}"
        ));
    }
    emit(&format!(
        "STABILITY ciclos={cycles} peor-lanzador={worst_l} ms peor-centro={worst_c} ms peor-ajustes={worst_settings} ms peor-finder={worst_finder} ms peor-spotlight={worst_spot} ms peor-quicklook={worst_quick} ms peor-perifericos={worst_battery} ms fallos={failures} verificadas={:?}",
        verified
    ));
    i32::from(failures != 0)
}

#[cfg(feature = "test-harness")]
fn owned_test_window(class: &str) -> Option<macdock_native::Hwnd> {
    use macdock_native::win32;

    let mut found = None;
    win32::enum_windows(|hwnd| {
        if win32::window_process_id(hwnd) != std::process::id() || !win32::is_window_visible(hwnd) {
            return true;
        }
        let name = win32::class_name(hwnd);
        if name.rsplit_once('_').map(|(base, _)| base) != Some(class) {
            return true;
        }
        found = Some(hwnd);
        false
    });
    found
}

#[cfg(feature = "test-harness")]
fn desktop_test_window(title: &str) -> Option<macdock_native::Hwnd> {
    macdock_native::find_window(None, Some(title)).filter(|&hwnd| {
        let ex = macdock_native::win32::get_window_long_ptr(hwnd, -20);
        macdock_native::win32::window_process_id(hwnd) == std::process::id()
            && ex & 0x0800_0088 == 0x0800_0080
    })
}

#[cfg(feature = "test-harness")]
fn test_q2_modal_ticks(data_dir: &str) -> i32 {
    use std::ops::ControlFlow;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    let Some(window) = macdock_native::window::LayeredWindow::create(
        "MacDockModalFixture",
        "",
        -32000,
        -32000,
        16,
        16,
        Box::new(|_, _, _, _| None),
    ) else {
        return 1;
    };
    let hwnd = window.hwnd();
    let window = std::rc::Rc::new(window);
    let ticks = Arc::new(AtomicUsize::new(0));
    let clocks = Arc::new(AtomicUsize::new(0));
    let hovers = Arc::new(AtomicUsize::new(0));
    let paints = Arc::new(AtomicUsize::new(0));
    let (t, c, h) = (ticks.clone(), clocks.clone(), hovers.clone());
    let (paint, surface) = (paints.clone(), window.clone());
    let guard = crate::modal_loop::DockServiceGuard::install(Box::new(move || {
        let n = t.fetch_add(1, Ordering::Relaxed);
        if n % 2 == 0 {
            c.fetch_add(1, Ordering::Relaxed);
        } else {
            h.fetch_add(1, Ordering::Relaxed);
        }
        if surface.surface.as_ref().is_some_and(|surface| {
            let color = if n % 2 == 0 { 0xff12_3456 } else { 0xff65_4321 };
            surface.present_argb(&[color; 256], -32000, -32000, 255)
        }) {
            paint.fetch_add(1, Ordering::Relaxed);
        }
        ControlFlow::Continue(Some(1))
    }));
    for _ in 0..60 {
        if !crate::modal_loop::pump(16) {
            return 1;
        }
    }
    drop(guard);
    let painted = paints.load(Ordering::Relaxed);
    let tick_count = ticks.load(Ordering::Relaxed);
    let line = format!(
        "Q2_TICKS ciclos=60 ticks={tick_count} reloj={} hover={} repintados={painted}",
        clocks.load(Ordering::Relaxed),
        hovers.load(Ordering::Relaxed)
    );
    out(&line);
    let _ = std::fs::create_dir_all(data_dir);
    let saved = std::fs::write(std::path::Path::new(data_dir).join("q2-ticks.txt"), &line).is_ok();
    let owned = macdock_native::win32::window_process_id(hwnd) == std::process::id();
    i32::from(!(saved && owned && painted >= 60 && tick_count == painted))
}

/// Ola S: conmutación entre modales. Cada ventana corre en su hilo
/// (como el bucle del Dock) con `other_open` vigilado por una marca;
/// al activarla, la ventana debe salir sola en su siguiente vuelta.
#[cfg(feature = "test-harness")]
fn test_stability_switch(data_dir: &str) -> i32 {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let mut ok = true;
    // Lanzador cede al Centro.
    let flag = Arc::new(AtomicBool::new(false));
    let f2 = flag.clone();
    let dd = data_dir.to_string();
    let t0 = std::time::Instant::now();
    let h = std::thread::spawn(move || {
        launcher_window::run_launcher_window(
            &dd,
            &move || f2.load(Ordering::Relaxed),
            &|| {},
            &|| false,
            &|| false,
        )
    });
    std::thread::sleep(std::time::Duration::from_millis(600));
    flag.store(true, Ordering::Relaxed);
    let rc = h.join().unwrap_or(-1);
    let ms = t0.elapsed().as_millis();
    out(&format!("SWITCH lanzador salio en {ms} ms rc={rc}"));
    ok &= rc == 0 && ms < 2500;
    // Centro cede al Lanzador.
    let flag = Arc::new(AtomicBool::new(false));
    let f2 = flag.clone();
    let dd = data_dir.to_string();
    let t0 = std::time::Instant::now();
    let h = std::thread::spawn(move || {
        let mut cfg = load_or_create_config(&dd);
        let (_wl, _wt, _ww, _wh, scale) = primary_work();
        let light = macdock_native::registry::system_uses_light_theme();
        let screen = primary_bounds();
        crate::centro_window::run_centro_window(
            &mut cfg,
            scale,
            light,
            (screen.0 + screen.2 - 10, screen.1 + 40),
            true,
            screen,
            &[],
            &|| false,
            &dd,
            &move || f2.load(Ordering::Relaxed),
            &|| {},
            &|| false,
        )
    });
    std::thread::sleep(std::time::Duration::from_millis(600));
    flag.store(true, Ordering::Relaxed);
    let changed = h.join().unwrap_or(true);
    let ms = t0.elapsed().as_millis();
    out(&format!("SWITCH centro salio en {ms} ms tema={changed}"));
    ok &= !changed && ms < 2500;
    // P4: Ajustes cede a otra ventana; Finder/Spotlight/Periféricos
    // responden a WM_CLOSE mientras el bucle del Dock está bloqueado
    // en su llamada modal (el Dock no dibuja ni anima hasta cerrar).
    let mut lines: Vec<String> = Vec::new();
    let flag = Arc::new(AtomicBool::new(false));
    let f2 = flag.clone();
    let dd = data_dir.to_string();
    let h = std::thread::spawn(move || {
        settings_window::run_settings_window(&dd, &move || f2.load(Ordering::Relaxed), &|_| {})
    });
    std::thread::sleep(std::time::Duration::from_millis(600));
    let tpost = std::time::Instant::now();
    flag.store(true, Ordering::Relaxed);
    let rc = h.join().unwrap_or(-1);
    let ms = tpost.elapsed().as_millis();
    lines.push(format!("MODAL ajustes salio en {ms} ms rc={rc}"));
    ok &= rc == 0 && ms < 2500;
    fn close_by_class(class: &str, timeout: std::time::Duration) -> bool {
        let t0 = std::time::Instant::now();
        while t0.elapsed() < timeout {
            if let Some(hwnd) = owned_test_window(class) {
                return macdock_native::post_message(hwnd, 0x0010, 0, 0);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        false
    }
    let mut modal_leg = |name: &str, class: &str, h: std::thread::JoinHandle<i32>| {
        let t0 = std::time::Instant::now();
        let found = close_by_class(class, std::time::Duration::from_secs(8));
        let rc = h.join().unwrap_or(-1);
        let ms = t0.elapsed().as_millis();
        lines.push(format!(
            "MODAL {name} ventana={found} salio en {ms} ms rc={rc}"
        ));
        found && rc == 0 && ms < 10000
    };
    let dd = data_dir.to_string();
    ok &= modal_leg(
        "finder",
        "MacDockFinder",
        std::thread::spawn(move || finder_window::run_finder_window(&dd)),
    );
    let dd = data_dir.to_string();
    ok &= modal_leg(
        "spotlight",
        "MacDockSpotlight",
        std::thread::spawn(move || run_spotlight_window(&dd)),
    );
    let quick_path = std::path::Path::new(data_dir).join("modal-quicklook.txt");
    let _ = std::fs::write(&quick_path, "MacDock");
    let quick_path = quick_path.to_string_lossy().into_owned();
    ok &= modal_leg(
        "quicklook",
        "MacDockQuickLook",
        std::thread::spawn(move || finder_window::run_quicklook(&quick_path, true)),
    );
    ok &= modal_leg(
        "perifericos",
        "MacDockBatteryPopupRt",
        std::thread::spawn(move || {
            let (_wl, _wt, _ww, _wh, scale) = primary_work();
            battery_popup::run_battery_popup_window(&[], scale, true, (100, 100))
        }),
    );
    let _ = std::fs::write(
        std::path::Path::new(data_dir).join("modal-switch.txt"),
        lines.join("\n"),
    );
    if ok {
        0
    } else {
        1
    }
}

/// Ola 2: ventana Spotlight en capa con GDI+, banco de 60 fotogramas y
/// captura BMP en la carpeta de datos aislada para el diff visual.
#[cfg(feature = "test-harness")]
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
#[cfg(feature = "test-harness")]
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
#[cfg(feature = "test-harness")]
fn test_anim_offscreen(data_dir: &str) -> i32 {
    use macdock_dock::animations::{
        alpha_at, ease_in_out, genie_segment, launcher_offset, scale_at, scale_rect,
        timed_progress, AlphaMotion, CAPSULE_FADE_MS, LAUNCHER_FADE_MS, LAUNCHER_SETTLE_MS,
    };
    use macdock_native::gdiplus::BitmapImage;
    let Some(surface) = macdock_native::LayeredSurface::create(0, 160, 100) else {
        return 1;
    };
    let Some(canvas) = macdock_render::canvas::Canvas::from_hdc(surface.dc()) else {
        return 1;
    };
    let Some(image) = BitmapImage::from_argb_pixels(160, 100, &vec![0xff547088; 160 * 100]) else {
        return 1;
    };
    let mut report = String::new();
    for (effect, duration) in [
        ("apertura", 200u128),
        ("restauración", 200),
        ("genie", 290),
        ("cierre", 160),
        ("cápsulas", CAPSULE_FADE_MS),
        ("lanzador", LAUNCHER_SETTLE_MS),
    ] {
        let mut frames = Vec::new();
        for cycle in 0..60u128 {
            let start = cycle * 1_000;
            let motion = AlphaMotion::new(
                if effect == "cápsulas" { 97 } else { 190 },
                255,
                start,
                if effect == "cápsulas" {
                    CAPSULE_FADE_MS
                } else {
                    LAUNCHER_FADE_MS
                },
            );
            for elapsed in (0..duration).step_by(16).chain(std::iter::once(duration)) {
                let frame = std::time::Instant::now();
                let p = timed_progress(elapsed, duration);
                let alpha = if effect == "cápsulas" || effect == "lanzador" {
                    motion.value(start + elapsed)
                } else {
                    alpha_at(effect != "cierre", p)
                };
                canvas.clear(0, 160, 100);
                if effect == "genie" {
                    for strip in 0..30 {
                        let (x, y, w, h) =
                            genie_segment(160, 100, 80, 99, strip, 30, ease_in_out(p));
                        canvas.fill_rect_f(u32::from(alpha) << 24 | 0x547088, x, y, w, h);
                    }
                } else {
                    let rect = if effect == "lanzador" {
                        (0, (8.0 * launcher_offset(elapsed)).round() as i32, 160, 100)
                    } else if effect == "cápsulas" {
                        (0, 0, 160, 100)
                    } else {
                        scale_rect(160, 100, scale_at(effect != "cierre", p))
                    };
                    canvas.graphics().draw_image_full(&image, rect);
                }
                frames.push(frame.elapsed().as_secs_f64() * 1000.0);
            }
            assert_eq!(motion.wake_ms(start + duration), None);
        }
        frames.sort_unstable_by(f64::total_cmp);
        use std::fmt::Write;
        let n = frames.len();
        let _ = writeln!(
            report,
            "{effect}: ciclos=60 n={n} p50={:.3} p95={:.3} max={:.3} ms",
            frames[(n - 1) / 2],
            frames[(95 * n).div_ceil(100) - 1],
            frames[n - 1]
        );
    }
    if panel_motion::measure_presentation(&mut report).is_none() {
        return 1;
    }
    let path = std::path::Path::new(data_dir).join("anim-fuera-frames.txt");
    i32::from(std::fs::write(path, report).is_err())
}

#[cfg(feature = "test-harness")]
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
        anim_abrir_scale: true,
        anim_min_genie: true,
        anim_cerrar_scale: true,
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
    let open = std::mem::take(&mut engine.stats);
    let open_settled = engine.active_count() == 0;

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
    let genie = std::mem::take(&mut engine.stats);
    let genie_settled = engine.active_count() == 0;

    engine.test_start_close(hwnd);
    run_engine_until_done(&mut engine);

    let dpi = (scale * 96.0).round() as u32;
    let summary = [
        ("apertura", &open),
        ("genie", &genie),
        ("cierre", &engine.stats),
    ]
    .map(|(stage, stats)| format!("{stage}: {}", stats.summary_line(scale as f64, dpi)))
    .join("\n");
    let frames = open.len() + genie.len() + engine.stats.len();
    let settled = open_settled && genie_settled && engine.active_count() == 0;
    let measured = !open.is_empty() && !genie.is_empty() && !engine.stats.is_empty();
    out(&format!("Fotogramas (prueba): {summary}"));
    let report = std::path::Path::new(data_dir).join("anim-frames.txt");
    let _ = std::fs::write(
        &report,
        format!("{summary}\ncaptura_genie={captured}\nframes={frames}\nasentadas={settled}\n"),
    );
    engine.destroy_all();
    target.destroy();
    if captured && settled && measured {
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
#[cfg(feature = "test-harness")]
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
        let (visible, nonzero, drawn) = verify_window_surface(window.hwnd());
        if !(visible && nonzero && drawn) {
            log(&format!(
                "CICLOS_FAIL {} visible={visible} nonzero={nonzero} drawn={drawn}",
                i + 1
            ));
            window.destroy();
            return 1;
        }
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
#[cfg(feature = "test-harness")]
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
#[cfg(feature = "test-harness")]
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
#[cfg(feature = "test-harness")]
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

#[cfg(feature = "test-harness")]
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

#[cfg(test)]
mod tests {
    #[test]
    fn window_procedure_entries_do_not_borrow_unconditionally() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for (index, line) in source.lines().enumerate() {
                if !(line.trim_start().starts_with("Box::new(move |") && line.contains("msg,")) {
                    continue;
                }
                let entry = source.lines().skip(index + 1).take(6);
                for statement in entry {
                    assert!(
                        !statement.contains(".borrow_mut()"),
                        "{}:{}: préstamo mutable incondicional al entrar al manejador",
                        path.display(),
                        index + 1,
                    );
                }
            }
        }
    }

    use super::*;

    #[test]
    fn spotlight_disabled_history_is_not_read_or_changed() {
        let dir = std::env::temp_dir()
            .join("opencode")
            .join(format!("spotlight-history-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data = dir.to_str().unwrap();
        let item = dir.join("item.txt");
        std::fs::write(&item, "test").unwrap();
        let history = dir.join("recientes.txt");
        let original = format!("1\t{}", item.display());
        std::fs::write(&history, &original).unwrap();
        std::fs::write(dir.join("config.ini"), "SpotlightHistory=0\n").unwrap();

        assert!(spot_read_history(data).is_empty());
        spot_remember_history(data, 1, item.to_str().unwrap());
        assert_eq!(std::fs::read_to_string(&history).unwrap(), original);
        std::fs::write(dir.join("config.ini"), "SpotlightHistory=1\n").unwrap();
        assert_eq!(spot_read_history(data).len(), 1);
        let other = dir.join("other.txt");
        std::fs::write(&other, "test").unwrap();
        spot_remember_history(data, 1, other.to_str().unwrap());
        assert!(std::fs::read_to_string(history)
            .unwrap()
            .contains("other.txt"));
    }

    #[test]
    fn damaged_spotlight_history_keeps_valid_local_rows() {
        let dir = std::env::temp_dir().join(format!("macdock-history-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("config.ini"), "SpotlightHistory=1\n").unwrap();
        let item = dir.join("prueba á 雪.txt");
        std::fs::write(&item, "archivo propio").unwrap();
        let history = dir.join("recientes.txt");
        let mixed = format!(
            "sin separador\n3\t{}\n1\t{}\n1\t{}\n",
            item.display(),
            item.display(),
            item.display()
        );
        std::fs::write(&history, &mixed).unwrap();
        let rows = spot_read_history(dir.to_str().unwrap());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].path, item.to_str().unwrap());
        assert_eq!(std::fs::read_to_string(&history).unwrap(), mixed);
        std::fs::write(&history, b"1\t\xff").unwrap();
        assert!(spot_read_history(dir.to_str().unwrap()).is_empty());
        assert_eq!(std::fs::read(&history).unwrap(), b"1\t\xff");
    }

    #[test]
    fn log_dedup_queue_capacity_and_duplicate_window() {
        let mut d = LogDedup::new();
        assert!(d.offer("a", 0));
        assert!(!d.offer("a", 4_999));
        // A los 5 s exactos ya no es "dentro de 5 s" (juez: < 5 s descarta).
        assert!(d.offer("a", 5_000));
        assert!(!d.offer("a", 5_001));
        assert!(d.offer("b", 5_002));

        let mut d = LogDedup::new();
        for i in 0..30 {
            assert!(d.offer(&format!("t{i}"), i as i64));
        }
        assert!(!d.offer("extra", 30));
        // A los 60 s la entrada más antigua sale de la cola y hay hueco.
        assert!(d.offer("extra", 60_000));
        assert!(!d.offer("extra2", 60_000));
    }

    #[test]
    fn log_line_format_matches_program_log() {
        assert_eq!(
            format_log_line("01/01/2026 00:00:00", "hola"),
            "01/01/2026 00:00:00  hola\r\n\r\n"
        );
    }

    #[test]
    fn first_run_writes_window_animation_effects_off() -> std::io::Result<()> {
        let root = std::env::temp_dir().join("opencode").join("v36");
        std::fs::create_dir_all(&root)?;
        let dir = root.join(format!("config-nueva-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let cfg = load_or_create_config(&dir.to_string_lossy());
        let path = dir.join("config.ini");
        let ini = std::fs::read_to_string(&path);
        std::fs::remove_file(path)?;
        std::fs::remove_dir(dir)?;
        for config in [cfg, Config::parse(&ini?)] {
            assert!(!config.anim_apertura);
            assert!(!config.anim_ventanas);
            assert!(!config.anim_abrir_scale);
            assert!(!config.anim_min_genie);
            assert!(!config.anim_cerrar_scale);
            assert!(!config.anim_launch_bounce);
        }
        Ok(())
    }

    #[test]
    fn unreadable_config_is_preserved() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir =
            std::env::temp_dir().join(format!("macdock-config-ilegible-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("config.ini");
        let corrupt = b"IconSize=56\r\n\r\nmalformado=\xff\r\n";
        std::fs::write(&path, corrupt).unwrap();
        let _ = load_or_create_config(&dir.to_string_lossy());
        let corrupt_after = std::fs::read(&path).unwrap();
        let intact = b"IconSize=60\nMagnification=2.1\n";
        std::fs::write(&path, intact).unwrap();
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(2)
            .open(&path)
            .unwrap();
        let _ = load_or_create_config(&dir.to_string_lossy());
        drop(lock);
        let intact_after = std::fs::read(&path).unwrap();
        let log = std::fs::read_to_string(dir.join("error.log")).unwrap_or_default();
        std::fs::remove_dir_all(dir).unwrap();

        assert_eq!(corrupt_after, corrupt, "el INI corrupto se cambió al leer");
        assert_eq!(intact_after, intact, "el INI bloqueado se cambió al leer");
        assert!(log.contains("config.ini"));
    }

    #[test]
    fn log_error_dedups_and_rotates() {
        let dir = std::env::temp_dir().join(format!("macdock-logdedup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = dir.to_string_lossy().into_owned();
        let path = dir.join("error.log");
        std::fs::write(&path, vec![b'x'; 300_000]).unwrap();

        log_error(&data, "mensaje-rotacion-unico");
        assert_eq!(
            std::fs::metadata(dir.join("error.log.old")).unwrap().len(),
            300_000
        );
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.ends_with("  mensaje-rotacion-unico\r\n\r\n"));

        // La repetición inmediata se descarta sin tocar el fichero.
        log_error(&data, "mensaje-rotacion-unico");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
