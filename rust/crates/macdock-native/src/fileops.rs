//! Ejecución de operaciones de archivo con el motor de Windows
//! (`FileOps.cs`): `SHFileOperationW` (mover/copiar/papelera/renombrar,
//! con deshacer), propiedades y «Abrir con». La lógica de planificación
//! (qué se mueve/copia y con qué banderas) está en `macdock-finder::ops`.

use crate::{wide, Hwnd};

#[repr(C)]
struct ShFileOpStruct {
    hwnd: Hwnd,
    w_func: u32,
    p_from: *const u16,
    p_to: *const u16,
    f_flags: u16,
    f_any_aborted: i32,
    h_name_mappings: isize,
    progress_title: *const u16,
}

#[repr(C)]
struct ShellExecuteInfo {
    cb_size: u32,
    f_mask: u32,
    hwnd: Hwnd,
    verb: *const u16,
    file: *const u16,
    parameters: *const u16,
    directory: *const u16,
    n_show: i32,
    inst_app: isize,
    id_list: *const std::ffi::c_void,
    class_name: *const u16,
    key_class: isize,
    hot_key: u32,
    _pad: u32,
    icon: isize,
    process: isize,
}

#[repr(C)]
struct OpenAsInfo {
    file: *const u16,
    class: *const u16,
    flags: u32,
    _pad: u32,
}

extern "system" {
    fn SHFileOperationW(op: *mut ShFileOpStruct) -> i32;
    fn ShellExecuteExW(info: *mut ShellExecuteInfo) -> i32;
    fn SHOpenWithDialog(owner: Hwnd, info: *const OpenAsInfo) -> i32;
    #[cfg(feature = "herramientas-elevadas")]
    fn GetLastError() -> u32;
}

pub const FO_MOVE: u32 = 1;
pub const FO_COPY: u32 = 2;
pub const FO_DELETE: u32 = 3;
pub const FO_RENAME: u32 = 4;

fn multi_wide(paths: &[String]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for p in paths {
        out.extend(p.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

fn double_wide(s: &str) -> Vec<u16> {
    let mut out: Vec<u16> = s.encode_utf16().collect();
    out.push(0);
    out.push(0);
    out
}

/// `FileOps.Run`: true si no hubo error ni cancelación.
pub fn run_file_operation(
    owner: Hwnd,
    func: u32,
    from: &[String],
    to: Option<&str>,
    flags: u16,
) -> bool {
    file_operation_outcome(owner, func, from, to, flags) == FileOutcome::Complete
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileOutcome {
    Complete,
    Cancelled,
    Incomplete,
    Failed,
}

fn shell_outcome(rc: i32, aborted: bool) -> FileOutcome {
    const CANCELLED_HRESULT: i32 = 0x8007_04c7u32 as i32;
    match (rc, aborted) {
        (0, false) => FileOutcome::Complete,
        (0x75 | 1223 | CANCELLED_HRESULT, _) => FileOutcome::Cancelled,
        (0, true) => FileOutcome::Incomplete,
        _ => FileOutcome::Failed,
    }
}

#[cfg(test)]
#[test]
fn file_outcome_does_not_treat_failure_or_cancel_as_success() {
    assert_eq!(shell_outcome(0, false), FileOutcome::Complete);
    assert_eq!(shell_outcome(0, true), FileOutcome::Incomplete);
    assert_eq!(shell_outcome(0x75, true), FileOutcome::Cancelled);
    assert_eq!(
        shell_outcome(0x8007_04c7u32 as i32, false),
        FileOutcome::Cancelled
    );
    assert_eq!(shell_outcome(5, true), FileOutcome::Failed);
}

pub fn file_operation_outcome(
    owner: Hwnd,
    func: u32,
    from: &[String],
    to: Option<&str>,
    flags: u16,
) -> FileOutcome {
    if func == FO_DELETE {
        return match recycle_only(owner, from) {
            Ok(complete) => shell_outcome(0, !complete),
            Err(error) => shell_outcome(error.code().0, false),
        };
    }
    if from.is_empty() {
        return FileOutcome::Failed;
    }
    let from_w = multi_wide(from);
    let to_w = to.map(double_wide);
    let mut op = ShFileOpStruct {
        hwnd: owner,
        w_func: func,
        p_from: from_w.as_ptr(),
        p_to: to_w.as_ref().map_or(std::ptr::null(), |w| w.as_ptr()),
        f_flags: flags,
        f_any_aborted: 0,
        h_name_mappings: 0,
        progress_title: std::ptr::null(),
    };
    let rc = unsafe { SHFileOperationW(&mut op) };
    shell_outcome(rc, op.f_any_aborted != 0)
}

fn recycle_only(owner: Hwnd, paths: &[String]) -> windows::core::Result<bool> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{HWND, RPC_E_CHANGED_MODE};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, IBindCtx, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        FileOperation, IFileOperation, IFileOperationProgressSink, IShellItem,
        SHCreateItemFromParsingName, FOFX_ADDUNDORECORD, FOFX_EARLYFAILURE, FOFX_RECYCLEONDELETE,
        FOF_NOERRORUI,
    };
    if paths.is_empty() {
        return Ok(false);
    }
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if com != RPC_E_CHANGED_MODE {
            com.ok()?;
        }
        let result = (|| {
            let operation: IFileOperation =
                CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
            if owner != 0 {
                operation.SetOwnerWindow(HWND(owner as *mut _))?;
            }
            operation.SetOperationFlags(
                FOFX_RECYCLEONDELETE | FOFX_ADDUNDORECORD | FOFX_EARLYFAILURE | FOF_NOERRORUI,
            )?;
            for path in paths {
                let name = HSTRING::from(path);
                let item: IShellItem =
                    SHCreateItemFromParsingName(PCWSTR(name.as_ptr()), None::<&IBindCtx>)?;
                operation.DeleteItem(&item, None::<&IFileOperationProgressSink>)?;
            }
            operation.PerformOperations()?;
            Ok(!operation.GetAnyOperationsAborted()?.as_bool())
        })();
        if com.is_ok() {
            CoUninitialize();
        }
        result
    }
}

/// `FileOps.Properties`: fMask 0xC (SEE_MASK_INVOKEIDLIST|SEE_MASK_FLAG_NO_UI), verb properties.
pub fn show_properties(path: &str) -> bool {
    let verb = wide("properties");
    let file = wide(path);
    let mut info = ShellExecuteInfo {
        cb_size: std::mem::size_of::<ShellExecuteInfo>() as u32,
        f_mask: 0xC,
        hwnd: 0,
        verb: verb.as_ptr(),
        file: file.as_ptr(),
        parameters: std::ptr::null(),
        directory: std::ptr::null(),
        n_show: 5,
        inst_app: 0,
        id_list: std::ptr::null(),
        class_name: std::ptr::null(),
        key_class: 0,
        hot_key: 0,
        _pad: 0,
        icon: 0,
        process: 0,
    };
    unsafe { ShellExecuteExW(&mut info) != 0 }
}

/// Lanza `exe` elevado con el verbo "runas" y SEE_MASK_NOCLOSEPROCESS:
/// devuelve el handle del proceso nuevo o el código Win32 (1223 si
/// el usuario cancela el UAC). Solo ante acción explícita del
/// usuario en Ajustes; nunca en pruebas.
#[cfg(feature = "herramientas-elevadas")]
pub fn launch_elevated(exe: &str, args: &str) -> Result<isize, i32> {
    let verb = wide("runas");
    let file = wide(exe);
    let params = wide(args);
    let mut info = ShellExecuteInfo {
        cb_size: std::mem::size_of::<ShellExecuteInfo>() as u32,
        f_mask: 0x40,
        hwnd: 0,
        verb: verb.as_ptr(),
        file: file.as_ptr(),
        parameters: params.as_ptr(),
        directory: std::ptr::null(),
        n_show: 1,
        inst_app: 0,
        id_list: std::ptr::null(),
        class_name: std::ptr::null(),
        key_class: 0,
        hot_key: 0,
        _pad: 0,
        icon: 0,
        process: 0,
    };
    if unsafe { ShellExecuteExW(&mut info) } != 0 {
        Ok(info.process)
    } else {
        Err(unsafe { GetLastError() } as i32)
    }
}

/// `FileOps.OpenWith`: Flags=5 (OAIF_ALLOW_REGISTRATION|OAIF_REGISTER_EXT).
pub fn open_with_dialog(path: &str) {
    let file = wide(path);
    let info = OpenAsInfo {
        file: file.as_ptr(),
        class: std::ptr::null(),
        flags: 5,
        _pad: 0,
    };
    unsafe {
        SHOpenWithDialog(0, &info);
    }
}

/// `FileOps.ShowInExplorer`: explorer.exe /select,"<path>".
pub fn show_in_explorer(path: &str) {
    let params = wide(&format!("/select,\"{path}\""));
    let exe = wide("explorer.exe");
    let mut info = ShellExecuteInfo {
        cb_size: std::mem::size_of::<ShellExecuteInfo>() as u32,
        f_mask: 0,
        hwnd: 0,
        verb: std::ptr::null(),
        file: exe.as_ptr(),
        parameters: params.as_ptr(),
        directory: std::ptr::null(),
        n_show: 1,
        inst_app: 0,
        id_list: std::ptr::null(),
        class_name: std::ptr::null(),
        key_class: 0,
        hot_key: 0,
        _pad: 0,
        icon: 0,
        process: 0,
    };
    unsafe {
        ShellExecuteExW(&mut info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_sizes() {
        assert_eq!(std::mem::size_of::<ShFileOpStruct>(), 56);
        assert_eq!(std::mem::size_of::<ShellExecuteInfo>(), 112);
        assert_eq!(std::mem::size_of::<OpenAsInfo>(), 24);
    }
}
