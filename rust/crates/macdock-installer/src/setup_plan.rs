//! `Setup.cs` en seco: constantes, guardas de mantenimiento, estado de
//! auto-inicio y los planes de instalación/desinstalación como datos.
//! Nada de esto escribe en el registro ni en el Inicio real.

pub const RELEASE_VERSION: &str = "3.7.0.0";
pub const LEGACY_RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MacDock";
pub const RUNTIME_CONFIG: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<configuration>\r\n  <startup><supportedRuntime version=\"v4.0\" sku=\".NETFramework,Version=v4.8\"/></startup>\r\n  <runtime><gcConcurrent enabled=\"false\"/><legacyUnhandledExceptionPolicy enabled=\"1\"/></runtime>\r\n</configuration>\r\n";

pub fn same_path(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

pub fn exe_path(dir: &str) -> String {
    format!("{dir}\\MacDock.exe")
}

pub fn uninstall_command(dir: &str) -> String {
    format!("\"{}\" --uninstall", exe_path(dir))
}

pub fn estimated_size_kb(file_len: u64) -> u32 {
    file_len.div_ceil(1024) as u32
}

/// `Setup.AutoStartStatus` como clasificador puro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoStartState {
    Disabled,
    Enabled,
    Stale,
}

pub fn auto_start_status(
    can_manage: bool,
    link_exists: bool,
    link_target: Option<&str>,
    link_args: &str,
    executable_path: &str,
    installed_exe: &str,
    legacy_run_matches: bool,
) -> AutoStartState {
    if !can_manage {
        return AutoStartState::Disabled;
    }
    if link_exists {
        let Some(target) = link_target else {
            return AutoStartState::Stale;
        };
        return if same_path(target, executable_path) && link_args.is_empty() {
            AutoStartState::Enabled
        } else {
            AutoStartState::Stale
        };
    }
    if !same_path(executable_path, installed_exe) {
        return AutoStartState::Disabled;
    }
    if legacy_run_matches {
        AutoStartState::Enabled
    } else {
        AutoStartState::Disabled
    }
}

/// Guardas de `RequireMaintenance` (mensajes exactos).
pub fn maintenance_error(
    user_registration: bool,
    window_exists: bool,
    dir_is_link: bool,
) -> Option<String> {
    if !user_registration {
        return Some("No se permite instalar o desinstalar con --datos.".to_string());
    }
    if window_exists {
        return Some("Cierra MacDock antes de continuar.".to_string());
    }
    if dir_is_link {
        return Some("La carpeta de MacDock no puede ser un vínculo de carpetas.".to_string());
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlanStep {
    CreateDirectory(String),
    CopySelfToExe {
        from: String,
        to: String,
    },
    WriteRuntimeConfig(String),
    RegistryUninstallValues(Vec<(String, RegKind, String)>),
    UpdateStartLink {
        path: String,
        target: String,
        args: String,
        enabled: bool,
        replace: bool,
    },
    RemoveLegacyRun,
    MenuLinks(Vec<(String, String, String, bool)>), // nombre, destino, args, enabled
    RestoreSettingsDryRun,
    DeleteLink(String),
    DeleteFileIfMatches(String),
    DeleteUninstallKeyTree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegKind {
    String,
    DWord,
}

/// Plan de `Setup.Install` (sin diálogos ni efectos).
pub fn install_plan(dir: &str, self_path: &str, exe_len: u64, auto_start: bool) -> Vec<PlanStep> {
    let exe = exe_path(dir);
    let mut steps = vec![PlanStep::CreateDirectory(dir.to_string())];
    if !same_path(self_path, &exe) {
        steps.push(PlanStep::CopySelfToExe {
            from: self_path.to_string(),
            to: exe.clone(),
        });
    }
    steps.push(PlanStep::WriteRuntimeConfig(format!("{exe}.config")));
    steps.push(PlanStep::RegistryUninstallValues(uninstall_values(
        dir, exe_len,
    )));
    steps.push(PlanStep::UpdateStartLink {
        path: "<Inicio>\\MacDock.lnk".into(),
        target: exe.clone(),
        args: String::new(),
        enabled: auto_start,
        replace: true,
    });
    steps.push(PlanStep::RemoveLegacyRun);
    steps.push(PlanStep::MenuLinks(vec![
        ("MacDock.lnk".into(), exe.clone(), String::new(), true),
        (
            "Desinstalar MacDock.lnk".into(),
            exe.clone(),
            "--uninstall".into(),
            true,
        ),
        (
            "Finder de MacDock.lnk".into(),
            exe.clone(),
            "--finder".into(),
            true,
        ),
        ("Finder.lnk".into(), exe, "--finder".into(), false),
    ]));
    steps
}

pub fn uninstall_values(dir: &str, exe_len: u64) -> Vec<(String, RegKind, String)> {
    let exe = exe_path(dir);
    vec![
        (
            "DisplayName".into(),
            RegKind::String,
            "MacDock (dock estilo Mac)".into(),
        ),
        (
            "DisplayVersion".into(),
            RegKind::String,
            RELEASE_VERSION.into(),
        ),
        ("Publisher".into(), RegKind::String, "MacDock".into()),
        ("DisplayIcon".into(), RegKind::String, exe.clone()),
        ("InstallLocation".into(), RegKind::String, dir.to_string()),
        (
            "UninstallString".into(),
            RegKind::String,
            uninstall_command(dir),
        ),
        (
            "MacDockSha256".into(),
            RegKind::String,
            "<sha256-del-binario>".into(),
        ),
        ("NoModify".into(), RegKind::DWord, "1".into()),
        ("NoRepair".into(), RegKind::DWord, "1".into()),
        (
            "EstimatedSize".into(),
            RegKind::DWord,
            estimated_size_kb(exe_len).to_string(),
        ),
    ]
}

/// Plan de `Setup.Uninstall` (sin diálogos ni efectos).
pub fn uninstall_plan(
    dir: &str,
    self_path: &str,
    config_matches: bool,
    is_installed_binary: bool,
) -> Vec<PlanStep> {
    let exe = exe_path(dir);
    let mut steps = vec![
        PlanStep::RestoreSettingsDryRun,
        PlanStep::DeleteLink("<Inicio>\\MacDock.lnk".into()),
        PlanStep::RemoveLegacyRun,
        PlanStep::MenuLinks(vec![
            ("MacDock.lnk".into(), exe.clone(), String::new(), false),
            (
                "Desinstalar MacDock.lnk".into(),
                exe.clone(),
                "--uninstall".into(),
                false,
            ),
            (
                "Finder de MacDock.lnk".into(),
                exe.clone(),
                "--finder".into(),
                false,
            ),
            ("Finder.lnk".into(), exe.clone(), "--finder".into(), false),
        ]),
    ];
    if config_matches {
        steps.push(PlanStep::DeleteFileIfMatches(format!("{exe}.config")));
    }
    if !same_path(self_path, &exe) && is_installed_binary {
        steps.push(PlanStep::DeleteFileIfMatches(exe));
    }
    steps.push(PlanStep::DeleteUninstallKeyTree);
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_sizes() {
        assert_eq!(RELEASE_VERSION, "3.7.0.0");
        assert!(RUNTIME_CONFIG.contains(".NETFramework,Version=v4.8"));
        assert_eq!(estimated_size_kb(1024), 1);
        assert_eq!(estimated_size_kb(1025), 2);
        assert_eq!(estimated_size_kb(0), 0);
        assert_eq!(
            uninstall_command(r"C:\Users\x\AppData\Local\MacDock"),
            r#""C:\Users\x\AppData\Local\MacDock\MacDock.exe" --uninstall"#
        );
    }

    #[test]
    fn autostart_classifier() {
        let exe = r"C:\App\MacDock.exe";
        assert_eq!(
            auto_start_status(false, true, Some(exe), "", exe, exe, true),
            AutoStartState::Disabled
        );
        assert_eq!(
            auto_start_status(true, true, Some(exe), "", exe, exe, false),
            AutoStartState::Enabled
        );
        assert_eq!(
            auto_start_status(true, true, Some(r"C:\otra.exe"), "", exe, exe, false),
            AutoStartState::Stale
        );
        assert_eq!(
            auto_start_status(true, true, None, "", exe, exe, false),
            AutoStartState::Stale
        );
        assert_eq!(
            auto_start_status(true, false, None, "", r"C:\tmp\MacDock.exe", exe, true),
            AutoStartState::Disabled,
            "sin enlace y ejecutando desde otra ruta: legado no cuenta"
        );
        assert_eq!(
            auto_start_status(true, false, None, "", exe, exe, true),
            AutoStartState::Enabled
        );
    }

    #[test]
    fn maintenance_guards() {
        assert_eq!(
            maintenance_error(false, false, false).unwrap(),
            "No se permite instalar o desinstalar con --datos."
        );
        assert!(maintenance_error(true, true, false)
            .unwrap()
            .contains("Cierra MacDock"));
        assert!(maintenance_error(true, false, true)
            .unwrap()
            .contains("vínculo"));
        assert_eq!(maintenance_error(true, false, false), None);
    }

    #[test]
    fn plans_shape() {
        let dir = r"C:\Users\x\AppData\Local\MacDock";
        let install = install_plan(dir, r"C:\tmp\Instalar MacDock.exe", 1_066_496, true);
        assert!(matches!(install[0], PlanStep::CreateDirectory(_)));
        assert!(install
            .iter()
            .any(|s| matches!(s, PlanStep::CopySelfToExe { .. })));
        let uninstall = uninstall_plan(dir, r"C:\tmp\Desinstalar MacDock.exe", true, true);
        assert!(matches!(uninstall[0], PlanStep::RestoreSettingsDryRun));
        assert!(matches!(
            uninstall.last().unwrap(),
            PlanStep::DeleteUninstallKeyTree
        ));
        // Sin auto-inicio el enlace queda desactivado en el plan.
        let noauto = install_plan(dir, dir, 10, false);
        assert!(noauto.iter().any(|s| matches!(
            s,
            PlanStep::UpdateStartLink {
                enabled: false,
                replace: true,
                ..
            }
        )));
    }
}
