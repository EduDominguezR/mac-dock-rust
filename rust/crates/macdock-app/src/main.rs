//! `Program.Main` (`Dock.cs`): mismo orden de banderas —
//! `--datos` primero (exit 2 si es inválido), sonda de batería,
//! `--finder/--spotlight/--exit/--trim` por mensaje a la ventana,
//! instalador/desinstalador por bandera o por nombre del .exe, y la
//! instancia única. La GUI (DockForm) está PENDIENTE: sin ella el
//! arranque normal avisa y sale con código 3 (ver docs/RUST-INVENTARIO.md).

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

Sin opción arranca el Dock (GUI todavía pendiente en el puerto Rust).
Se aceptan las variables MACDOCK_TEST_* conocidas (arnés de pruebas).
";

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
        eprintln!("{error}");
    }
    for d in &readings {
        let level = match d.porcentaje {
            Some(p) => format!("{p}%"),
            None => d
                .nivel
                .clone()
                .unwrap_or_else(|| "sin lectura actualizada".to_string()),
        };
        println!("{}: {} ({}), batería: {}", d.origen, d.nombre, d.id, level);
    }
    if readings.is_empty() {
        println!("BatteryHub: ningún periférico con lectura.");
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

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return;
    }
    if args.iter().any(|a| a == "--version") {
        println!("MacDock 3.7.0 (Rust)");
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

    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let uninstall =
        (!args.is_empty() && args[0] == "--uninstall") || exe_name == "desinstalar macdock";
    let install = !uninstall
        && ((!args.is_empty() && args[0] == "--install") || exe_name == "instalar macdock");
    if uninstall || install {
        eprintln!(
            "{}: implementación pendiente en el puerto Rust (Fase 4, solo en seco).",
            if uninstall { "Desinstalar" } else { "Instalar" }
        );
        exit(3);
    }

    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _singleton = match macdock_native::Singleton::try_create("MacDock_Singleton_v1") {
        Some(s) => s,
        None => return, // ya hay una instancia, como el Mutex de Program.Main
    };
    let cfg = load_or_create_config(&data_dir);
    let _ = cfg;
    let _ = macdock_render::Surface::new(1, 1);
    let _ = macdock_island::panel_from_index(0);
    let _ = macdock_control_center::glass_blur_factor(cfg.centro_vidrio_desenfoque);
    let _ = macdock_spotlight::try_eval("1+1");
    let _ = macdock_media::weather::now_ticks();
    eprintln!(
        "MacDock (Rust): la interfaz del Dock todavía no está portada; \
         config leída de {data_dir}\\config.ini. PENDIENTE (ver docs/RUST-INVENTARIO.md)."
    );
    exit(3);
}
