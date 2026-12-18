use std::ffi::c_void;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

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
