use std::ffi::c_void;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[repr(C)]
struct ExceptionRecord {
    code: u32,
    flags: u32,
    next: *const ExceptionRecord,
    address: *const c_void,
}

#[repr(C)]
struct ExceptionPointers {
    record: *const ExceptionRecord,
    context: *const c_void,
}

extern "system" {
    fn AddVectoredExceptionHandler(
        first: u32,
        handler: unsafe extern "system" fn(*const ExceptionPointers) -> i32,
    ) -> *mut c_void;
    fn RtlCaptureStackBackTrace(
        skip: u32,
        count: u32,
        frames: *mut *const c_void,
        hash: *mut u32,
    ) -> u16;
    fn GetCurrentThreadId() -> u32;
    fn GetCurrentProcessId() -> u32;
    fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut *const c_void) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *const c_void;
    fn GetModuleFileNameW(module: *const c_void, name: *mut u16, size: u32) -> u32;
}

fn address_info(address: *const c_void) -> String {
    let mut module = std::ptr::null();
    if unsafe { GetModuleHandleExW(0x6, address.cast(), &mut module) } == 0 {
        return format!("{address:p} desconocido");
    }
    let mut path = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) } as usize;
    format!(
        "{address:p} {}+0x{:x}",
        String::from_utf16_lossy(&path[..n.min(path.len())]),
        address as usize - module as usize
    )
}

unsafe extern "system" fn handle(pointers: *const ExceptionPointers) -> i32 {
    static WRITING: AtomicBool = AtomicBool::new(false);
    if pointers.is_null()
        || (*pointers).record.is_null()
        || (*(*pointers).record).code != 0xe0464645
    {
        return 0;
    }
    if WRITING.swap(true, Ordering::SeqCst) {
        return 0;
    }
    let dir = std::env::temp_dir().join("opencode").join("FINAL-p1");
    let path = dir.join(format!("crash-stack-{}.txt", GetCurrentProcessId()));
    if let Ok(mut file) = std::fs::File::create(path) {
        let _ = writeln!(
            file,
            "tid={} exception={}",
            GetCurrentThreadId(),
            address_info((*(*pointers).record).address)
        );
        let mut frames = [std::ptr::null(); 64];
        let count = RtlCaptureStackBackTrace(
            0,
            frames.len() as u32,
            frames.as_mut_ptr(),
            std::ptr::null_mut(),
        );
        for frame in &frames[..count as usize] {
            let _ = writeln!(file, "{}", address_info(*frame));
        }
    }
    WRITING.store(false, Ordering::SeqCst);
    0
}

pub fn install() {
    unsafe {
        AddVectoredExceptionHandler(1, handle);
    }
}

#[repr(C)]
struct UnicodeString {
    length: u16,
    capacity: u16,
    buffer: *const u16,
}

#[repr(C)]
struct LoadedLibrary {
    flags: u32,
    full_name: *const UnicodeString,
    base_name: *const UnicodeString,
    base: *const c_void,
    size: u32,
}

#[link(name = "ntdll")]
extern "system" {
    fn LdrRegisterDllNotification(
        flags: u32,
        callback: unsafe extern "system" fn(u32, *const LoadedLibrary, *mut c_void),
        context: *mut c_void,
        cookie: *mut *mut c_void,
    ) -> i32;
    fn LdrUnregisterDllNotification(cookie: *mut c_void) -> i32;
}

const GRAPHICS_LIBRARIES: [&str; 2] = ["dxgi.dll", "d3d11.dll"];
const STACK_LEN: usize = 32;
static LOADER_STACKS: [[AtomicUsize; STACK_LEN]; 2] =
    [const { [const { AtomicUsize::new(0) }; STACK_LEN] }; 2];

unsafe extern "system" fn record_library(reason: u32, data: *const LoadedLibrary, _: *mut c_void) {
    if reason != 1 || data.is_null() || (*data).base_name.is_null() {
        return;
    }
    let name = &*(*data).base_name;
    if name.buffer.is_null() {
        return;
    }
    let units = std::slice::from_raw_parts(name.buffer, usize::from(name.length) / 2);
    for (index, dll) in GRAPHICS_LIBRARIES.iter().enumerate() {
        if units.len() != dll.len()
            || !units.iter().zip(dll.bytes()).all(|(&unit, byte)| {
                unit == u16::from(byte)
                    || (byte.is_ascii_lowercase() && unit == u16::from(byte.to_ascii_uppercase()))
            })
        {
            continue;
        }
        let slot = &LOADER_STACKS[index];
        if slot[0].load(Ordering::Relaxed) == 0 {
            let mut frames = [std::ptr::null(); STACK_LEN];
            let count = RtlCaptureStackBackTrace(
                0,
                STACK_LEN as u32,
                frames.as_mut_ptr(),
                std::ptr::null_mut(),
            );
            for (address, cell) in frames.iter().take(usize::from(count)).zip(slot) {
                cell.store(*address as usize, Ordering::Relaxed);
            }
        }
        break;
    }
}

pub fn trace_graphics_loads(run: impl FnOnce() -> i32, path: &std::path::Path) -> i32 {
    let initial: [bool; 2] = GRAPHICS_LIBRARIES.map(|name| {
        let wide: Vec<_> = name.encode_utf16().chain(std::iter::once(0)).collect();
        !unsafe { GetModuleHandleW(wide.as_ptr()) }.is_null()
    });
    let mut cookie = std::ptr::null_mut();
    let status =
        unsafe { LdrRegisterDllNotification(0, record_library, std::ptr::null_mut(), &mut cookie) };
    if status != 0 {
        crate::out(&format!(
            "Carga de DLL: no se pudo registrar ({status:#x})."
        ));
        return 1;
    }
    let result = run();
    let status = unsafe { LdrUnregisterDllNotification(cookie) };
    if status != 0 {
        return 1;
    }
    let report = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(path)?;
        for ((name, initial), stack) in GRAPHICS_LIBRARIES.iter().zip(initial).zip(&LOADER_STACKS) {
            writeln!(file, "{name}: presente antes de registrar={initial}")?;
            for address in stack {
                let address = address.load(Ordering::Relaxed);
                if address != 0 {
                    writeln!(file, "{}", address_info(address as *const c_void))?;
                }
            }
        }
        Ok(())
    })();
    if let Err(error) = report {
        crate::out(&format!("Carga de DLL: {error}"));
        return 1;
    }
    result
}
