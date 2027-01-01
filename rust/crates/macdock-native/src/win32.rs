//! Familias user32/kernel32/advapi32 propias (triviales): hooks de
//! teclado y de eventos de ventana (hilos con bucle de mensajes),
//! SendInput, hotkeys, timers, SystemParametersInfo, cursor, consultas
//! de ventanas/procesos, memoria del sistema y privilegios de token.
//! Todo el `unsafe` queda en este crate.

use crate::{wide, Hwnd, Point, Rect};
use std::cell::{Cell, RefCell};
use std::sync::mpsc;

const WH_KEYBOARD_LL: i32 = 13;
const WH_MOUSE_LL: i32 = 14;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_QUIT: u32 = 0x0012;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    _pad: u32,
    dw_extra_info: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct KeyboardInput {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    _pad: u32,
    dw_extra_info: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct HardwareInput {
    msg: u32,
    param_l: u16,
    param_h: u16,
}
#[repr(C)]
union InputData {
    mouse: MouseInput,
    keyboard: KeyboardInput,
    hardware: HardwareInput,
}
#[repr(C)]
struct Input {
    kind: u32,
    _pad: u32,
    data: InputData,
}

#[repr(C)]
struct GuiThreadInfo {
    cb_size: u32,
    flags: u32,
    hwnd_active: Hwnd,
    hwnd_focus: Hwnd,
    hwnd_capture: Hwnd,
    hwnd_menu_owner: Hwnd,
    hwnd_move_size: Hwnd,
    hwnd_caret: Hwnd,
    rc_caret: Rect,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MemoryStatusEx {
    dw_length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

impl MemoryStatusEx {
    pub fn avail_phys(&self) -> u64 {
        self.avail_phys
    }
    pub fn total_phys(&self) -> u64 {
        self.total_phys
    }
    pub fn memory_load(&self) -> u32 {
        self.memory_load
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Luid {
    low: u32,
    high: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct LuidAndAttributes {
    luid: Luid,
    attributes: u32,
}
#[repr(C)]
struct TokenPrivileges {
    count: u32,
    _pad: u32,
    privs: [LuidAndAttributes; 1],
}

type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

extern "system" {
    fn SetWindowsHookExW(id: i32, proc: HookProc, module: isize, thread_id: u32) -> isize;
    fn UnhookWindowsHookEx(hook: isize) -> i32;
    fn CallNextHookEx(hook: isize, code: i32, w: usize, l: isize) -> isize;
    fn SetWinEventHook(
        min_event: u32,
        max_event: u32,
        module: isize,
        proc: *const std::ffi::c_void,
        process_id: u32,
        thread_id: u32,
        flags: u32,
    ) -> isize;
    fn UnhookWinEvent(hook: isize) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min_filter: u32, max_filter: u32) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn PostThreadMessageW(thread_id: u32, msg: u32, w: usize, l: isize) -> i32;
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    fn RegisterHotKey(hwnd: Hwnd, id: i32, modifiers: u32, vk: u32) -> i32;
    fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> i32;
    fn SetTimer(hwnd: Hwnd, id: usize, interval_ms: u32, callback: Option<TimerCallback>) -> usize;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(
        menu: isize,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: Hwnd,
        rect: *const Rect,
    ) -> i32;
    fn DestroyMenu(menu: isize) -> i32;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn SystemParametersInfoW(
        action: u32,
        ui_param: usize,
        param: *mut std::ffi::c_void,
        flags: u32,
    ) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
    #[link_name = "mouse_event"]
    fn mouse_event_ffi(flags: u32, dx: i32, dy: i32, data: u32, extra: usize);
    fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
    fn EnumWindows(callback: Option<EnumWindowsProc>, state: isize) -> i32;
    fn EnumChildWindows(parent: Hwnd, callback: Option<EnumWindowsProc>, state: isize) -> i32;
    fn IsWindowVisible(hwnd: Hwnd) -> i32;
    fn IsWindow(hwnd: Hwnd) -> i32;
    fn IsIconic(hwnd: Hwnd) -> i32;
    fn IsZoomed(hwnd: Hwnd) -> i32;
    fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, buffer: *mut u16, max: i32) -> i32;
    fn GetClassNameW(hwnd: Hwnd, buffer: *mut u16, max: i32) -> i32;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    fn GetForegroundWindow() -> Hwnd;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn BringWindowToTop(hwnd: Hwnd) -> i32;
    fn AttachThreadInput(id_attach: u32, id_attach_to: u32, attach: i32) -> i32;
    fn SwitchToThisWindow(hwnd: Hwnd, alt_tab: i32);
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn GetAncestor(hwnd: Hwnd, flags: u32) -> Hwnd;
    fn WindowFromPoint(point: Point) -> Hwnd;
    fn MonitorFromWindow(hwnd: Hwnd, flags: u32) -> isize;
    fn MonitorFromPoint(point: Point, flags: u32) -> isize;
    fn GetGUIThreadInfo(thread_id: u32, info: *mut GuiThreadInfo) -> i32;
    fn AttachConsole(process_id: u32) -> i32;
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        attrs: *const std::ffi::c_void,
        creation: u32,
        flags: u32,
        template: isize,
    ) -> isize;
    fn WriteConsoleW(
        handle: isize,
        buffer: *const u16,
        chars: u32,
        written: *mut u32,
        reserved: *mut std::ffi::c_void,
    ) -> i32;
    fn WriteFile(
        handle: isize,
        buffer: *const u8,
        bytes: u32,
        written: *mut u32,
        overlapped: *mut std::ffi::c_void,
    ) -> i32;
    fn GetStdHandle(which: u32) -> isize;
    fn CloseHandle(handle: isize) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(
        process: isize,
        flags: u32,
        buffer: *mut u16,
        size: *mut u32,
    ) -> i32;
    fn GetCurrentProcess() -> isize;
    fn SetProcessWorkingSetSize(process: isize, min: isize, max: isize) -> i32;
    fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> i32;
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32;
    fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut Luid) -> i32;
    fn AdjustTokenPrivileges(
        token: isize,
        disable_all: i32,
        new_state: *const TokenPrivileges,
        buffer_len: u32,
        prev: *mut TokenPrivileges,
        return_len: *mut u32,
    ) -> i32;
}

type EnumWindowsProc = unsafe extern "system" fn(Hwnd, isize) -> i32;

/// EnumWindows con clausura (para el inventario de ventanas del Dock).
pub fn enum_windows<F: FnMut(Hwnd) -> bool>(f: F) {
    struct S<'a>(&'a mut (dyn FnMut(Hwnd) -> bool + 'a));
    unsafe extern "system" fn tr(hwnd: Hwnd, state: isize) -> i32 {
        let s = &mut *(state as *mut S);
        let cb: &mut dyn FnMut(Hwnd) -> bool = s.0;
        if cb(hwnd) {
            1
        } else {
            0
        }
    }
    let mut boxed: Box<dyn FnMut(Hwnd) -> bool> = Box::new(f);
    let mut s = S(&mut boxed);
    unsafe {
        EnumWindows(Some(tr), &mut s as *mut S as isize);
    }
}

/// EnumChildWindows con clausura (por ejemplo para encontrar hijos
/// `DesktopWindowContentBridge` de `Shell_TrayWnd`).
pub fn enum_child_windows_of<F: FnMut(Hwnd) -> bool>(parent: Hwnd, f: F) {
    struct S<'a>(&'a mut (dyn FnMut(Hwnd) -> bool + 'a));
    unsafe extern "system" fn tr(hwnd: Hwnd, state: isize) -> i32 {
        let s = &mut *(state as *mut S);
        let cb: &mut dyn FnMut(Hwnd) -> bool = s.0;
        if cb(hwnd) {
            1
        } else {
            0
        }
    }
    let mut boxed: Box<dyn FnMut(Hwnd) -> bool> = Box::new(f);
    let mut s = S(&mut boxed);
    unsafe {
        EnumChildWindows(parent, Some(tr), &mut s as *mut S as isize);
    }
}

pub fn is_window_visible(hwnd: Hwnd) -> bool {
    unsafe { IsWindowVisible(hwnd) != 0 }
}
pub fn is_window(hwnd: Hwnd) -> bool {
    unsafe { IsWindow(hwnd) != 0 }
}
pub fn is_iconic(hwnd: Hwnd) -> bool {
    unsafe { IsIconic(hwnd) != 0 }
}
pub fn is_zoomed(hwnd: Hwnd) -> bool {
    unsafe { IsZoomed(hwnd) != 0 }
}
pub fn window_restore_placement(hwnd: Hwnd) -> Option<(Rect, bool)> {
    #[repr(C)]
    struct Placement {
        size: u32,
        flags: u32,
        command: u32,
        minimum: [i32; 2],
        maximum: [i32; 2],
        normal: Rect,
    }
    extern "system" {
        fn GetWindowPlacement(hwnd: Hwnd, placement: *mut Placement) -> i32;
    }
    let mut placement = Placement {
        size: std::mem::size_of::<Placement>() as u32,
        flags: 0,
        command: 0,
        minimum: [0; 2],
        maximum: [0; 2],
        normal: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
    };
    (unsafe { GetWindowPlacement(hwnd, &mut placement) } != 0)
        .then_some((placement.normal, placement.flags & 2 != 0))
}
pub fn get_window_rect(hwnd: Hwnd) -> Option<Rect> {
    let mut r = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(hwnd, &mut r) } != 0 {
        Some(r)
    } else {
        None
    }
}
pub fn window_text(hwnd: Hwnd) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let written = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if written <= 0 {
        return String::new();
    }
    buf.truncate(written as usize);
    String::from_utf16_lossy(&buf)
}
pub fn class_name(hwnd: Hwnd) -> String {
    let mut buf = vec![0u16; 256];
    let written = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), 256) };
    if written <= 0 {
        return String::new();
    }
    buf.truncate(written as usize);
    String::from_utf16_lossy(&buf)
}
pub fn window_process_id(hwnd: Hwnd) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    pid
}
extern "system" {
    fn GetWindow(hwnd: Hwnd, cmd: u32) -> Hwnd;
}

/// `GetWindow(hwnd, GW_OWNER=4)` para la elegibilidad de animación.
pub fn window_owner(hwnd: Hwnd) -> Option<Hwnd> {
    let owner = unsafe { GetWindow(hwnd, 4) };
    if owner == 0 {
        None
    } else {
        Some(owner)
    }
}

pub fn foreground_window() -> Hwnd {
    unsafe { GetForegroundWindow() }
}

/// Solo considera oclusión si una ventana opaca en primer plano está encima.
pub fn foreground_covers(hwnd: Hwnd, region: Rect) -> bool {
    let foreground = foreground_window();
    if foreground == 0
        || foreground == hwnd
        || is_iconic(foreground)
        || !is_window_visible(foreground)
        || get_window_long_ptr(foreground, -20) & 0x80000 != 0
    {
        return false;
    }
    let Some(rect) = get_window_rect(foreground) else {
        return false;
    };
    if rect.left > region.left
        || rect.top > region.top
        || rect.right < region.right
        || rect.bottom < region.bottom
    {
        return false;
    }
    let mut above = hwnd;
    for _ in 0..256 {
        above = unsafe { GetWindow(above, 3) }; // GW_HWNDPREV
        if above == foreground {
            return true;
        }
        if above == 0 {
            return false;
        }
    }
    false
}
pub fn set_foreground_window(hwnd: Hwnd) -> bool {
    unsafe { SetForegroundWindow(hwnd) != 0 }
}
pub fn bring_window_to_top(hwnd: Hwnd) -> bool {
    unsafe { BringWindowToTop(hwnd) != 0 }
}

/// `Dock.cs:4811 Focus`: trae al frente una ventana ajena uniendo
/// temporalmente la cola de entrada con la del hilo en primer plano.
pub fn focus_window(hwnd: Hwnd) -> bool {
    if hwnd == 0 {
        return false;
    }
    let fg = foreground_window();
    let tid = unsafe { GetWindowThreadProcessId(hwnd, std::ptr::null_mut()) };
    let ftid = if fg != 0 {
        unsafe { GetWindowThreadProcessId(fg, std::ptr::null_mut()) }
    } else {
        0
    };
    let attach = tid != 0 && ftid != 0 && tid != ftid;
    if attach {
        unsafe { AttachThreadInput(ftid, tid, 1) };
    }
    if is_iconic(hwnd) {
        show_window(hwnd, 9);
    }
    bring_window_to_top(hwnd);
    let mut ok = set_foreground_window(hwnd);
    if foreground_window() != hwnd {
        unsafe { SwitchToThisWindow(hwnd, 1) };
        ok = foreground_window() == hwnd || ok;
    }
    if attach {
        unsafe { AttachThreadInput(ftid, tid, 0) };
    }
    ok
}
pub fn show_window(hwnd: Hwnd, cmd: i32) -> bool {
    unsafe { ShowWindow(hwnd, cmd) != 0 }
}
pub fn set_window_pos(
    hwnd: Hwnd,
    after: Hwnd,
    x: i32,
    y: i32,
    cx: i32,
    cy: i32,
    flags: u32,
) -> bool {
    unsafe { SetWindowPos(hwnd, after, x, y, cx, cy, flags) != 0 }
}
pub fn get_window_long_ptr(hwnd: Hwnd, index: i32) -> isize {
    unsafe { GetWindowLongPtrW(hwnd, index) }
}
pub fn set_window_long_ptr(hwnd: Hwnd, index: i32, value: isize) -> isize {
    unsafe { SetWindowLongPtrW(hwnd, index, value) }
}
pub fn get_ancestor(hwnd: Hwnd, flags: u32) -> Hwnd {
    unsafe { GetAncestor(hwnd, flags) }
}
pub fn window_from_point(point: Point) -> Hwnd {
    unsafe { WindowFromPoint(point) }
}
pub fn monitor_from_window(hwnd: Hwnd, flags: u32) -> isize {
    unsafe { MonitorFromWindow(hwnd, flags) }
}

pub fn is_borderless_full_monitor(hwnd: Hwnd) -> bool {
    const WS_CAPTION: isize = 0x00C00000;
    if hwnd == 0 || get_window_long_ptr(hwnd, -16) & WS_CAPTION != 0 {
        return false;
    }
    let Some(rect) = get_window_rect(hwnd) else {
        return false;
    };
    let monitor = monitor_from_window(hwnd, 0);
    let mut info: LocalMonitorInfoExW = unsafe { std::mem::zeroed() };
    info.cb_size = std::mem::size_of_val(&info) as u32;
    monitor != 0
        && unsafe { GetMonitorInfoW(monitor, &mut info) } != 0
        && (rect.left, rect.top, rect.right, rect.bottom)
            == (
                info.rc_monitor.left,
                info.rc_monitor.top,
                info.rc_monitor.right,
                info.rc_monitor.bottom,
            )
}

#[repr(C)]
struct LocalMonitorInfoExW {
    cb_size: u32,
    rc_monitor: Rect,
    rc_work: Rect,
    dw_flags: u32,
    sz_device: [u16; 32],
}

extern "system" {
    fn GetMonitorInfoW(monitor: isize, info: *mut LocalMonitorInfoExW) -> i32;
    fn GetLayeredWindowAttributes(
        hwnd: Hwnd,
        cr_key: *mut u32,
        alpha: *mut u8,
        flags: *mut u32,
    ) -> i32;
    fn SetLayeredWindowAttributes(hwnd: Hwnd, cr_key: u32, alpha: u8, flags: u32) -> i32;
}

/// `\\.\DISPLAYn` del monitor de la ventana (`MonitorDeviceOf` del juez).
pub fn monitor_device_of(hwnd: Hwnd) -> Option<String> {
    let monitor = unsafe { MonitorFromWindow(hwnd, 2) };
    if monitor == 0 {
        return None;
    }
    let mut info = LocalMonitorInfoExW {
        cb_size: std::mem::size_of::<LocalMonitorInfoExW>() as u32,
        rc_monitor: Rect::default(),
        rc_work: Rect::default(),
        dw_flags: 0,
        sz_device: [0; 32],
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    let len = info
        .sz_device
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(info.sz_device.len());
    if len == 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&info.sz_device[..len]))
}

/// Atributos actuales de una ventana en capa (`GetLayeredWindowAttributes`).
pub fn layered_attributes(hwnd: Hwnd) -> Option<(u32, u8, u32)> {
    let (mut cr_key, mut alpha, mut flags) = (0u32, 0u8, 0u32);
    if unsafe { GetLayeredWindowAttributes(hwnd, &mut cr_key, &mut alpha, &mut flags) } != 0 {
        Some((cr_key, alpha, flags))
    } else {
        None
    }
}

pub fn set_layered_window_attributes(hwnd: Hwnd, cr_key: u32, alpha: u8, flags: u32) -> bool {
    unsafe { SetLayeredWindowAttributes(hwnd, cr_key, alpha, flags) != 0 }
}

/// ABM_GETSTATE (4): estado de auto-ocultar de la barra (bit 0).
pub fn appbar_state(hwnd: Hwnd) -> isize {
    let mut abd = AppBarData {
        cb_size: std::mem::size_of::<AppBarData>() as u32,
        hwnd,
        callback_msg: 0,
        edge: 0,
        rc: [0; 4],
        lparam: 0,
    };
    unsafe { SHAppBarMessage(4, &mut abd) as isize }
}

/// ABM_SETSTATE (10).
pub fn appbar_set_state(hwnd: Hwnd, state: isize) {
    let mut abd = AppBarData {
        cb_size: std::mem::size_of::<AppBarData>() as u32,
        hwnd,
        callback_msg: 0,
        edge: 0,
        rc: [0; 4],
        lparam: state,
    };
    unsafe {
        SHAppBarMessage(10, &mut abd);
    }
}
extern "system" {
    fn FindWindowExW(parent: Hwnd, after: Hwnd, class: *const u16, title: *const u16) -> Hwnd;
    fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize;
}

/// FindWindowEx (clase/título opcionales).
pub fn find_window_ex(parent: Hwnd, after: Hwnd, class: Option<&str>, title: Option<&str>) -> Hwnd {
    let c = class.map(wide);
    let t = title.map(wide);
    unsafe {
        FindWindowExW(
            parent,
            after,
            c.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null()),
            t.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null()),
        )
    }
}

extern "system" {
    fn GetProcessHeap() -> isize;
    fn HeapCompact(heap: isize, flags: u32) -> usize;
}

/// APPBARDATA para `SHAppBarMessage` (reserva de la MenuBar, Ola C).
#[repr(C)]
pub struct AppBarData {
    pub cb_size: u32,
    pub hwnd: isize,
    pub callback_msg: u32,
    pub edge: u32,
    pub rc: [i32; 4],
    pub lparam: isize,
}

#[link(name = "shell32")]
extern "system" {
    fn SHAppBarMessage(msg: u32, data: *mut AppBarData) -> usize;
}

/// ABM_NEW (0): registra la ventana como appbar.
pub fn appbar_new(hwnd: Hwnd, callback_msg: u32) {
    let mut abd = AppBarData {
        cb_size: std::mem::size_of::<AppBarData>() as u32,
        hwnd,
        callback_msg,
        edge: 0,
        rc: [0; 4],
        lparam: 0,
    };
    unsafe {
        SHAppBarMessage(0, &mut abd);
    }
}

/// ABM_REMOVE (1): libera la banda reservada.
pub fn appbar_remove(hwnd: Hwnd) {
    let mut abd = AppBarData {
        cb_size: std::mem::size_of::<AppBarData>() as u32,
        hwnd,
        callback_msg: 0,
        edge: 0,
        rc: [0; 4],
        lparam: 0,
    };
    unsafe {
        SHAppBarMessage(1, &mut abd);
    }
}

/// ABM_QUERYPOS (2) + ABM_SETPOS (3) en el borde superior, como
/// `MenuBar.SetPos` (Island.cs): pregunta, acota al alto y fija.
pub fn appbar_set_pos_top(hwnd: Hwnd, rect: [i32; 4]) {
    let height = rect[3] - rect[1];
    let mut abd = AppBarData {
        cb_size: std::mem::size_of::<AppBarData>() as u32,
        hwnd,
        callback_msg: 0,
        edge: 1,
        rc: rect,
        lparam: 0,
    };
    unsafe {
        SHAppBarMessage(2, &mut abd);
        abd.rc[3] = abd.rc[1] + height;
        SHAppBarMessage(3, &mut abd);
    }
}

/// `NetworkInterface.GetIsNetworkAvailable()` (MenuBar.cs:350) vía
/// `INetworkListManager.GetConnectivity` (el export directo
/// `GetNetworkConnectivityState` no está en el import-lib de MinGW).
pub fn network_available() -> bool {
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::Networking::NetworkListManager::{
        INetworkListManager, NetworkListManager, NLM_CONNECTIVITY_DISCONNECTED,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    // Caché de 5 s: la barra la consulta en cada tick y el COM de red
    // no merece una instanciación por pasada.
    static CACHE: OnceLock<Mutex<Option<(std::time::Instant, bool)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some((at, value)) = *guard {
            if at.elapsed().as_secs() < 5 {
                return value;
            }
        }
    }
    let value = if !crate::shell_com::ensure_com() {
        false
    } else {
        match unsafe {
            CoCreateInstance::<_, INetworkListManager>(&NetworkListManager, None, CLSCTX_ALL)
        } {
            Ok(mgr) => unsafe {
                mgr.GetConnectivity()
                    .map(|c| c != NLM_CONNECTIVITY_DISCONNECTED)
                    .unwrap_or(false)
            },
            Err(_) => false,
        }
    };
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((std::time::Instant::now(), value));
    }
    value
}

#[link(name = "version")]
extern "system" {
    fn GetFileVersionInfoSizeW(name: *const u16, handle: *mut u32) -> u32;
    fn GetFileVersionInfoW(name: *const u16, handle: u32, size: u32, buffer: *mut u8) -> i32;
    fn VerQueryValueW(
        block: *const u8,
        sub_block: *const u16,
        buffer: *mut *mut u8,
        len: *mut u32,
    ) -> i32;
}

/// FileDescription del VERSIONINFO (NiceName de MenuBar.cs:149), para
/// el nombre amable de la app activa. None si no hay recurso.
pub fn file_description(path: &str) -> Option<String> {
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let name = wide(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(name.as_ptr(), std::ptr::null_mut());
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        if GetFileVersionInfoW(name.as_ptr(), 0, size, buf.as_mut_ptr()) == 0 {
            return None;
        }
        let mut val: *mut u8 = std::ptr::null_mut();
        let mut len: u32 = 0;
        let trans = wide("\\VarFileInfo\\Translation");
        if VerQueryValueW(buf.as_ptr(), trans.as_ptr(), &mut val, &mut len) == 0 || len < 4 {
            return None;
        }
        let lang = u16::from_le_bytes([*val, *val.add(1)]);
        let cp = u16::from_le_bytes([*val.add(2), *val.add(3)]);
        let sub = wide(&format!(
            "\\StringFileInfo\\{lang:04x}{cp:04x}\\FileDescription"
        ));
        let mut desc: *mut u8 = std::ptr::null_mut();
        let mut dlen: u32 = 0;
        if VerQueryValueW(buf.as_ptr(), sub.as_ptr(), &mut desc, &mut dlen) == 0 || dlen == 0 {
            return None;
        }
        let units = std::slice::from_raw_parts(desc as *const u16, dlen as usize);
        let text = String::from_utf16_lossy(units);
        let text = text.trim_end_matches('\0').to_string();
        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }
}

extern "system" {
    fn SetWindowDisplayAffinity(hwnd: Hwnd, affinity: u32) -> i32;
}

#[repr(C)]
struct OsVersionInfo {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    service_pack: [u16; 128],
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(version: *mut OsVersionInfo) -> i32;
}

fn supports_capture_exclusion(major: u32, build: u32) -> bool {
    major > 10 || (major == 10 && build >= 19041)
}

/// `SetWindowDisplayAffinity`: WDA_NONE=0, WDA_MONITOR=1,
/// WDA_EXCLUDEFROMCAPTURE=0x11 (Win10 ≥2004). Devuelve si tuvo éxito.
pub fn set_window_display_affinity(hwnd: Hwnd, affinity: u32) -> bool {
    if affinity == 0x11 {
        let mut version = OsVersionInfo {
            size: std::mem::size_of::<OsVersionInfo>() as u32,
            major: 0,
            minor: 0,
            build: 0,
            platform: 0,
            service_pack: [0; 128],
        };
        // Older Windows can accept 0x11 but apply WDA_MONITOR instead.
        if unsafe { RtlGetVersion(&mut version) } != 0
            || !supports_capture_exclusion(version.major, version.build)
        {
            return false;
        }
    }
    unsafe { SetWindowDisplayAffinity(hwnd, affinity) != 0 }
}

#[cfg(test)]
#[test]
fn capture_exclusion_requires_windows_10_2004() {
    assert!(!supports_capture_exclusion(6, 19041));
    assert!(!supports_capture_exclusion(10, 19040));
    assert!(supports_capture_exclusion(10, 19041));
    assert!(supports_capture_exclusion(10, 22631));
}

extern "system" {
    fn SendMessageTimeoutW(
        hwnd: isize,
        msg: u32,
        wparam: usize,
        lparam: isize,
        flags: u32,
        timeout: u32,
        result: *mut usize,
    ) -> isize;
    fn GetClassLongPtrW(hwnd: Hwnd, index: i32) -> usize;
}

/// El icono pertenece a la ventana. No se debe destruir.
pub fn window_icon(hwnd: Hwnd) -> Option<isize> {
    let mut icon = 0;
    unsafe {
        if SendMessageTimeoutW(hwnd, 0x007f, 1, 0, 0x0003, 30, &mut icon) != 0 && icon != 0 {
            return Some(icon as isize);
        }
        // GCLP_HICON y GCLP_HICONSM.
        [-14, -34]
            .into_iter()
            .map(|index| GetClassLongPtrW(hwnd, index))
            .find(|&icon| icon != 0)
            .map(|icon| icon as isize)
    }
}

/// `N.BroadcastSetting`: avisa a las ventanas del cambio de tema
/// (WM_SETTINGCHANGE a HWND_BROADCAST, SMTO_ABORTIFHUNG).
pub fn broadcast_setting_change(param: &str) {
    let wide: Vec<u16> = param.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        SendMessageTimeoutW(
            -1isize,
            0x001A,
            0,
            wide.as_ptr() as isize,
            0x0002,
            1000,
            std::ptr::null_mut(),
        );
    }
}

/// Compacta el heap del proceso (devuelve páginas libres al SO cuando el
/// gestor puede; se llama al contraer la Isla para no retener buffers).
pub fn heap_compact_process() {
    unsafe {
        HeapCompact(GetProcessHeap(), 0);
    }
}

/// SendMessage síncrono.
pub fn send_message(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    unsafe { SendMessageW(hwnd, msg, w, l) }
}

extern "system" {
    fn SetCapture(hwnd: Hwnd) -> Hwnd;
    fn ReleaseCapture() -> i32;
}

pub fn set_capture(hwnd: Hwnd) {
    unsafe {
        SetCapture(hwnd);
    }
}
pub fn release_capture() {
    unsafe {
        ReleaseCapture();
    }
}

pub fn release_capture_for(hwnd: Hwnd) {
    extern "system" {
        fn GetCapture() -> Hwnd;
    }
    if unsafe { GetCapture() } == hwnd {
        release_capture();
    }
}

pub fn monitor_from_point(point: Point, flags: u32) -> isize {
    unsafe { MonitorFromPoint(point, flags) }
}

extern "system" {
    fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    #[link_name = "SHEmptyRecycleBinW"]
    fn SHEmptyRecycleBinW2(hwnd: Hwnd, root: *const u16, flags: u32) -> i32;
}

// SHQueryUserNotificationState: 2=ocupado, 3/4=presentación/D3D.
extern "system" {
    fn OpenInputDesktop(flags: u32, inherit: i32, access: u32) -> isize;
    fn CloseDesktop(desktop: isize) -> i32;
}

pub fn describe_current_worker(name: &str) {
    use windows::core::{s, w};
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

    type Describe = unsafe extern "system" fn(isize, *const u16) -> i32;
    static DESCRIBE: std::sync::OnceLock<Option<Describe>> = std::sync::OnceLock::new();
    let describe = DESCRIBE.get_or_init(|| unsafe {
        let kernel = GetModuleHandleW(w!("kernel32.dll")).ok()?;
        let entry = GetProcAddress(kernel, s!("SetThreadDescription"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Describe,
        >(entry))
    });
    let result = describe.map(|describe| {
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // -2 es el pseudohandle del hilo que llama; no se cierra.
        unsafe { describe(-2, name.as_ptr()) }
    });
    #[cfg(feature = "cpu-diagnostics")]
    crate::cpu_diagnostics::name_thread(name, result);
    #[cfg(not(feature = "cpu-diagnostics"))]
    let _ = result;
}

/// Sesión bloqueada: C# usa `WTS_SESSION_LOCK`; aquí una sesión sin
/// escritorio de entrada o con una pantalla de bloqueo delante cuenta igual.
pub fn session_locked() -> bool {
    const DESKTOP_READOBJECTS: u32 = 0x0001;
    let desktop = unsafe { OpenInputDesktop(0, 0, DESKTOP_READOBJECTS) };
    if desktop == 0 {
        return true;
    }
    unsafe { CloseDesktop(desktop) };
    matches!(
        class_name(foreground_window()).as_str(),
        "LockApp" | "LogonUI"
    )
}

pub fn sh_query_user_notification_state() -> Option<i32> {
    let mut state: i32 = 0;
    if unsafe { SHQueryUserNotificationState(&mut state) } == 0 {
        Some(state)
    } else {
        None
    }
}

/// Vacía la papelera (SHEmptyRecycleBin sin flags extra).
pub fn sh_empty_recycle_bin(hwnd: Hwnd) -> bool {
    unsafe { SHEmptyRecycleBinW2(hwnd, std::ptr::null(), 0) == 0 }
}
/// Ventana con foco del hilo GUI dado (Dock lo usa para la lupa).
pub fn gui_thread_focus_window(thread_id: u32) -> Option<Hwnd> {
    let mut info = GuiThreadInfo {
        cb_size: std::mem::size_of::<GuiThreadInfo>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    if unsafe { GetGUIThreadInfo(thread_id, &mut info) } == 0 {
        return None;
    }
    if info.hwnd_focus == 0 {
        None
    } else {
        Some(info.hwnd_focus)
    }
}

pub fn foreground_focus_without_caret() -> Option<Hwnd> {
    let mut info = GuiThreadInfo {
        cb_size: std::mem::size_of::<GuiThreadInfo>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    (unsafe { GetGUIThreadInfo(0, &mut info) } != 0 && info.hwnd_caret == 0 && info.hwnd_focus != 0)
        .then_some(info.hwnd_focus)
}

pub fn get_async_key_state(vk: i32) -> i16 {
    unsafe { GetAsyncKeyState(vk) }
}
pub fn key_down(vk: i32) -> bool {
    get_async_key_state(vk) & 0x8000u16 as i16 != 0
}

pub fn drive_type(root: &str) -> u32 {
    let root = crate::wide(root);
    unsafe { GetDriveTypeW(root.as_ptr()) }
}

pub fn file_attributes(path: &str) -> Option<u32> {
    extern "system" {
        fn GetFileAttributesW(name: *const u16) -> u32;
    }
    let path = crate::wide(path);
    let attrs = unsafe { GetFileAttributesW(path.as_ptr()) };
    (attrs != u32::MAX).then_some(attrs)
}
pub fn register_hot_key(hwnd: Hwnd, id: i32, modifiers: u32, vk: u32) -> bool {
    unsafe { RegisterHotKey(hwnd, id, modifiers, vk) != 0 }
}
pub fn unregister_hot_key(hwnd: Hwnd, id: i32) -> bool {
    unsafe { UnregisterHotKey(hwnd, id) != 0 }
}
pub fn set_timer(hwnd: Hwnd, id: usize, interval_ms: u32) -> usize {
    register_timer(hwnd, id, interval_ms, None)
}

pub type TimerCallback = extern "system" fn(Hwnd, u32, usize, u32);

pub fn set_timer_callback(hwnd: Hwnd, id: usize, interval_ms: u32, callback: TimerCallback) {
    register_timer(hwnd, id, interval_ms, Some(callback));
}

fn register_timer(
    hwnd: Hwnd,
    id: usize,
    interval_ms: u32,
    callback: Option<TimerCallback>,
) -> usize {
    let timer = unsafe { SetTimer(hwnd, id, interval_ms, callback) };
    #[cfg(feature = "test-harness")]
    if timer != 0 {
        TIMER_PROBE.with_borrow_mut(|probe| {
            if let Some(timers) = probe {
                timers.insert((hwnd, if hwnd == 0 { timer } else { id }), interval_ms);
            }
        });
    }
    timer
}

#[cfg(feature = "test-harness")]
type TimerProbe = std::collections::BTreeMap<(Hwnd, usize), u32>;

#[cfg(feature = "test-harness")]
thread_local! {
    static TIMER_PROBE: std::cell::RefCell<Option<TimerProbe>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(feature = "test-harness")]
pub fn begin_timer_probe() {
    TIMER_PROBE.with_borrow_mut(|probe| *probe = Some(TimerProbe::new()));
}

#[cfg(feature = "test-harness")]
pub fn timer_probe_counts() -> (usize, usize) {
    TIMER_PROBE.with_borrow(|probe| {
        probe.as_ref().map_or((0, 0), |timers| {
            (
                timers.len(),
                timers.values().filter(|&&ms| ms < 1_000).count(),
            )
        })
    })
}

#[cfg(feature = "test-harness")]
pub fn finish_timer_probe() {
    TIMER_PROBE.with_borrow_mut(|probe| *probe = None);
}

pub fn popup_menu<'a>(
    hwnd: Hwnd,
    point: Point,
    items: impl IntoIterator<Item = (&'a str, usize)>,
) -> i32 {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return 0;
        }
        for (label, id) in items {
            let text: Vec<u16> = label.encode_utf16().chain([0]).collect();
            AppendMenuW(menu, 0, id, text.as_ptr());
        }
        let selected = TrackPopupMenu(menu, 0x0182, point.x, point.y, 0, hwnd, std::ptr::null());
        DestroyMenu(menu);
        selected
    }
}
pub fn kill_timer(hwnd: Hwnd, id: usize) -> bool {
    let removed = unsafe { KillTimer(hwnd, id) != 0 };
    #[cfg(feature = "test-harness")]
    if removed {
        TIMER_PROBE.with_borrow_mut(|probe| {
            if let Some(timers) = probe {
                timers.remove(&(hwnd, id));
            }
        });
    }
    removed
}
pub fn set_cursor_pos(x: i32, y: i32) -> bool {
    unsafe { SetCursorPos(x, y) != 0 }
}
pub fn mouse_event(flags: u32, dx: i32, dy: i32, data: u32) {
    unsafe { mouse_event_ffi(flags, dx, dy, data, 0) }
}
/// `N.PressKeys`: pulsa las teclas en orden y las suelta al revés.
pub fn press_keys(vks: &[u8]) {
    for &vk in vks {
        unsafe { keybd_event(vk, 0, 0, 0) };
    }
    for &vk in vks.iter().rev() {
        unsafe { keybd_event(vk, 0, 2, 0) };
    }
}

pub fn mask_windows_tap() -> bool {
    let input = |flags| Input {
        kind: 1,
        _pad: 0,
        data: InputData {
            keyboard: KeyboardInput {
                w_vk: 0xE8,
                w_scan: 0,
                dw_flags: flags,
                time: 0,
                _pad: 0,
                dw_extra_info: WIN_TAP_MASK,
            },
        },
    };
    let keys = [input(0), input(2)];
    with_win_tap_mask(|| unsafe {
        SendInput(2, keys.as_ptr(), std::mem::size_of::<Input>() as i32) == 2
    })
}

/// Pulsación completa vía SendInput (KEYEVENTF_SCANCODE=8, KEYUP=2).
pub fn send_key(vk: u16, scan: u16, key_up: bool) -> bool {
    let input = Input {
        kind: 1,
        _pad: 0,
        data: InputData {
            keyboard: KeyboardInput {
                w_vk: vk,
                w_scan: scan,
                dw_flags: (if key_up { 2 } else { 0 }) | 8,
                time: 0,
                _pad: 0,
                dw_extra_info: 0,
            },
        },
    };
    unsafe { SendInput(1, &input, std::mem::size_of::<Input>() as i32) == 1 }
}

pub fn system_parameters_info_bool(action: u32) -> Option<bool> {
    let mut value: i32 = 0;
    let ok = unsafe { SystemParametersInfoW(action, 0, &mut value as *mut i32 as *mut _, 0) };
    if ok != 0 {
        Some(value != 0)
    } else {
        None
    }
}

/// `Ui.ClientAreaAnimation`: si SPI falla se considera activada.
pub fn client_area_animation() -> bool {
    system_parameters_info_bool(0x1042).unwrap_or(true)
}

extern "system" {
    fn LockWorkStation() -> i32;
    fn ExitWindowsEx(flags: u32, reason: u32) -> i32;
    fn SetSuspendState(hibernate: i32, force_critical: i32, wake_disabled: i32) -> i32;
}

/// Acciones de energía del sistema (`PowerActions` del juez):
/// 0 bloquear, 1 suspender, 2 reiniciar, 3 apagar, 4 cerrar sesión.
/// Reiniciar/apagar/cerrar sesión exigen SeShutdownPrivilege.
/// Nunca llamar en pruebas (bloquea/suspende/apaga de verdad).
pub fn power_perform(code: u8) -> bool {
    unsafe {
        match code {
            0 => LockWorkStation() != 0,
            1 => SetSuspendState(0, 0, 0) != 0,
            2 => {
                enable_token_privilege("SeShutdownPrivilege") && ExitWindowsEx(0x0000_0002, 0) != 0
            }
            3 => {
                enable_token_privilege("SeShutdownPrivilege")
                    && ExitWindowsEx(0x0000_0008 | 0x0000_0001, 0) != 0
            }
            4 => enable_token_privilege("SeShutdownPrivilege") && ExitWindowsEx(0, 0) != 0,
            _ => false,
        }
    }
}

/// Habilita un privilegio del token del proceso (p. ej. SeShutdownPrivilege).
pub fn enable_token_privilege(name: &str) -> bool {
    unsafe {
        let mut token: isize = 0;
        if OpenProcessToken(GetCurrentProcess(), 0x0020 | 0x0008, &mut token) == 0 {
            return false;
        }
        let name_w = wide(name);
        let mut luid = Luid { low: 0, high: 0 };
        let ok = LookupPrivilegeValueW(std::ptr::null(), name_w.as_ptr(), &mut luid) != 0 && {
            let privs = TokenPrivileges {
                count: 1,
                _pad: 0,
                privs: [LuidAndAttributes {
                    luid,
                    attributes: 0x2,
                }],
            };
            AdjustTokenPrivileges(
                token,
                0,
                &privs,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) != 0
        };
        CloseHandle(token);
        ok
    }
}

#[repr(C)]
struct ProcessEntry32 {
    dw_size: u32,
    cnt_usage: u32,
    pid: u32,
    _pad: u32,
    heap_id: usize,
    module_id: u32,
    cnt_threads: u32,
    parent_pid: u32,
    pri_class_base: i32,
    flags: u32,
    exe_file: [u16; 260],
}

extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(snapshot: isize, entry: *mut ProcessEntry32) -> i32;
    fn Process32NextW(snapshot: isize, entry: *mut ProcessEntry32) -> i32;
}

/// ¿Hay algún proceso con ese nombre de ejecutable en curso? (indicadores del Dock)
pub fn process_running(exe_name: &str) -> bool {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snapshot == -1 || snapshot == 0 {
            return false;
        }
        let mut entry = ProcessEntry32 {
            dw_size: std::mem::size_of::<ProcessEntry32>() as u32,
            cnt_usage: 0,
            pid: 0,
            _pad: 0,
            heap_id: 0,
            module_id: 0,
            cnt_threads: 0,
            parent_pid: 0,
            pri_class_base: 0,
            flags: 0,
            exe_file: [0; 260],
        };
        let mut found = false;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let name = String::from_utf16_lossy(&entry.exe_file)
                    .trim_end_matches('\0')
                    .to_string();
                if name.eq_ignore_ascii_case(exe_name) {
                    found = true;
                    break;
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        found
    }
}

/// Snapshot de procesos (pid, nombre de ejecutable) vía ToolHelp,
/// como el `Process.GetProcesses()` del juez.
pub fn process_list() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snapshot == -1 || snapshot == 0 {
            return out;
        }
        let mut entry = ProcessEntry32 {
            dw_size: std::mem::size_of::<ProcessEntry32>() as u32,
            cnt_usage: 0,
            pid: 0,
            _pad: 0,
            heap_id: 0,
            module_id: 0,
            cnt_threads: 0,
            parent_pid: 0,
            pri_class_base: 0,
            flags: 0,
            exe_file: [0; 260],
        };
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let name = String::from_utf16_lossy(&entry.exe_file)
                    .trim_end_matches('\0')
                    .to_string();
                out.push((entry.pid, name));
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
    }
    out
}

extern "system" {
    fn GetLogicalDriveStringsW(len: u32, buffer: *mut u16) -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn GetDiskFreeSpaceExW(
        dir: *const u16,
        avail: *mut u64,
        total: *mut u64,
        free: *mut u64,
    ) -> i32;
}

/// `DriveInfo(path).AvailableFreeSpace`; `None` si la ruta no existe.
pub fn disk_free_space(path: &str) -> Option<u64> {
    let name = wide(path);
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut avail, &mut total, &mut free) };
    if ok != 0 {
        Some(avail)
    } else {
        None
    }
}

/// Raíces de unidades fijas/removibles/red listas (equivalente a
/// `DriveInfo.GetDrives()` filtrado del juez): "C:\\", "D:\\"…
pub fn logical_drives() -> Vec<String> {
    let mut buf = vec![0u16; 512];
    let n = unsafe { GetLogicalDriveStringsW(buf.len() as u32, buf.as_mut_ptr()) };
    if n == 0 {
        return Vec::new();
    }
    buf.truncate(n.min(buf.len() as u32) as usize);
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..=buf.len() {
        if i == buf.len() || buf[i] == 0 {
            if i > start {
                let root = String::from_utf16_lossy(&buf[start..i]);
                // 2=removible, 3=fijo, 4=red (DRIVE_* de Windows).
                let ty = unsafe { GetDriveTypeW(buf[start..].as_ptr()) };
                if matches!(ty, 2..=4) {
                    out.push(root);
                }
            }
            start = i + 1;
        }
    }
    out
}

pub fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(0x1000, 0, pid);
        if handle == 0 {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(handle);
        if ok == 0 {
            return None;
        }
        buf.truncate(size as usize);
        Some(String::from_utf16_lossy(&buf))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct FileTime(u32, u32);

#[link(name = "kernel32")]
extern "system" {
    fn GetProcessTimes(
        process: isize,
        created: *mut FileTime,
        exited: *mut FileTime,
        kernel: *mut FileTime,
        user: *mut FileTime,
    ) -> i32;
}

#[cfg(feature = "cpu-diagnostics")]
pub(crate) fn current_process_cpu() -> Option<(u64, u64)> {
    let [mut created, mut exited, mut kernel, mut user] = [FileTime::default(); 4];
    let ok = unsafe { GetProcessTimes(-1, &mut created, &mut exited, &mut kernel, &mut user) };
    let ticks = |time: FileTime| u64::from(time.0) | (u64::from(time.1) << 32);
    (ok != 0).then(|| (ticks(kernel), ticks(user)))
}

/// Marca de inicio de un proceso vivo, sin abrirlo con derechos de escritura.
pub fn live_process_start(pid: u32) -> Option<u64> {
    let handle = unsafe { OpenProcess(0x1000, 0, pid) };
    if handle == 0 {
        return None;
    }
    let [mut created, mut exited, mut kernel, mut user] = [FileTime::default(); 4];
    let ok = unsafe {
        let result = GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user);
        CloseHandle(handle);
        result != 0
    };
    (ok && exited == FileTime::default())
        .then_some(u64::from(created.0) | (u64::from(created.1) << 32))
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ProcessPowerThrottlingState {
    version: u32,
    control_mask: u32,
    state_mask: u32,
}

extern "system" {
    fn SetProcessInformation(
        handle: isize,
        class: i32,
        state: *mut ProcessPowerThrottlingState,
        size: u32,
    ) -> i32;
    fn GetProcessInformation(
        handle: isize,
        class: i32,
        state: *mut ProcessPowerThrottlingState,
        size: u32,
    ) -> i32;
    fn GetPriorityClass(process: isize) -> u32;
    fn SetPriorityClass(process: isize, class: u32) -> i32;
    fn GetThreadPriority(thread: isize) -> i32;
    fn SetThreadPriority(thread: isize, priority: i32) -> i32;
}

pub fn with_lower_thread_priority<T>(work: impl FnOnce() -> T) -> T {
    const CURRENT_THREAD: isize = -2;
    const BELOW_NORMAL: i32 = -1;
    struct Restore(Option<i32>);
    impl Drop for Restore {
        fn drop(&mut self) {
            if let Some(priority) = self.0 {
                unsafe { SetThreadPriority(CURRENT_THREAD, priority) };
            }
        }
    }
    let priority = unsafe { GetThreadPriority(CURRENT_THREAD) };
    let lowered = priority != i32::MAX
        && priority > BELOW_NORMAL
        && unsafe { SetThreadPriority(CURRENT_THREAD, BELOW_NORMAL) != 0 };
    let _restore = Restore(lowered.then_some(priority));
    work()
}

pub struct OwnGameScheduling {
    priority: Option<u32>,
    power: Option<ProcessPowerThrottlingState>,
}

impl OwnGameScheduling {
    pub fn lower() -> Self {
        const OWN_PROCESS: isize = -1;
        const BELOW_NORMAL: u32 = 0x4000;
        const SIZE: u32 = std::mem::size_of::<ProcessPowerThrottlingState>() as u32;
        let mut power = ProcessPowerThrottlingState {
            version: 1,
            control_mask: 0,
            state_mask: 0,
        };
        let priority = unsafe { GetPriorityClass(OWN_PROCESS) };
        let changed = priority != 0
            && priority != 0x40
            && priority != BELOW_NORMAL
            && unsafe { SetPriorityClass(OWN_PROCESS, BELOW_NORMAL) } != 0;
        let previous = if unsafe { GetProcessInformation(OWN_PROCESS, 4, &mut power, SIZE) } != 0 {
            let mut slow = ProcessPowerThrottlingState {
                version: 1,
                control_mask: 1,
                state_mask: 1,
            };
            (unsafe { SetProcessInformation(OWN_PROCESS, 4, &mut slow, SIZE) } != 0)
                .then_some(power)
        } else {
            None
        };
        Self {
            priority: changed.then_some(priority),
            power: previous,
        }
    }
}

impl Drop for OwnGameScheduling {
    fn drop(&mut self) {
        if let Some(priority) = self.priority {
            unsafe { SetPriorityClass(-1, priority) };
        }
        if let Some(mut power) = self.power {
            unsafe {
                SetProcessInformation(-1, 4, &mut power, std::mem::size_of_val(&power) as u32);
            }
        }
    }
}

/// EcoQoS de AppNap (`Saver.cs:32`): clase 4 =
/// ProcessPowerThrottling, bit 0 = PROCESS_POWER_THROTTLING_EXECUTION_SPEED.
pub fn set_process_eco(pid: u32, on: bool) -> bool {
    unsafe {
        let handle = OpenProcess(0x0200 | 0x1000, 0, pid);
        if handle == 0 || handle == -1 {
            return false;
        }
        let mut state = ProcessPowerThrottlingState {
            version: 1,
            control_mask: 1,
            state_mask: if on { 1 } else { 0 },
        };
        let ok = SetProcessInformation(
            handle,
            4,
            &mut state,
            std::mem::size_of::<ProcessPowerThrottlingState>() as u32,
        ) != 0;
        CloseHandle(handle);
        ok
    }
}

pub fn memory_status() -> Option<MemoryStatusEx> {
    let mut status = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
        Some(status)
    } else {
        None
    }
}

/// (idle, kernel, user) en unidades de 100 ns, para % CPU (Saver).
pub fn system_times() -> Option<(u64, u64, u64)> {
    let (mut idle, mut kernel, mut user) = (0u64, 0u64, 0u64);
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0 {
        Some((idle, kernel, user))
    } else {
        None
    }
}

#[repr(C)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

extern "system" {
    fn GetProcessHandleCount(process: isize, count: *mut u32) -> i32;
    fn GetProcessMemoryInfo(process: isize, counters: *mut ProcessMemoryCounters, size: u32)
        -> i32;
}

/// Handles del proceso (para el banco de fugas de 60 ciclos).
pub fn process_handle_count() -> u32 {
    let mut count: u32 = 0;
    unsafe {
        GetProcessHandleCount(GetCurrentProcess(), &mut count);
    }
    count
}

#[cfg(all(feature = "test-harness", target_pointer_width = "64"))]
pub fn own_handle_types() -> Option<std::collections::BTreeMap<String, usize>> {
    #[link(name = "ntdll")]
    extern "system" {
        fn NtQueryInformationProcess(
            process: isize,
            class: u32,
            buffer: *mut u64,
            size: u32,
            used: *mut u32,
        ) -> i32;
        fn NtQueryObject(
            handle: isize,
            class: u32,
            buffer: *mut u64,
            size: u32,
            used: *mut u32,
        ) -> i32;
    }
    let mut entries = vec![0u64; 32768];
    let mut used = 0;
    // ProcessHandleInformation: cabecera de 16 bytes, entradas de 40 en x64.
    if unsafe {
        NtQueryInformationProcess(
            -1,
            51,
            entries.as_mut_ptr(),
            (entries.len() * 8) as u32,
            &mut used,
        )
    } != 0
        || used < 16
    {
        return None;
    }
    let end = usize::try_from(entries[0])
        .ok()?
        .checked_mul(5)?
        .checked_add(2)?;
    let mut histogram = std::collections::BTreeMap::new();
    let mut names = std::collections::HashMap::new();
    for entry in entries.get(2..end)?.as_chunks::<5>().0 {
        let index = entry[3] >> 32;
        let name = names.entry(index).or_insert_with(|| {
            let mut buffer = [0u64; 512];
            if unsafe { NtQueryObject(entry[0] as isize, 2, buffer.as_mut_ptr(), 4096, &mut used) }
                == 0
            {
                let bytes = (buffer[0] & 0xffff) as usize;
                let address = buffer[1] as usize;
                let start = buffer.as_ptr() as usize;
                if let Some(offset) = address.checked_sub(start) {
                    if bytes > 0
                        && bytes.is_multiple_of(2)
                        && offset.is_multiple_of(2)
                        && offset <= 4096
                        && bytes <= 4096 - offset
                    {
                        let text = unsafe {
                            std::slice::from_raw_parts(
                                buffer.as_ptr().cast::<u16>().add(offset / 2),
                                bytes / 2,
                            )
                        };
                        return String::from_utf16_lossy(text);
                    }
                }
            }
            format!("Tipo{index}")
        });
        *histogram.entry(name.clone()).or_default() += 1;
    }
    Some(histogram)
}

#[cfg(feature = "test-harness")]
pub fn process_gdi_count() -> u32 {
    process_gui_count(0)
}

#[cfg(feature = "test-harness")]
pub fn process_user_count() -> u32 {
    process_gui_count(1)
}

#[cfg(feature = "test-harness")]
fn process_gui_count(flags: u32) -> u32 {
    extern "system" {
        fn GetGuiResources(process: isize, flags: u32) -> u32;
    }
    unsafe { GetGuiResources(GetCurrentProcess(), flags) }
}

/// Memoria privada (PagefileUsage) en bytes, como `PrivateMemorySize64`.
pub fn process_private_bytes() -> u64 {
    let mut counters = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
    };
    let ok = unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut counters,
            std::mem::size_of::<ProcessMemoryCounters>() as u32,
        )
    };
    if ok != 0 {
        counters.pagefile_usage as u64
    } else {
        0
    }
}

/// `N.SetProcessWorkingSetSize(-1,-1)`: recorta el working set (TrimMemory).
pub fn trim_working_set() {
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), -1, -1);
    }
}

/// AttachConsole(ATTACH_PARENT_PROCESS) para el subsistema windows.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(time: *mut SystemTime);
    fn GetSystemTime(time: *mut SystemTime);
    fn GetTimeFormatEx(
        locale: *const u16,
        flags: u32,
        time: *const SystemTime,
        format: *const u16,
        text: *mut u16,
        capacity: i32,
    ) -> i32;
    fn GetDateFormatEx(
        locale: *const u16,
        flags: u32,
        time: *const SystemTime,
        format: *const u16,
        text: *mut u16,
        capacity: i32,
        calendar: *const u16,
    ) -> i32;
    fn GetUserDefaultUILanguage() -> u16;
    fn LCIDToLocaleName(lcid: u32, locale: *mut u16, capacity: i32, flags: u32) -> i32;
    fn GetLocaleInfoEx(locale: *const u16, kind: u32, value: *mut u16, capacity: i32) -> i32;
    fn GetCalendarInfoEx(
        locale: *const u16,
        calendar: u32,
        reserved: *const u16,
        kind: u32,
        value: *mut u16,
        capacity: i32,
        number: *mut u32,
    ) -> i32;
}

impl SystemTime {
    pub fn now() -> Self {
        let mut time = Self::default();
        unsafe { GetLocalTime(&mut time) };
        time
    }

    pub fn date(self, format: &str) -> Option<String> {
        let format = wide(format);
        let mut text = [0; 128];
        let len = unsafe {
            GetDateFormatEx(
                std::ptr::null(),
                0,
                &self,
                format.as_ptr(),
                text.as_mut_ptr(),
                text.len() as i32,
                std::ptr::null(),
            )
        };
        (len > 1).then(|| String::from_utf16_lossy(&text[..len as usize - 1]))
    }

    pub fn format_time(self, format: &str) -> Option<String> {
        let format = wide(format);
        let mut text = [0; 64];
        let len = unsafe {
            GetTimeFormatEx(
                std::ptr::null(),
                0,
                &self,
                format.as_ptr(),
                text.as_mut_ptr(),
                text.len() as i32,
            )
        };
        (len > 1).then(|| String::from_utf16_lossy(&text[..len as usize - 1]))
    }
}

pub struct CalendarLocale {
    name: [u16; 85],
    pub first_day: u16,
}

impl CalendarLocale {
    pub fn windows() -> Self {
        let mut name = [0; 85];
        let mut first_day = 0u32;
        unsafe {
            LCIDToLocaleName(
                u32::from(GetUserDefaultUILanguage()),
                name.as_mut_ptr(),
                name.len() as i32,
                0,
            );
            // LOCALE_IFIRSTDAYOFWEEK | LOCALE_RETURN_NUMBER, 0 = lunes.
            GetLocaleInfoEx(
                std::ptr::null(),
                0x2000_100C,
                (&mut first_day as *mut u32).cast(),
                2,
            );
        }
        Self {
            name,
            first_day: (first_day % 7) as u16,
        }
    }

    pub fn name(&self, kind: u32) -> Option<String> {
        let locale = if self.name[0] == 0 {
            std::ptr::null()
        } else {
            self.name.as_ptr()
        };
        let mut name = [0; 85];
        let len = unsafe {
            GetCalendarInfoEx(
                locale,
                1,
                std::ptr::null(),
                kind,
                name.as_mut_ptr(),
                name.len() as i32,
                std::ptr::null_mut(),
            )
        };
        (len > 1).then(|| String::from_utf16_lossy(&name[..len as usize - 1]))
    }
}

/// (año, mes, día, día_semana(0=domingo), hora, minuto, segundo) locales.
pub fn local_time() -> (u16, u16, u16, u16, u16, u16, u16) {
    let t = SystemTime::now();
    (
        t.year,
        t.month,
        t.day,
        t.day_of_week,
        t.hour,
        t.minute,
        t.second,
    )
}

/// Como `local_time` pero en UTC.
pub fn system_time_utc() -> (u16, u16, u16, u16, u16, u16, u16) {
    let mut t = SystemTime::default();
    unsafe { GetSystemTime(&mut t) };
    (
        t.year,
        t.month,
        t.day,
        t.day_of_week,
        t.hour,
        t.minute,
        t.second,
    )
}

pub fn attach_parent_console() -> bool {
    unsafe { AttachConsole(u32::MAX) != 0 }
}

/// Escribe una línea en la consola del padre (CONOUT$ o stdout si hay).
pub fn console_println(text: &str) {
    unsafe {
        let name = wide("CONOUT$");
        let console = CreateFileW(name.as_ptr(), 0x4000, 0x3, std::ptr::null(), 3, 0x80, 0);
        let owns_handle = console != -1 && console != 0;
        let handle = if owns_handle {
            console
        } else {
            GetStdHandle(u32::MAX.wrapping_sub(10)) // STD_OUTPUT_HANDLE (-11)
        };
        if handle == -1 || handle == 0 {
            return;
        }
        let mut line = text.replace("\r\n", "\n").replace('\n', "\r\n");
        if !line.ends_with("\r\n") {
            line.push_str("\r\n");
        }
        let units: Vec<u16> = line.encode_utf16().collect();
        let mut written: u32 = 0;
        if WriteConsoleW(
            handle,
            units.as_ptr(),
            units.len() as u32,
            &mut written,
            std::ptr::null_mut(),
        ) == 0
        {
            // Salida redirigida (pipe/archivo): WriteConsoleW no aplica.
            WriteFile(
                handle,
                line.as_ptr(),
                line.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            );
        }
        if owns_handle {
            CloseHandle(handle);
        }
    }
}

// ---------- Hilos con bucle de mensajes (hooks) ----------

type KeyHandler = Box<dyn FnMut(i32, u32, u32, bool) -> bool>;
type EventHandler = Box<dyn FnMut(u32, Hwnd)>;

type MouseHandler = Box<dyn FnMut(i32, u32, i32, i32) -> bool>;
const WIN_TAP_MASK: usize = 0x4d44_00e8;

thread_local! {
    static KEY_HANDLER: RefCell<Option<KeyHandler>> = const { RefCell::new(None) };
    static EVENT_HANDLER: RefCell<Option<EventHandler>> = const { RefCell::new(None) };
    static MOUSE_HANDLER: RefCell<Option<MouseHandler>> = const { RefCell::new(None) };
    static MASKING_WIN_TAP: Cell<bool> = const { Cell::new(false) };
    #[cfg(feature = "test-harness")]
    static WIN_HOOK_TIMES: RefCell<Option<Vec<u128>>> = const { RefCell::new(None) };
}

fn with_win_tap_mask(send: impl FnOnce() -> bool) -> bool {
    MASKING_WIN_TAP.with(|active| {
        if active.replace(true) {
            return false;
        }
        let sent = send();
        active.set(false);
        sent
    })
}

unsafe extern "system" fn keyboard_hook_proc(code: i32, w: usize, l: isize) -> isize {
    if code != 0 || l == 0 {
        return CallNextHookEx(0, code, w, l);
    }
    // KBDLLHOOKSTRUCT: vkCode u32, scanCode u32, flags u32, time u32, extra.
    let vk = unsafe { *(l as *const u32) } as i32;
    let injected = unsafe { *((l as *const u32).add(2)) } & 0x10 != 0;
    #[cfg(feature = "test-harness")]
    let marked = injected
        && matches!(vk, 0x5B | 0x5C | 0x20)
        && unsafe { ((l as *const u8).add(16) as *const usize).read_unaligned() } == 0x4D44_2301;
    #[cfg(feature = "test-harness")]
    let started = (marked && matches!(vk, 0x5B | 0x5C)).then(std::time::Instant::now);
    #[cfg(feature = "test-harness")]
    let injected =
        injected && !(marked && std::env::var_os("MACDOCK_TEST_ACCEPT_INJECTED_WIN").is_some());
    let time = unsafe { *((l as *const u8).add(12) as *const u32) };
    if injected && vk == 0xE8 {
        let extra = unsafe { ((l as *const u8).add(16) as *const usize).read_unaligned() };
        if extra == WIN_TAP_MASK || MASKING_WIN_TAP.with(Cell::get) {
            return CallNextHookEx(0, code, w, l);
        }
    }
    let handled = KEY_HANDLER.with(|slot| {
        slot.try_borrow_mut().ok().is_some_and(|mut handler| {
            handler
                .as_mut()
                .is_some_and(|f| f(vk, w as u32, time, injected))
        })
    });
    #[cfg(feature = "test-harness")]
    if let Some(started) = started {
        let duration = started.elapsed().as_nanos();
        WIN_HOOK_TIMES.with_borrow_mut(|times| {
            if let Some(times) = times
                .as_mut()
                .filter(|times| times.len() < times.capacity())
            {
                times.push(duration);
            }
        });
    }
    if handled {
        1
    } else {
        CallNextHookEx(0, code, w, l)
    }
}
// HC_ACTION trae un MSLLHOOKSTRUCT válido durante la llamada.
unsafe extern "system" fn mouse_hook_proc(code: i32, w: usize, l: isize) -> isize {
    if code != 0 || l == 0 {
        return CallNextHookEx(0, code, w, l);
    }
    let x = unsafe { *(l as *const i32) };
    let y = unsafe { *((l as *const u8).add(4) as *const i32) };
    let handled = MOUSE_HANDLER.with(|slot| {
        slot.try_borrow_mut()
            .ok()
            .is_some_and(|mut handler| handler.as_mut().is_some_and(|f| f(code, w as u32, x, y)))
    });
    if handled {
        1
    } else {
        CallNextHookEx(0, code, w, l)
    }
}
unsafe extern "system" fn win_event_proc(
    _hook: isize,
    event: u32,
    hwnd: Hwnd,
    object_id: i32,
    child_id: i32,
    _thread: u32,
    _time: u32,
) {
    if object_id == 0 && child_id == 0 && hwnd != 0 {
        EVENT_HANDLER.with(|slot| {
            if let Ok(mut handler) = slot.try_borrow_mut() {
                if let Some(f) = handler.as_mut() {
                    f(event, hwnd);
                }
            }
        });
    }
}
struct MessageThread {
    quit: mpsc::Sender<()>,
    join: Option<std::thread::JoinHandle<()>>,
}
impl MessageThread {
    fn spawn<F>(install: F) -> MessageThread
    where
        F: FnOnce() + Send + 'static,
    {
        let (quit_tx, quit_rx) = mpsc::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::channel::<u32>();
        let join = std::thread::spawn(move || {
            describe_current_worker("macdock-win-event");
            let _ = ready_tx.send(unsafe { GetCurrentThreadId() });
            install();
        });
        let thread_id = ready_rx.recv().unwrap_or(0);
        // El watchdog posee el receptor: al recibir la señal de Drop
        // despierta al hilo con WM_QUIT para que GetMessageW retorne.
        std::thread::spawn(move || {
            describe_current_worker("macdock-win-event-stop");
            let _ = quit_rx.recv();
            if thread_id != 0 {
                unsafe { PostThreadMessageW(thread_id, WM_QUIT, 0, 0) };
            }
        });
        MessageThread {
            quit: quit_tx,
            join: Some(join),
        }
    }
}
impl Drop for MessageThread {
    fn drop(&mut self) {
        let _ = self.quit.send(());
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}
fn pump_until_quit() {
    let mut msg = Msg::default();
    loop {
        let r = unsafe { GetMessageW(&mut msg, 0, 0, 0) };
        if r <= 0 {
            break;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if msg.message == WM_QUIT {
            break;
        }
    }
}

/// `WH_KEYBOARD_LL` en su propio hilo (Dock instala el suyo con más lógica;
/// este es el acceso genérico). El handler devuelve true para tragar la tecla.
pub struct KeyboardHook {
    _thread: MessageThread,
}

impl KeyboardHook {
    pub fn install<F>(handler: F) -> Option<KeyboardHook>
    where
        F: FnMut(i32, u32, u32, bool) -> bool + Send + 'static,
    {
        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let thread = MessageThread::spawn(move || {
            #[cfg(feature = "test-harness")]
            let timing_path = std::env::var_os("MACDOCK_TEST_WIN_HOOK_CSV");
            #[cfg(feature = "test-harness")]
            if timing_path.is_some() {
                WIN_HOOK_TIMES.with_borrow_mut(|times| *times = Some(Vec::with_capacity(128)));
            }
            KEY_HANDLER.with(|h| *h.borrow_mut() = Some(Box::new(handler)));
            let module = unsafe { GetModuleHandleW(std::ptr::null()) };
            let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, keyboard_hook_proc, module, 0) };
            let _ = ready_tx.send(hook != 0);
            if hook != 0 {
                pump_until_quit();
                unsafe { UnhookWindowsHookEx(hook) };
            }
            KEY_HANDLER.with(|h| *h.borrow_mut() = None);
            #[cfg(feature = "test-harness")]
            if let Some(path) = timing_path {
                use std::fmt::Write as _;
                let times = WIN_HOOK_TIMES
                    .with_borrow_mut(Option::take)
                    .unwrap_or_default();
                let mut csv = String::from("ns\n");
                for time in times {
                    let _ = writeln!(csv, "{time}");
                }
                let _ = std::fs::write(path, csv);
            }
        });
        if ready_rx.recv().unwrap_or(false) {
            Some(KeyboardHook { _thread: thread })
        } else {
            None
        }
    }
}

/// `WH_MOUSE_LL` en su propio hilo (espejo de `KeyboardHook`).
/// El handler devuelve true para tragar el evento de ratón.
pub struct MouseHook {
    _thread: MessageThread,
}

impl MouseHook {
    pub fn install<F>(handler: F) -> Option<MouseHook>
    where
        F: FnMut(i32, u32, i32, i32) -> bool + Send + 'static,
    {
        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let thread = MessageThread::spawn(move || {
            MOUSE_HANDLER.with(|h| *h.borrow_mut() = Some(Box::new(handler)));
            let module = unsafe { GetModuleHandleW(std::ptr::null()) };
            let hook = unsafe { SetWindowsHookExW(WH_MOUSE_LL, mouse_hook_proc, module, 0) };
            let _ = ready_tx.send(hook != 0);
            if hook != 0 {
                pump_until_quit();
                unsafe { UnhookWindowsHookEx(hook) };
            }
            MOUSE_HANDLER.with(|h| *h.borrow_mut() = None);
        });
        if ready_rx.recv().unwrap_or(false) {
            Some(MouseHook { _thread: thread })
        } else {
            None
        }
    }
}

/// Vista del escritorio (`DesktopView` del juez): Progman o el primer
/// WorkerW con SHELLDLL_DefView. 0 si no aparece.
pub fn desktop_view() -> Hwnd {
    let progman = crate::find_window(Some("Progman"), None).unwrap_or(0);
    let dv = find_window_ex(progman, 0, Some("SHELLDLL_DefView"), None);
    if dv != 0 {
        return dv;
    }
    let mut w = 0;
    while {
        w = find_window_ex(0, w, Some("WorkerW"), None);
        w != 0
    } {
        let dv = find_window_ex(w, 0, Some("SHELLDLL_DefView"), None);
        if dv != 0 {
            return dv;
        }
    }
    0
}

/// Iconos del escritorio visibles (`DesktopIcons.Visible` del juez).
pub fn desktop_icons_visible() -> bool {
    let dv = desktop_view();
    if dv == 0 {
        return true;
    }
    let lv = find_window_ex(dv, 0, Some("SysListView32"), None);
    lv == 0 || is_window_visible(lv)
}

/// Alterna los iconos del escritorio (WM_COMMAND 0x7402, como el juez).
pub fn toggle_desktop_icons() {
    let dv = desktop_view();
    if dv != 0 {
        send_message(dv, 0x0111, 0x7402, 0);
    }
}

/// Envía un comando WM_COMMAND a la vista del escritorio
/// (Ordenar por 0x7602.., Actualizar 0x7103 del juez).
pub fn send_desktop_command(cmd: usize) -> bool {
    let dv = desktop_view();
    if dv == 0 {
        return false;
    }
    send_message(dv, 0x0111, cmd, 0);
    true
}

/// ¿El punto cae sobre el escritorio (`IsDesktopAt` del juez)?
pub fn is_desktop_at(x: i32, y: i32) -> bool {
    let h = window_from_point(Point { x, y });
    if h == 0 {
        return false;
    }
    let root = get_ancestor(h, 2);
    let rc = class_name(root);
    let hc = class_name(h);
    (rc == "Progman" || rc == "WorkerW")
        && matches!(
            hc.as_str(),
            "SHELLDLL_DefView" | "SysListView32" | "WorkerW" | "Progman"
        )
}

extern "system" {
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

/// MessageBox de error sin dueño (p. ej. el proceso elevado de iconos).
pub fn message_box_error(text: &str, title: &str) {
    let t = wide(text);
    let c = wide(title);
    unsafe { MessageBoxW(0, t.as_ptr(), c.as_ptr(), 0x10) };
}

/// Aviso modal (MB_OK | MB_ICONWARNING).
pub fn message_box_warning(text: &str, title: &str) {
    let t = wide(text);
    let c = wide(title);
    unsafe { MessageBoxW(0, t.as_ptr(), c.as_ptr(), 0x30) };
}

/// Confirmación Sí/No con No por defecto (MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2).
pub fn message_box_yes_no(text: &str, title: &str) -> bool {
    let t = wide(text);
    let c = wide(title);
    unsafe { MessageBoxW(0, t.as_ptr(), c.as_ptr(), 0x4 | 0x20 | 0x100) == 6 }
}

/// `WinWatch`: un hook de eventos (sistema 0x03-0x17 y objeto 0x8000-0x8003)
/// en hilo propio; el handler solo recibe eventos con obj/child == 0.
pub struct WinWatch {
    _thread: MessageThread,
}

impl WinWatch {
    pub fn start<F>(handler: F) -> Option<WinWatch>
    where
        F: FnMut(u32, Hwnd) + Send + 'static,
    {
        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let thread = MessageThread::spawn(move || {
            EVENT_HANDLER.with(|h| *h.borrow_mut() = Some(Box::new(handler)));
            let sys = unsafe {
                SetWinEventHook(
                    0x0003,
                    0x0017,
                    0,
                    win_event_proc as *const std::ffi::c_void,
                    0,
                    0,
                    0,
                )
            };
            let obj = unsafe {
                SetWinEventHook(
                    0x8000,
                    0x8003,
                    0,
                    win_event_proc as *const std::ffi::c_void,
                    0,
                    0,
                    0,
                )
            };
            let _ = ready_tx.send(sys != 0 || obj != 0);
            pump_until_quit();
            if sys != 0 {
                unsafe { UnhookWinEvent(sys) };
            }
            if obj != 0 {
                unsafe { UnhookWinEvent(obj) };
            }
            EVENT_HANDLER.with(|h| *h.borrow_mut() = None);
        });
        if ready_rx.recv().unwrap_or(false) {
            Some(WinWatch { _thread: thread })
        } else {
            None
        }
    }
}

/// Hook de eventos WinEvent en cola, instalado en el hilo que lo llama
/// (el bombeo de mensajes del Dock entrega los eventos de forma implícita).
pub fn set_win_event_queue_hook(min_event: u32, max_event: u32) -> isize {
    unsafe {
        SetWinEventHook(
            min_event,
            max_event,
            0,
            queued_win_event_proc as *const std::ffi::c_void,
            0,
            0,
            0,
        )
    }
}

pub fn unhook_win_event(hook: isize) {
    if hook != 0 {
        unsafe {
            UnhookWinEvent(hook);
        }
    }
}

static QUEUED_EVENTS: std::sync::Mutex<Vec<(u32, Hwnd)>> = std::sync::Mutex::new(Vec::new());

unsafe extern "system" fn queued_win_event_proc(
    _hook: isize,
    event: u32,
    hwnd: Hwnd,
    object_id: i32,
    child_id: i32,
    _thread: u32,
    _time: u32,
) {
    if matches!(event, 0x0003 | 0x0016 | 0x0017 | 0x8000..=0x8003)
        && object_id == 0
        && child_id == 0
        && hwnd != 0
    {
        if let Ok(mut queue) = QUEUED_EVENTS.lock() {
            if queue.len() < 256 {
                queue.push((event, hwnd));
            }
        }
    }
}

/// Vacía la cola de eventos del hook de cola.
pub fn drain_win_events() -> Vec<(u32, Hwnd)> {
    match QUEUED_EVENTS.lock() {
        Ok(mut queue) => std::mem::take(&mut *queue),
        Err(_) => Vec::new(),
    }
}

// --- Teclado: distribuciones instaladas y del hilo en primer plano (B1) ---
extern "system" {
    fn GetKeyboardLayout(id_thread: u32) -> isize;
    fn GetKeyboardLayoutList(n_buff: i32, list: *mut isize) -> i32;
}

pub fn window_thread_id(hwnd: Hwnd) -> u32 {
    unsafe { GetWindowThreadProcessId(hwnd, std::ptr::null_mut()) }
}

pub fn thread_keyboard_layout(thread_id: u32) -> isize {
    unsafe { GetKeyboardLayout(thread_id) }
}

pub fn keyboard_layout_list() -> Vec<isize> {
    let mut out = Vec::new();
    let mut probe = 0isize;
    let n = unsafe { GetKeyboardLayoutList(0, &mut probe) };
    if n <= 0 {
        return out;
    }
    let mut list = vec![0isize; n as usize];
    let got = unsafe { GetKeyboardLayoutList(n, list.as_mut_ptr()) };
    if got > 0 {
        list.truncate(got as usize);
        out = list;
    }
    out
}

pub fn locale_abbrev(locale: &str) -> String {
    locale
        .split('-')
        .next()
        .unwrap_or(locale)
        .trim()
        .to_uppercase()
}

/// Abreviatura del idioma de una distribuci??n (p. ej. 0x0C0A -> "ES").
pub fn keyboard_layout_abbrev(hkl: isize) -> String {
    let langid = (hkl as usize & 0xFFFF) as u32;
    let mut buf = [0u16; 85];
    let len = unsafe { LCIDToLocaleName(langid, buf.as_mut_ptr(), buf.len() as i32, 0) };
    if len <= 1 {
        return "?".to_string();
    }
    let name = String::from_utf16_lossy(&buf[..len as usize - 1]);
    locale_abbrev(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "test-harness")]
    fn check_hook_reentry(name: &str, calls: &Cell<usize>, mut invoke: impl FnMut()) {
        let mut timing = [0; 300];
        for (round, sample) in timing.iter_mut().enumerate() {
            let start = std::time::Instant::now();
            invoke();
            *sample = start.elapsed().as_nanos();
            assert_eq!(calls.get(), round + 1);
        }
        timing.sort_unstable();
        println!(
            "{name}: 300 reentradas; p95={} ns; máximo={} ns",
            timing[284], timing[299]
        );
    }

    #[cfg(feature = "test-harness")]
    #[test]
    fn keyboard_hook_proc_skips_300_synchronous_reentries() {
        let keys = std::rc::Rc::new(Cell::new(0));
        let count = keys.clone();
        KEY_HANDLER.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move |_, _, _, _| {
                count.set(count.get() + 1);
                let mask = [0xE8u32, 0, 0x10, 0, 0, 0];
                let mask_event = mask.as_ptr() as isize;
                with_win_tap_mask(|| {
                    unsafe { keyboard_hook_proc(0, 0x0100, mask_event) };
                    unsafe { keyboard_hook_proc(0, 0x0101, mask_event) };
                    true
                });
                let reentry = [0x20u32, 0, 0, 0, 0, 0];
                unsafe { keyboard_hook_proc(0, 0x0100, reentry.as_ptr() as isize) };
                true
            }));
        });
        let key = [0x5Bu32, 0, 0, 0, 0, 0];
        check_hook_reentry("keyboard_hook_proc", &keys, || {
            assert_eq!(
                unsafe { keyboard_hook_proc(0, 0x0101, key.as_ptr() as isize) },
                1
            );
        });
        KEY_HANDLER.with(|slot| *slot.borrow_mut() = None);
    }

    #[cfg(feature = "test-harness")]
    #[test]
    fn mouse_hook_proc_skips_300_synchronous_reentries() {
        let mouse = std::rc::Rc::new(Cell::new(0));
        let count = mouse.clone();
        MOUSE_HANDLER.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move |_, _, _, _| {
                count.set(count.get() + 1);
                let point = [0i32; 2];
                unsafe { mouse_hook_proc(0, 0x0201, point.as_ptr() as isize) };
                true
            }));
        });
        let point = [0i32; 2];
        check_hook_reentry("mouse_hook_proc", &mouse, || {
            assert_eq!(
                unsafe { mouse_hook_proc(0, 0x0201, point.as_ptr() as isize) },
                1
            );
        });
        MOUSE_HANDLER.with(|slot| *slot.borrow_mut() = None);
    }

    #[cfg(feature = "test-harness")]
    #[test]
    fn win_event_proc_skips_300_synchronous_reentries() {
        let events = std::rc::Rc::new(Cell::new(0));
        let count = events.clone();
        EVENT_HANDLER.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move |event, hwnd| {
                count.set(count.get() + 1);
                unsafe { win_event_proc(0, event, hwnd, 0, 0, 0, 0) };
            }));
        });

        check_hook_reentry("win_event_proc", &events, || {
            unsafe { win_event_proc(0, 3, 1, 0, 0, 0, 0) };
        });
        EVENT_HANDLER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn input_sizes() {
        // sizeof(INPUT) en x64 debe ser 40 para SendInput.
        assert_eq!(std::mem::size_of::<Input>(), 40);
        assert_eq!(std::mem::size_of::<MemoryStatusEx>(), 64);
    }

    #[test]
    fn foreground_query_works() {
        let _ = foreground_window();
        let _ = memory_status();
        let _ = client_area_animation();
    }
}
