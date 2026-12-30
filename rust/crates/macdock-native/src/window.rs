//! Ventanas propias: clases registradas con WndProc trampolín que
//! despacha a una clausura guardada en GWLP_USERDATA, creación de
//! ventanas en capa (WS_EX_LAYERED) y bombeo de mensajes. Es la base
//! de Spotlight/QuickLook/Dock en las siguientes olas, sin `unsafe`
//! fuera de este crate.

use crate::{wide, Hwnd, LayeredSurface};
use std::sync::atomic::{AtomicU32, Ordering};

pub type WindowHandler = Box<dyn FnMut(Hwnd, u32, usize, isize) -> Option<isize>>;

struct WindowDispatch {
    handler: std::cell::RefCell<WindowHandler>,
    deferred: std::cell::RefCell<Vec<(u32, usize, isize)>>,
}

pub const WM_CLOSE: u32 = 0x0010;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_NCDESTROY: u32 = 0x0082;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_KEYDOWN: u32 = 0x0100;
const WM_QUIT: u32 = 0x0012;
const GWLP_USERDATA: i32 = -21;

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const SW_SHOWNOACTIVATE: i32 = 4;
const PM_REMOVE: u32 = 1;

#[repr(C)]
struct WndClassW {
    style: u32,
    proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    instance: isize,
    icon: isize,
    cursor: isize,
    background: isize,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: crate::Point,
}

extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn UnregisterClassW(class: *const u16, instance: isize) -> i32;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: isize,
        instance: isize,
        param: *const std::ffi::c_void,
    ) -> Hwnd;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(
        msg: *mut Msg,
        hwnd: Hwnd,
        min_filter: u32,
        max_filter: u32,
        remove: u32,
    ) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn SetWindowRgn(hwnd: Hwnd, region: isize, redraw: i32) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min_filter: u32, max_filter: u32) -> i32;
    fn GetCurrentThreadId() -> u32;
    fn PostThreadMessageW(thread_id: u32, msg: u32, w: usize, l: isize) -> i32;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn SetActiveWindow(hwnd: Hwnd) -> Hwnd;
    fn SetFocus(hwnd: Hwnd) -> Hwnd;
    fn AllowSetForegroundWindow(process_id: u32) -> i32;
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(hwnd: Hwnd, process_id: *mut u32) -> u32;
    fn AttachThreadInput(thread_id: u32, attach_to: u32, attach: i32) -> i32;
    fn DragAcceptFiles(hwnd: Hwnd, accept: i32) -> i32;
    fn ChangeWindowMessageFilterEx(
        hwnd: Hwnd,
        message: u32,
        action: u32,
        params: *mut std::ffi::c_void,
    ) -> i32;
}

/// WM_DROPFILES (shell32): soltada de archivos sobre la ventana.
pub const WM_DROPFILES: u32 = 0x0233;

pub fn paint_now(hwnd: Hwnd) {
    unsafe { UpdateWindow(hwnd) };
}

pub fn round_window(hwnd: Hwnd, width: i32, height: i32, diameter: i32) -> bool {
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRoundRectRgn(
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
            w: i32,
            h: i32,
        ) -> isize;
    }
    let region = unsafe { CreateRoundRectRgn(0, 0, width, height, diameter, diameter) };
    if region == 0 {
        return false;
    }
    // Windows owns the region only after SetWindowRgn succeeds.
    if unsafe { SetWindowRgn(hwnd, region, 0) } == 0 {
        crate::delete_object(region);
        return false;
    }
    true
}

/// Activa una ventana propia (Finder/QuickLook): quita el
/// WS_EX_NOACTIVATE con el que nacen todas las ventanas en capa,
/// la muestra y la trae al frente con el foco de teclado. Pensado
/// para llamarse tras un gesto del usuario (el foreground lock lo
/// permite entonces).
pub fn activate_window(hwnd: Hwnd) {
    const GWL_EXSTYLE: i32 = -20;
    const SW_SHOW: i32 = 5;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if ex & WS_EX_NOACTIVATE != 0 {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, (ex & !WS_EX_NOACTIVATE) as isize);
            SetWindowPos(
                hwnd,
                0,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
        ShowWindow(hwnd, SW_SHOW);
        // ASFW_ANY (0xFFFF_FFFF): gesto del usuario en este proceso.
        AllowSetForegroundWindow(u32::MAX);
        // El proceso puede estar en segundo plano (abrir Spotlight
        // por mensaje): unir temporalmente nuestra cola de entrada
        // a la del hilo en primer plano para poder activar/focalizar
        // (truco clásico; sin él SetForegroundWindow falla en silencio).
        let fg = GetForegroundWindow();
        let fg_thread = if fg != 0 {
            GetWindowThreadProcessId(fg, std::ptr::null_mut())
        } else {
            0
        };
        let my_thread = GetCurrentThreadId();
        #[cfg(feature = "test-harness")]
        let force_attach = std::env::var_os("MACDOCK_TEST_NO_ATTACH").is_none();
        #[cfg(not(feature = "test-harness"))]
        let force_attach = true;
        let attached = fg_thread != 0
            && fg_thread != my_thread
            && force_attach
            && AttachThreadInput(my_thread, fg_thread, 1) != 0;
        SetForegroundWindow(hwnd);
        SetActiveWindow(hwnd);
        SetFocus(hwnd);
        if attached {
            AttachThreadInput(my_thread, fg_thread, 0);
        }
    }
}

/// Acepta soltadas de archivos (WM_DROPFILES) en esta ventana y
/// levanta el filtro UIPI para el mensaje.
pub fn accept_dropped_files(hwnd: Hwnd, allow_lower_integrity: bool) {
    const MSGFLT_ALLOW: u32 = 1;
    unsafe {
        DragAcceptFiles(hwnd, 1);
        if allow_lower_integrity {
            ChangeWindowMessageFilterEx(hwnd, WM_DROPFILES, MSGFLT_ALLOW, std::ptr::null_mut());
        }
    }
}

pub fn drop_client_point(drop: usize) -> Option<crate::Point> {
    extern "system" {
        fn DragQueryPoint(drop: isize, point: *mut crate::Point) -> i32;
    }
    let mut point = crate::Point { x: 0, y: 0 };
    (unsafe { DragQueryPoint(drop as isize, &mut point) } != 0).then_some(point)
}

/// Lee y libera el HDROP entregado por WM_DROPFILES.
pub fn take_drop_files(drop: usize) -> Vec<String> {
    extern "system" {
        fn DragQueryFileW(drop: isize, index: u32, buffer: *mut u16, chars: u32) -> u32;
        fn DragFinish(drop: isize);
    }
    struct DropHandle(isize);
    impl Drop for DropHandle {
        fn drop(&mut self) {
            unsafe { DragFinish(self.0) };
        }
    }
    let handle = DropHandle(drop as isize);
    let count = unsafe { DragQueryFileW(handle.0, u32::MAX, std::ptr::null_mut(), 0) };
    let mut paths = Vec::new();
    for index in 0..count {
        let Some(capacity) =
            (unsafe { DragQueryFileW(handle.0, index, std::ptr::null_mut(), 0) }).checked_add(1)
        else {
            continue;
        };
        if capacity <= 1 {
            continue;
        }
        let mut buffer = vec![0u16; capacity as usize];
        let written = unsafe { DragQueryFileW(handle.0, index, buffer.as_mut_ptr(), capacity) };
        if written > 0 && written < capacity {
            paths.push(String::from_utf16_lossy(&buffer[..written as usize]));
        }
    }
    paths
}

/// Estado de la tecla según el mensaje que está procesando el hilo.
pub fn message_key_down(vk: i32) -> bool {
    extern "system" {
        fn GetKeyState(vk: i32) -> i16;
    }
    unsafe { GetKeyState(vk) < 0 }
}

/// Solicita `WM_MOUSELEAVE` para la ventana del hilo llamante.
pub fn track_mouse_leave(hwnd: Hwnd) -> bool {
    #[repr(C)]
    struct TrackMouseEventData {
        size: u32,
        flags: u32,
        hwnd: Hwnd,
        hover_time: u32,
    }
    extern "system" {
        fn TrackMouseEvent(data: *mut TrackMouseEventData) -> i32;
    }
    let mut data = TrackMouseEventData {
        size: std::mem::size_of::<TrackMouseEventData>() as u32,
        flags: 0x0002,
        hwnd,
        hover_time: 0,
    };
    // Windows recibe una estructura del tamaño declarado, válida durante la llamada.
    unsafe { TrackMouseEvent(&mut data) != 0 }
}

extern "system" {
    fn MsgWaitForMultipleObjectsEx(
        count: u32,
        handles: *const isize,
        timeout_ms: u32,
        wake_mask: u32,
        flags: u32,
    ) -> u32;
}

/// Espera mensajes (QS_ALLINPUT) con timeout; None = infinito. 0 = hay mensajes.
pub fn wait_for_message(timeout_ms: Option<u32>) -> bool {
    // WAIT_OBJECT_0 = 0; WAIT_TIMEOUT = 0x102. Con timeout infinito si no hay
    // objetos siempre devuelve 0 al llegar un mensaje.
    let r = unsafe {
        MsgWaitForMultipleObjectsEx(
            0,
            std::ptr::null(),
            timeout_ms.unwrap_or(u32::MAX),
            0x04FF, // QS_ALLINPUT
            0x0004, // MWMO_INPUTAVAILABLE
        )
    };
    r == 0
}

pub fn current_thread_id() -> u32 {
    unsafe { GetCurrentThreadId() }
}

pub fn post_quit_to_thread(thread_id: u32) -> bool {
    unsafe { PostThreadMessageW(thread_id, WM_QUIT, 0, 0) != 0 }
}

/// Bucle bloqueante clásico (Application.Run): 0 % CPU en reposo.
pub fn run_blocking() {
    let mut msg = Msg::default();
    loop {
        let r = unsafe { GetMessageW(&mut msg, 0, 0, 0) };
        if r <= 0 || msg.message == WM_QUIT {
            break;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    use std::rc::Rc;

    let data = crate::win32::get_window_long_ptr(hwnd, GWLP_USERDATA);
    if msg == WM_NCDESTROY {
        if data != 0 {
            crate::win32::set_window_long_ptr(hwnd, GWLP_USERDATA, 0);
            drop(Rc::from_raw(data as *const WindowDispatch));
        }
        return DefWindowProcW(hwnd, msg, w, l);
    }
    if data == 0 {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    // DestroyWindow puede quitar la referencia del HWND dentro del manejador.
    let ptr = data as *const WindowDispatch;
    Rc::increment_strong_count(ptr);
    let dispatch = Rc::from_raw(ptr);
    let Ok(mut handler) = dispatch.handler.try_borrow_mut() else {
        // Solo se aplazan mensajes cuyos parámetros no apuntan a memoria temporal.
        // Los demás necesitan una respuesta síncrona de DefWindowProc.
        if matches!(msg, WM_CLOSE | 0x0006 | 0x0007 | 0x0008 | 0x0215) {
            let mut deferred = dispatch.deferred.borrow_mut();
            deferred.retain(|&(message, _, _)| message != msg);
            deferred.push((msg, w, l));
            return 0;
        }
        return DefWindowProcW(hwnd, msg, w, l);
    };
    #[cfg(feature = "test-harness")]
    if msg == REENTRY_PROBE {
        send_reentry_messages(hwnd, w);
        let mut deferred = dispatch.deferred.borrow_mut();
        let captured = deferred
            .iter()
            .filter(|(message, _, _)| REENTRY_NOTIFICATIONS.contains(message))
            .count();
        // Los avisos ficticios no deben cambiar el foco ni el arrastre del caso real.
        deferred.clear();
        return captured as isize;
    }
    let result = handler(hwnd, msg, w, l);
    drop(handler);
    if crate::win32::get_window_long_ptr(hwnd, GWLP_USERDATA) != data {
        return result.unwrap_or(0);
    }
    let mut deferred = dispatch.deferred.borrow_mut();
    for (message, wp, lp) in deferred.drain(..) {
        PostMessageW(hwnd, message, wp, lp);
    }
    drop(deferred);
    result.unwrap_or_else(|| DefWindowProcW(hwnd, msg, w, l))
}

static CLASS_COUNTER: AtomicU32 = AtomicU32::new(1);

#[cfg(any(test, feature = "test-harness"))]
const REENTRY_NOTIFICATIONS: [u32; 4] = [0x0006, 0x0007, 0x0008, 0x0215];

#[cfg(any(test, feature = "test-harness"))]
fn send_reentry_messages(hwnd: Hwnd, round: usize) {
    use crate::win32::{send_message, set_window_pos};
    for i in 0..REENTRY_NOTIFICATIONS.len() {
        let order = (round % REENTRY_NOTIFICATIONS.len() + i) % REENTRY_NOTIFICATIONS.len();
        send_message(hwnd, REENTRY_NOTIFICATIONS[order], 0, 0);
    }
    set_window_pos(hwnd, 0, 0, 0, 0, 0, 0x0017);
    send_message(hwnd, 0x0086, 0, -1);
    send_message(hwnd, 0x0021, hwnd as usize, (0x0201 << 16) | 1);
    send_message(hwnd, 0x0020, hwnd as usize, (0x0200 << 16) | 1);
}

#[cfg(feature = "test-harness")]
const REENTRY_PROBE: u32 = 0x8000 + 0x72a;

#[cfg(feature = "test-harness")]
thread_local! {
    static REENTRY_CLASSES: std::cell::RefCell<Option<std::collections::BTreeMap<String, usize>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(feature = "test-harness")]
pub fn begin_reentry_probe() {
    REENTRY_CLASSES.with_borrow_mut(|classes| *classes = Some(Default::default()));
}

#[cfg(feature = "test-harness")]
pub fn reentry_probe_rounds() -> usize {
    std::env::var("MACDOCK_TEST_REENTRY_ALL")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(300)
        .clamp(300, 2048)
}

#[cfg(feature = "test-harness")]
pub fn finish_reentry_probe() -> std::collections::BTreeMap<String, usize> {
    REENTRY_CLASSES.with_borrow_mut(|classes| classes.take().unwrap_or_default())
}

#[cfg(feature = "test-harness")]
fn probe_window_class(base: &str, hwnd: Hwnd) {
    let name = if base == "MacDockCentro" && std::env::var_os("MACDOCK_TEST_CENTRO_MIXER").is_some()
    {
        "MacDockCentroCapsulas"
    } else {
        base
    };
    let first = REENTRY_CLASSES.with_borrow_mut(|state| {
        state.as_mut().is_some_and(|classes| {
            if classes.contains_key(name) {
                false
            } else {
                classes.insert(name.to_owned(), 0);
                true
            }
        })
    });
    if first {
        let passed = (0..reentry_probe_rounds())
            .take_while(|&round| crate::win32::send_message(hwnd, REENTRY_PROBE, round, 0) == 4)
            .count();
        REENTRY_CLASSES.with_borrow_mut(|state| {
            if let Some(classes) = state {
                classes.insert(name.to_owned(), passed);
            }
        });
        if base == "MacDockContextMenu" {
            crate::post_message(hwnd, WM_CLOSE, 0, 0);
        }
    }
}

/// Ventana en capa propia con su superficie DIBSection.
pub struct LayeredWindow {
    hwnd: Hwnd,
    class_name: Vec<u16>,
    instance: isize,
    pub surface: Option<LayeredSurface>,
    destroyed: bool,
    opaque: bool,
    no_activate_before_game: std::cell::Cell<Option<bool>>,
}

impl LayeredWindow {
    pub fn create(
        base_class: &str,
        title: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        handler: WindowHandler,
    ) -> Option<LayeredWindow> {
        Self::create_with_ex(base_class, title, x, y, width, height, 0, handler)
    }

    /// Ventana opaca normal (sin WS_EX_LAYERED ni superficie): se pinta en
    /// WM_PAINT directamente sobre el DC de la ventana (ClearType real).
    #[allow(clippy::too_many_arguments)] // espejo de CreateWindowExW
    pub fn create_opaque(
        base_class: &str,
        title: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        handler: WindowHandler,
    ) -> Option<LayeredWindow> {
        Self::create_impl(
            base_class,
            title,
            x,
            y,
            width,
            height,
            WS_EX_TOPMOST,
            false,
            handler,
        )
    }

    /// Como `create` con estilos extendidos extra (p. ej. WS_EX_TRANSPARENT
    /// 0x20 para overlays click-through de animaciones).
    #[allow(clippy::too_many_arguments)] // espejo de CreateWindowExW
    pub fn create_with_ex(
        base_class: &str,
        title: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        ex_extra: u32,
        handler: WindowHandler,
    ) -> Option<LayeredWindow> {
        Self::create_impl(
            base_class,
            title,
            x,
            y,
            width,
            height,
            ex_extra | WS_EX_TOPMOST,
            true,
            handler,
        )
    }

    /// Ventana en capa sin botón de tarea ni activación al pulsar.
    pub fn create_desktop(
        base_class: &str,
        title: &str,
        rect: crate::Rect,
        handler: WindowHandler,
    ) -> Option<Self> {
        Self::create_impl(
            base_class,
            title,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            0,
            true,
            handler,
        )
    }

    /// Cambia la colocación sin activar ni mover la ventana.
    pub fn place_desktop(&self, above: bool, show: bool) -> bool {
        let after = if above { -1 } else { 1 };
        let flags = 0x0013 | if show { 0x0040 } else { 0 };
        unsafe { SetWindowPos(self.hwnd, after, 0, 0, 0, 0, flags) != 0 }
    }

    #[allow(clippy::too_many_arguments)]
    fn create_impl(
        base_class: &str,
        title: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        ex_extra: u32,
        layered: bool,
        handler: WindowHandler,
    ) -> Option<LayeredWindow> {
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let class_name = wide(&format!(
                "{base_class}_{}",
                CLASS_COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            let class = WndClassW {
                style: 0,
                proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                instance,
                icon: 0,
                cursor: 0,
                background: 0,
                menu_name: std::ptr::null(),
                class_name: class_name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                return None;
            }
            let title_w = wide(title);
            let hwnd = CreateWindowExW(
                (if layered { WS_EX_LAYERED } else { 0 })
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | ex_extra,
                class_name.as_ptr(),
                title_w.as_ptr(),
                WS_POPUP,
                x,
                y,
                width,
                height,
                0,
                0,
                instance,
                std::ptr::null(),
            );
            if hwnd == 0 {
                UnregisterClassW(class_name.as_ptr(), instance);
                return None;
            }
            let ptr = std::rc::Rc::into_raw(std::rc::Rc::new(WindowDispatch {
                handler: std::cell::RefCell::new(handler),
                deferred: Default::default(),
            }));
            crate::win32::set_window_long_ptr(hwnd, GWLP_USERDATA, ptr as isize);
            #[cfg(feature = "test-harness")]
            probe_window_class(base_class, hwnd);
            let surface = if layered {
                LayeredSurface::create(hwnd, width, height)
            } else {
                None
            };
            Some(LayeredWindow {
                hwnd,
                class_name,
                instance,
                surface,
                destroyed: false,
                opaque: !layered,
                no_activate_before_game: std::cell::Cell::new(None),
            })
        }
    }

    pub fn hwnd(&self) -> Hwnd {
        self.hwnd
    }
    pub fn dc(&self) -> Option<isize> {
        self.surface.as_ref().map(|s| s.dc())
    }
    pub fn show_no_activate(&self) {
        unsafe { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE) };
    }
    pub fn set_game_no_activate(&self, enabled: bool) {
        const WS_EX_NOACTIVATE: isize = 0x08000000;
        let before = self.no_activate_before_game.get();
        if enabled == before.is_some() {
            return;
        }
        let style = crate::win32::get_window_long_ptr(self.hwnd, -20);
        let next = if enabled {
            self.no_activate_before_game
                .set(Some(style & WS_EX_NOACTIVATE != 0));
            style | WS_EX_NOACTIVATE
        } else {
            self.no_activate_before_game.set(None);
            if before == Some(true) {
                style | WS_EX_NOACTIVATE
            } else {
                style & !WS_EX_NOACTIVATE
            }
        };
        if next != style {
            crate::win32::set_window_long_ptr(self.hwnd, -20, next);
        }
    }
    /// Activa esta ventana (ver `activate_window`).
    pub fn activate(&self) {
        activate_window(self.hwnd);
    }
    pub fn present(&self, x: i32, y: i32, alpha: u8) -> bool {
        if self.opaque {
            return false; // opaca: se pinta en WM_PAINT, sin UpdateLayeredWindow
        }
        match &self.surface {
            Some(s) => s.present_existing(x, y, alpha),
            None => false,
        }
    }
    pub fn post(&self, msg: u32, w: usize, l: isize) -> bool {
        unsafe { PostMessageW(self.hwnd, msg, w, l) != 0 }
    }
    pub fn close(&self) {
        self.post(WM_CLOSE, 0, 0);
    }
    /// Destruye la ventana (libera la clausura en WM_NCDESTROY).
    pub fn destroy(&mut self) {
        if !self.destroyed && self.hwnd != 0 {
            unsafe { DestroyWindow(self.hwnd) };
            self.destroyed = true;
        }
    }
}

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        self.destroy();
        unsafe {
            UnregisterClassW(self.class_name.as_ptr(), self.instance);
        }
    }
}

#[repr(C)]
pub struct PaintStruct {
    pub hdc: isize,
    pub f_erase: i32,
    _pad: i32,
    pub rc_paint: crate::Rect,
    pub f_restore: i32,
    pub f_inc_update: i32,
    pub rgb_reserved: [u8; 32],
}

extern "system" {
    fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> isize;
    fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const crate::Rect, erase: i32) -> i32;
}

/// DC de pintado de WM_PAINT (BeginPaint) y su estructura.
pub fn begin_paint(hwnd: Hwnd) -> (isize, PaintStruct) {
    let mut ps: PaintStruct = unsafe { std::mem::zeroed() };
    let dc = unsafe { BeginPaint(hwnd, &mut ps) };
    (dc, ps)
}

pub fn end_paint(hwnd: Hwnd, paint: &PaintStruct) {
    unsafe {
        EndPaint(hwnd, paint);
    }
}

/// Invalida toda la ventana (dispara WM_PAINT en el siguiente bombeo).
pub fn invalidate(hwnd: Hwnd) {
    unsafe {
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

/// Bombeo: procesa mensajes pendientes hasta `timeout_ms` sin bloquear
/// del todo. Devuelve false si llegó WM_QUIT. `idle` corre entre tandas.
pub fn pump_for<F: FnMut()>(timeout_ms: u32, idle: &mut F) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms as u64);
    loop {
        let mut msg = Msg::default();
        let got = unsafe { PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) };
        if got != 0 {
            if msg.message == WM_QUIT {
                return;
            }
            #[cfg(feature = "cpu-diagnostics")]
            let _cpu = crate::cpu_diagnostics::Span::enter(crate::cpu_diagnostics::Zone::Messages);
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            continue;
        }
        if std::time::Instant::now() >= deadline {
            return;
        }
        idle();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synchronous_capture_notification_waits_for_the_original_handler() {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;

        const RELEASE: u32 = 0x0202;

        let legacy = RefCell::new(());
        let old_entry = || drop(legacy.borrow_mut());
        let conflict = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _button_up = legacy.borrow_mut();
            old_entry();
        }));
        assert!(conflict.is_err());

        let state = Rc::new(RefCell::new(0));
        let handler_state = state.clone();
        let handled = Rc::new(Cell::new(0));
        let notifications = handled.clone();
        let window = LayeredWindow::create(
            "MacDockReentry",
            "Prueba de reentrada",
            0,
            0,
            16,
            16,
            Box::new(move |hwnd, msg, _, _| match msg {
                RELEASE => {
                    let mut value = handler_state.borrow_mut();
                    send_reentry_messages(hwnd, *value);
                    *value += 1;
                    Some(0)
                }
                event if REENTRY_NOTIFICATIONS.contains(&event) => {
                    assert!(*handler_state.borrow_mut() > notifications.get() / 4);
                    notifications.set(notifications.get() + 1);
                    Some(0)
                }
                _ => None,
            }),
        )
        .expect("ventana de prueba");
        for round in 1..=300 {
            crate::win32::send_message(window.hwnd(), RELEASE, 0, 0);
            assert_eq!(handled.get(), (round - 1) * 4);
            pump_for(0, &mut || {});
            assert_eq!(handled.get(), round * 4);
        }
    }

    #[test]
    fn synchronous_destroy_discards_deferred_notifications() {
        use std::cell::Cell;
        use std::rc::Rc;

        const DESTROY_SELF: u32 = 0x8001;
        let queued = Rc::new(Cell::new(0));
        let notification_count = queued.clone();
        let kept_alive = Rc::new(Cell::new(false));
        let handler_lifetime = kept_alive.clone();
        let window = LayeredWindow::create(
            "MacDockReentryDestroy",
            "Prueba de destrucción reentrante",
            0,
            0,
            16,
            16,
            Box::new(move |hwnd, msg, _, _| match msg {
                DESTROY_SELF => {
                    crate::win32::send_message(hwnd, 0x0215, 0, 0);
                    let destroyed = unsafe { DestroyWindow(hwnd) } != 0;
                    handler_lifetime.set(destroyed);
                    Some(42)
                }
                0x0215 => {
                    notification_count.set(notification_count.get() + 1);
                    Some(0)
                }
                _ => None,
            }),
        )
        .expect("ventana de prueba");

        assert_eq!(
            crate::win32::send_message(window.hwnd(), DESTROY_SELF, 0, 0),
            42
        );
        assert!(kept_alive.get());
        assert_eq!(Rc::strong_count(&kept_alive), 1);
        pump_for(0, &mut || {});
        assert_eq!(queued.get(), 0);
    }

    #[test]
    fn create_destroy_layered_window() {
        let mut window = LayeredWindow::create(
            "MacDockTestWindow",
            "Prueba",
            0,
            0,
            32,
            32,
            Box::new(|_, _, _, _| None),
        )
        .expect("ventana de prueba");
        assert_ne!(window.hwnd(), 0);
        window.destroy();
    }
}
