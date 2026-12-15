//! Tabla de reglas de `LegacySettings.MakeRules` y clasificadores puros
//! (`AllowedKind`, `SafeSegment`, `LocalPath`) usados para validar los
//! respaldos heredados sin tocar el registro real.

pub const CV: &str = r"Software\Microsoft\Windows\CurrentVersion\";
pub const GPU: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
pub const SOUNDS: &str = r"AppEvents\Schemes\Apps\";

/// (ruta, tipo, nombres separados por '|') — verbatim de MakeRules.
pub const RULES: &[(&str, &str, &str)] = &[
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "DWord", "HideFileExt|Start_Layout|Start_TrackDocs|Start_TrackProgs|Start_IrisRecommendations|Start_AccountNotifications|LaunchTo|UseCompactMode"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Serialize", "DWord", "StartupDelayInMSec|WaitForIdleState"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "DWord", "AppsUseLightTheme|SystemUsesLightTheme"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "DWord", "SilentInstalledAppsEnabled|SoftLandingEnabled|SubscribedContent-310093Enabled|SubscribedContent-338393Enabled|SubscribedContent-353694Enabled|SubscribedContent-353696Enabled|RotatingLockScreenEnabled|RotatingLockScreenOverlayEnabled"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\BackgroundAccessApplications", "DWord", "GlobalUserDisabled"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Search", "DWord", "BackgroundAppGlobalToggle"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "DWord", "AppCaptureEnabled"),
    ("System\\GameConfigStore", "DWord", "GameDVR_Enabled"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "DWord", "TailoredExperiencesWithDiagnosticDataEnabled"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Privacy", "DWord", "TailoredExperiencesWithDiagnosticDataEnabled"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\UserProfileEngagement", "DWord", "ScoobeSystemSettingEnabled"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings", "DWord", "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND|NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings\\Windows.SystemToast.Suggested", "DWord", "Enabled"),
    (r"Software\Microsoft\Clipboard", "DWord", "EnableClipboardHistory"),
    (r"Control Panel\Desktop", "String", "MenuShowDelay|WallPaper|WallpaperStyle|FontSmoothing"),
    (r"Control Panel\Desktop", "DWord", "AutoColorization|FontSmoothingType"),
    (r"Control Panel\Cursors", "DWord", "CursorBaseSize"),
    (r"Control Panel\Cursors", "String", "(default)"),
    (r"Control Panel\Cursors", "ExpandString", "Arrow|Help|AppStarting|Wait|Crosshair|IBeam|NWPen|No|SizeNS|SizeWE|SizeNWSE|SizeNESW|SizeAll|UpArrow|Hand|Pin|Person"),
    (r"Software\Microsoft\Windows\DWM", "DWord", "AccentColor|ColorPrevalence"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent", "DWord", "AccentColorMenu|StartColorMenu"),
    ("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent", "Binary", "AccentPalette"),
    (r"Software\Policies\Microsoft\Windows\Explorer", "DWord", "HideRecommendedSection"),
    (r"Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}", "DWord", "System.IsPinnedToNameSpaceTree"),
    (r"Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}", "DWord", "System.IsPinnedToNameSpaceTree"),
    (r"AppEvents\Schemes", "String", "(default)"),
];

pub const STARTUP_APPROVED: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\";

fn eq(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// `SafeSegment`.
pub fn safe_segment(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= 240
        && value != "."
        && value != ".."
        && value
            .chars()
            .all(|c| !c.is_control() && c != '\\' && c != '/' && c != ':')
}

/// `LocalPath` (regex ^[A-Za-z]:\\[^<>"|?*\x00-\x1F]+$, sin segundo ':'
/// y ya normalizada: sin '/' ni segmentos '.'/'..', sin '\\' final).
pub fn local_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() < 4 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' || bytes[2] != b'\\' {
        return false;
    }
    if path.contains(':') && path[2..].contains(':') {
        return false;
    }
    if path.ends_with('\\')
        || path.contains('/')
        || path
            .chars()
            .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*') || (c as u32) < 0x20)
    {
        return false;
    }
    path[3..]
        .split('\\')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// Extension check como `Path.GetExtension(name) == ".exe"` (sin caso).
fn has_exe_extension(name: &str) -> bool {
    name.rfind('.')
        .is_some_and(|i| name[i..].eq_ignore_ascii_case(".exe"))
}

/// `AllowedKind`: tipo admitido para (ruta, nombre) o None si el original lanzaría.
pub fn allowed_kind(path: &str, name: &str) -> Option<&'static str> {
    for (rule_path, kind, names) in RULES {
        if eq(path, rule_path) && names.split('|').any(|n| eq(n, name)) {
            return Some(kind);
        }
    }
    if eq(path, GPU) && local_path(name) && has_exe_extension(name) {
        return Some("String");
    }
    let run = format!("{STARTUP_APPROVED}Run");
    let startup_folder = format!("{STARTUP_APPROVED}StartupFolder");
    if (eq(path, &run) || eq(path, &startup_folder)) && safe_segment(name) {
        return Some("Binary");
    }
    if path.len() > SOUNDS.len()
        && path[..SOUNDS.len()].eq_ignore_ascii_case(SOUNDS)
        && name == "(default)"
    {
        let parts: Vec<&str> = path[SOUNDS.len()..].split('\\').collect();
        if parts.len() == 3
            && safe_segment(parts[0])
            && safe_segment(parts[1])
            && eq(parts[2], ".Current")
        {
            return Some("String");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_lookup() {
        let adv = format!("{CV}Explorer\\Advanced");
        assert_eq!(allowed_kind(&adv, "HideFileExt"), Some("DWord"));
        assert_eq!(allowed_kind(&adv, "hidefileext"), Some("DWord"));
        assert_eq!(allowed_kind(&adv, "Otra"), None);
        assert_eq!(
            allowed_kind(r"Control Panel\Cursors", "Arrow"),
            Some("ExpandString")
        );
        assert_eq!(
            allowed_kind(r"Control Panel\Cursors", "(default)"),
            Some("String")
        );
        assert_eq!(allowed_kind(GPU, r"C:\Apps\juego.exe"), Some("String"));
        assert_eq!(allowed_kind(GPU, r"C:\Apps\juego.dll"), None);
        assert_eq!(allowed_kind(GPU, "relativo.exe"), None);
    }

    #[test]
    fn segments_and_paths() {
        assert!(safe_segment("OneDrive"));
        assert!(!safe_segment(".."));
        assert!(!safe_segment("a\\b"));
        assert!(!safe_segment("a:b"));
        assert!(local_path(r"C:\Usuarios\x\foto.jpg"));
        assert!(!local_path(r"C:\Usuarios\..\foto.jpg"));
        assert!(!local_path(r"C:\Usuarios\x\"));
        assert!(!local_path(r"\\servidor\recurso\foto.jpg"));
        assert!(!local_path(r"C:/Usuarios/x/foto.jpg"));
    }
}
