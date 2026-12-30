//! Win32 mínimo y único lugar con `unsafe` (justificado: cada bloque
//! envuelve una llamada a la API del sistema y la API segura resultante
//! no expone punteros). Reemplaza los `DllImport` de `Native.cs` y afines,
//! sin el crate `windows` (ver docs/RUST-DECISIONES.md, decisión 3).

#![allow(clippy::missing_safety_doc)]

pub mod audio_service;
pub mod capture;
#[cfg(feature = "cpu-diagnostics")]
pub mod cpu_diagnostics;
pub mod deskdup;
pub mod dwm;
pub mod fileops;
pub mod gdiplus;
pub mod ole;
pub mod registry;
pub mod shell_com;
pub mod shell_menu;
pub mod sys;
pub mod tray_uia;
pub mod tray_worker;
pub mod win32;
pub mod window;
pub mod winhttp;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

pub type Hwnd = isize;
pub const HWND_NULL: Hwnd = 0;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub cx: i32,
    pub cy: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}
#[repr(C)]
struct MonitorInfoExW {
    cb_size: u32,
    rc_monitor: Rect,
    rc_work: Rect,
    dw_flags: u32,
    sz_device: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

impl Guid {
    pub fn is_empty(&self) -> bool {
        self.data1 == 0 && self.data2 == 0 && self.data3 == 0 && self.data4 == [0; 8]
    }
    /// Formato "D" (xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx) en minúsculas,
    /// como `Guid.ToString("D")`.
    pub fn to_string_d(&self) -> String {
        format!(
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            self.data1,
            self.data2,
            self.data3,
            self.data4[0],
            self.data4[1],
            self.data4[2],
            self.data4[3],
            self.data4[4],
            self.data4[5],
            self.data4[6],
            self.data4[7]
        )
    }
    /// Guid desde sus 16 bytes en memoria (primeros campos little-endian).
    pub fn from_bytes_le(bytes: &[u8]) -> Guid {
        let u32_at =
            |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let mut data4 = [0u8; 8];
        data4.copy_from_slice(&bytes[8..16]);
        Guid {
            data1: u32_at(0),
            data2: u16_at(4),
            data3: u16_at(6),
            data4,
        }
    }
    pub fn parse(s: &str) -> Option<Guid> {
        let clean = s.trim().trim_start_matches('{').trim_end_matches('}');
        let parts: Vec<&str> = clean.split('-').collect();
        if parts.len() != 5 {
            return None;
        }
        let data1 = u32::from_str_radix(parts[0], 16).ok()?;
        let data2 = u16::from_str_radix(parts[1], 16).ok()?;
        let data3 = u16::from_str_radix(parts[2], 16).ok()?;
        let mid = parts[3];
        let tail = parts[4];
        if mid.len() != 4 || tail.len() != 12 {
            return None;
        }
        let mut data4 = [0u8; 8];
        data4[0] = u8::from_str_radix(&mid[0..2], 16).ok()?;
        data4[1] = u8::from_str_radix(&mid[2..4], 16).ok()?;
        for i in 0..6 {
            data4[2 + i] = u8::from_str_radix(&tail[i * 2..i * 2 + 2], 16).ok()?;
        }
        Some(Guid {
            data1,
            data2,
            data3,
            data4,
        })
    }
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn wide_lossy(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    // La propia API entrega cadenas terminadas en NUL (a lo sumo 260).
    while unsafe { *ptr.add(len) } != 0 && len < 4096 {
        len += 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf16_lossy(slice)
}

extern "system" {
    fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
    fn PostMessageW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> i32;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn GetDpiForWindow(hwnd: Hwnd) -> u32;
    fn EnumDisplayMonitors(
        hdc: isize,
        rect: *const Rect,
        callback: MonitorEnumProc,
        state: isize,
    ) -> i32;
    fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfoExW) -> i32;
    fn UpdateLayeredWindow(
        hwnd: Hwnd,
        hdc_dst: isize,
        dst: *const Point,
        size: *const Size,
        hdc_src: isize,
        src: *const Point,
        color_key: u32,
        blend: *const BlendFunction,
        flags: u32,
    ) -> i32;
    fn CreateCompatibleDC(dc: isize) -> isize;
    fn DeleteDC(dc: isize) -> i32;
    fn SelectObject(dc: isize, obj: isize) -> isize;
    fn DeleteObject(obj: isize) -> i32;
    fn CreateDIBSection(
        dc: isize,
        info: *const BitmapInfoHeader,
        usage: u32,
        bits: *mut *mut u8,
        section: isize,
        offset: u32,
    ) -> isize;
    fn GetDC(hwnd: Hwnd) -> isize;
    fn ReleaseDC(hwnd: Hwnd, dc: isize) -> i32;
    fn CreateMutexW(attrs: *const isize, initial_owner: i32, name: *const u16) -> isize;
    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
    fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    fn ShellExecuteW(
        hwnd: Hwnd,
        verb: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
    fn SHGetKnownFolderPath(
        folder_id: *const Guid,
        flags: u32,
        token: isize,
        out_path: *mut *mut u16,
    ) -> i32;
    fn CoTaskMemFree(ptr: *const u16);
    fn GetDpiForMonitor(monitor: isize, kind: i32, dpi_x: *mut u32, dpi_y: *mut u32) -> i32;
    // cfgmgr32 (PnpBatteryProvider)
    fn CM_Get_Device_ID_List_SizeW(size: *mut u32, filter: *const u16, flags: u32) -> u32;
    fn CM_Get_Device_ID_ListW(filter: *const u16, buffer: *mut u16, size: u32, flags: u32) -> u32;
    fn CM_Locate_DevNodeW(node: *mut u32, id: *const u16, flags: u32) -> u32;
    fn CM_Get_DevNode_PropertyW(
        node: u32,
        key: *const GuidWithPid,
        prop_type: *mut u32,
        buffer: *mut u8,
        size: *mut u32,
        flags: u32,
    ) -> u32;
    fn CM_MapCrToWin32Err(result: u32, fallback: u32) -> u32;
}

/// PROPERTYKEY de cfgmgr32: GUID + pid.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuidWithPid {
    pub guid: Guid,
    pub pid: u32,
}

type MonitorEnumProc = Option<unsafe extern "system" fn(isize, isize, *mut Rect, isize) -> i32>;

/// PerMonitorV2 (-4), como `SetProcessDpiAwarenessContext(-4)` en Main.
pub fn set_process_dpi_awareness_per_monitor_v2() -> bool {
    unsafe { SetProcessDpiAwarenessContext(-4) != 0 }
}

pub fn dpi_for_window(hwnd: Hwnd) -> u32 {
    unsafe { GetDpiForWindow(hwnd) }
}

pub fn find_window(class_name: Option<&str>, window_name: Option<&str>) -> Option<Hwnd> {
    let class_wide = class_name.map(wide);
    let name_wide = window_name.map(wide);
    let hwnd = unsafe {
        FindWindowW(
            class_wide
                .as_deref()
                .map_or(std::ptr::null(), |s| s.as_ptr()),
            name_wide
                .as_deref()
                .map_or(std::ptr::null(), |s| s.as_ptr()),
        )
    };
    if hwnd == HWND_NULL {
        None
    } else {
        Some(hwnd)
    }
}

pub fn post_message(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> bool {
    unsafe { PostMessageW(hwnd, msg, w_param, l_param) != 0 }
}

pub fn register_window_message(name: &str) -> u32 {
    let w = wide(name);
    unsafe { RegisterWindowMessageW(w.as_ptr()) }
}

pub fn cursor_pos() -> Point {
    let mut p = Point::default();
    unsafe {
        GetCursorPos(&mut p);
    }
    p
}

/// ShellExecuteW con parámetros (lanzamiento de apps del Dock).
pub fn shell_execute_open_args(path: &Path, args: &str) -> bool {
    shell_execute_open_code(path, args) > 32
}

/// Devuelve el resultado de ShellExecuteW: éxito si es mayor que 32.
pub fn shell_execute_open_code(path: &Path, args: &str) -> isize {
    let file = wide(&path.to_string_lossy());
    let params = wide(args);
    let verb = wide("open");
    unsafe {
        ShellExecuteW(
            HWND_NULL,
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            1,
        )
    }
}

pub fn shell_execute_open(path: &Path) -> bool {
    let file = wide(&path.to_string_lossy());
    let verb = wide("open");
    let result = unsafe {
        ShellExecuteW(
            HWND_NULL,
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    result > 32
}

/// `ShellExecuteW` con verbo `runas` («Ejecutar como administrador»).
/// Devuelve false si el usuario cancela el UAC o el lanzamiento falla.
#[cfg(feature = "herramientas-elevadas")]
pub fn shell_execute_runas(path: &Path) -> bool {
    let file = wide(&path.to_string_lossy());
    let verb = wide("runas");
    let result = unsafe {
        ShellExecuteW(
            HWND_NULL,
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    result > 32
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KnownFolder {
    Profile,
    Desktop,
    Downloads,
    Documents,
    Pictures,
    Videos,
    Music,
}

impl KnownFolder {
    pub fn under_profile(self, profile: PathBuf) -> PathBuf {
        match self {
            Self::Profile => profile,
            Self::Desktop => profile.join("Desktop"),
            Self::Downloads => profile.join("Downloads"),
            Self::Documents => profile.join("Documents"),
            Self::Pictures => profile.join("Pictures"),
            Self::Videos => profile.join("Videos"),
            Self::Music => profile.join("Music"),
        }
    }

    pub fn path(self) -> Option<PathBuf> {
        let id = match self {
            Self::Profile => "5E6C858F-0E22-4760-9AFE-EA3317B67173",
            Self::Desktop => "B4BFCC3A-DB2C-424C-B029-7FE99A87C641",
            Self::Downloads => "374DE290-123F-4565-9164-39C4925E467B",
            Self::Documents => "FDD39AD0-238F-46AF-ADB4-6C85480369C7",
            Self::Pictures => "33E28130-4E1E-4676-835A-98395C3BC3BB",
            Self::Videos => "18989B1D-99B5-455B-841C-AB7C74E4DDFC",
            Self::Music => "4BD8D571-6D19-48D3-BE97-422220080E43",
        };
        known_folder_path(id).or_else(|| {
            std::env::var_os("USERPROFILE")
                .filter(|p| !p.is_empty())
                .map(|p| self.under_profile(p.into()))
        })
    }
}

pub fn downloads_folder() -> Option<PathBuf> {
    KnownFolder::Downloads.path()
}

pub fn desktop_folder() -> Option<PathBuf> {
    KnownFolder::Desktop.path()
}

pub fn startup_folder() -> Option<PathBuf> {
    known_folder_path("B97D20BB-F46A-4C97-BA10-5E3608430854")
}

pub fn programs_folder() -> Option<PathBuf> {
    known_folder_path("A77F5D77-2E2B-44C3-A6A2-ABA601054A51")
}

pub fn onedrive_folder() -> Option<PathBuf> {
    ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .chain(known_folder_path("A52BBA46-E9E1-435F-B3D9-28DAA648C0F6"))
        .find(|p| p.is_dir())
}

/// FOLDERID_Public {DFDF76A2-C82A-4D63-906A-5644AC457385}.
pub fn public_folder() -> Option<PathBuf> {
    known_folder_path("DFDF76A2-C82A-4D63-906A-5644AC457385")
}

fn known_folder_path(guid_str: &str) -> Option<PathBuf> {
    let guid = Guid::parse(guid_str)?;
    let mut ptr: *mut u16 = std::ptr::null_mut();
    // KF_FLAG_DONT_VERIFY conserva el destino redirigido aunque esté desconectado.
    let hr = unsafe { SHGetKnownFolderPath(&guid, 0x4000, 0, &mut ptr) };
    if ptr.is_null() {
        return None;
    }
    let text = (hr >= 0).then(|| wide_lossy(ptr));
    unsafe { CoTaskMemFree(ptr) };
    text.filter(|p| !p.is_empty()).map(PathBuf::from)
}

#[derive(Clone, Debug)]
pub struct MonitorRaw {
    pub bounds: Rect,
    pub work: Rect,
    pub primary: bool,
    pub dpi_x: u32,
}

impl MonitorRaw {
    pub fn scale(&self) -> f32 {
        if self.dpi_x > 0 {
            self.dpi_x as f32 / 96.0
        } else {
            1.0
        }
    }
}

unsafe extern "system" fn enum_monitors_callback(
    monitor: isize,
    _dc: isize,
    _rect: *mut Rect,
    state: isize,
) -> i32 {
    let out = &mut *(state as *mut Vec<MonitorRaw>);
    let mut info = MonitorInfoExW {
        cb_size: std::mem::size_of::<MonitorInfoExW>() as u32,
        rc_monitor: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rc_work: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dw_flags: 0,
        sz_device: [0; 32],
    };
    if GetMonitorInfoW(monitor, &mut info) == 0 {
        return 1;
    }
    let (mut dpi_x, mut dpi_y) = (0u32, 0u32);
    let dpi_ok = GetDpiForMonitor(monitor, 0, &mut dpi_x, &mut dpi_y) == 0 && dpi_x > 0;
    out.push(MonitorRaw {
        bounds: info.rc_monitor,
        work: info.rc_work,
        primary: info.dw_flags & 1 != 0, // MONITORINFOF_PRIMARY
        dpi_x: if dpi_ok { dpi_x } else { 96 },
    });
    1
}

pub fn monitors() -> Vec<MonitorRaw> {
    let mut out: Vec<MonitorRaw> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            0,
            std::ptr::null(),
            Some(enum_monitors_callback),
            &mut out as *mut _ as isize,
        );
    }
    out
}

/// Mutex de instancia única (`MacDock_Singleton_v1` en Program.Main).
pub struct Singleton {
    handle: isize,
}

unsafe impl Send for Singleton {}

impl Singleton {
    /// `None` si ya existe otra instancia.
    pub fn try_create(name: &str) -> Option<Singleton> {
        let w = wide(name);
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, w.as_ptr()) };
        if handle == 0 {
            return None;
        }
        // ERROR_ALREADY_EXISTS = 183
        if unsafe { GetLastError() } == 183 {
            unsafe { CloseHandle(handle) };
            return None;
        }
        Some(Singleton { handle })
    }
}

impl Drop for Singleton {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.handle) };
    }
}

/// Renombra en Windows sin reemplazar el destino.
pub fn rename_without_replacing(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Component, Prefix};
    fn extended(path: &Path) -> std::io::Result<Vec<u16>> {
        let path = std::path::absolute(path)?;
        let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
        }
        match path.components().next() {
            Some(Component::Prefix(prefix)) => match prefix.kind() {
                Prefix::Disk(_) => wide.splice(..0, r"\\?\".encode_utf16()).for_each(drop),
                Prefix::UNC(_, _) => wide.splice(..2, r"\\?\UNC\".encode_utf16()).for_each(drop),
                _ => {}
            },
            _ => return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput)),
        }
        wide.push(0);
        Ok(wide)
    }
    let source = extended(source)?;
    let destination = extended(destination)?;
    // Without MOVEFILE_REPLACE_EXISTING, a concurrent destination is never overwritten.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// `N.WriteMarkerFile`: temporal + flush + reemplazo (MOVEFILE_WRITE_THROUGH).
pub fn write_marker_file(path: &Path, text: Option<&str>) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Some(text) = text.filter(|t| !t.is_empty()) else {
        let _ = std::fs::remove_file(path);
        return;
    };
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    {
        let Ok(mut file) = std::fs::File::create(&tmp) else {
            return;
        };
        use std::io::Write;
        if file.write_all(text.as_bytes()).is_err() {
            return;
        }
        let _ = file.sync_all(); // Flush + FlushFileBuffers
    }
    let from = wide(&tmp.to_string_lossy());
    let to = wide(&path.to_string_lossy());
    // MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
    let ok = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0x1 | 0x8) != 0 };
    if !ok {
        let _ = std::fs::copy(&tmp, path);
        let _ = std::fs::remove_file(&tmp);
    }
}

/// Superficie layered directa de `RenderSurface` (DIBSection +
/// `UpdateLayeredWindow` con AC_SRC_ALPHA). Los píxeles se entregan como
/// ARGB premultiplicado (u32 0xAARRGGBB), igual que GDI+ Format32bppPArgb.
pub struct LayeredSurface {
    hwnd: Hwnd,
    dc: isize,
    dib: isize,
    previous: isize,
    bits: *mut u8,
    width: i32,
    height: i32,
}

/// DC de la ventana (GetDC) para dibujar texto ClearType sobre pantalla.
pub fn get_dc(hwnd: Hwnd) -> isize {
    unsafe { GetDC(hwnd) }
}

pub fn release_dc(hwnd: Hwnd, dc: isize) {
    unsafe {
        ReleaseDC(hwnd, dc);
    }
}

/// `DeleteObject` expuesto para HBITMAP ajenos (p. ej. de COM de Shell).
pub fn delete_object(handle: isize) -> bool {
    unsafe { DeleteObject(handle) != 0 }
}

fn valid_handle(h: isize) -> bool {
    h != 0 && h != -1
}

impl LayeredSurface {
    pub fn create(hwnd: Hwnd, width: i32, height: i32) -> Option<LayeredSurface> {
        if width <= 0 || height <= 0 {
            return None;
        }
        unsafe {
            let dc = CreateCompatibleDC(0);
            if dc == 0 {
                return None;
            }
            let info = BitmapInfoHeader {
                bi_size: 40,
                bi_width: width,
                bi_height: -height,
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            };
            let mut bits: *mut u8 = std::ptr::null_mut();
            let dib = CreateDIBSection(dc, &info, 0, &mut bits, 0, 0);
            if dib == 0 || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let previous = SelectObject(dc, dib);
            if !valid_handle(previous) {
                DeleteObject(dib);
                DeleteDC(dc);
                return None;
            }
            Some(LayeredSurface {
                hwnd,
                dc,
                dib,
                previous,
                bits,
                width,
                height,
            })
        }
    }

    /// DC de memoria con el DIBSection seleccionado (para GDI+/GDI).
    pub fn dc(&self) -> isize {
        self.dc
    }
    /// Handle del DIBSection (para leer píxeles con GetDIBits).
    pub fn dib_handle(&self) -> isize {
        self.dib
    }
    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn clamp_premultiplied_alpha(&self) {
        let len = self.width as usize * self.height as usize;
        // El llamador ya ha sincronizado el lienzo que escribe en este DIB.
        let pixels = unsafe { std::slice::from_raw_parts_mut(self.bits.cast::<u32>(), len) };
        for pixel in pixels {
            let [blue, green, red, alpha] = pixel.to_le_bytes();
            if blue.max(green).max(red) > alpha {
                *pixel =
                    u32::from_le_bytes([blue.min(alpha), green.min(alpha), red.min(alpha), alpha]);
            }
        }
    }

    /// Copia ARGB a los bits del DIBSection sin presentar (copia de bytes
    /// del fondo del Dock, como TileColumn del original).
    pub fn write_pixels_argb(&self, pixels: &[u32]) {
        self.write_argb_region(
            Rect {
                left: 0,
                top: 0,
                right: self.width,
                bottom: self.height,
            },
            pixels,
        );
    }

    pub fn write_argb_region(&self, rect: Rect, pixels: &[u32]) {
        if rect.left < 0
            || rect.top < 0
            || rect.right > self.width
            || rect.bottom > self.height
            || rect.left >= rect.right
            || rect.top >= rect.bottom
        {
            return;
        }
        let width = (rect.right - rect.left) as usize;
        let len = width * (rect.bottom - rect.top) as usize;
        let Some(pixels) = pixels.get(..len) else {
            return;
        };
        let stride = self.width as usize * 4;
        unsafe {
            for (y, row) in pixels.chunks_exact(width).enumerate() {
                let dst = self
                    .bits
                    .add((rect.top as usize + y) * stride + rect.left as usize * 4);
                std::ptr::copy_nonoverlapping(row.as_ptr().cast(), dst, width * 4);
            }
        }
    }

    /// `Present`: copia ARGB premultiplicado a BGRA y presenta en (x, y).
    pub fn present_argb(&self, pixels: &[u32], x: i32, y: i32, alpha: u8) -> bool {
        if pixels.len() < (self.width as usize) * (self.height as usize) {
            return false;
        }
        self.write_pixels_argb(pixels);
        #[cfg(feature = "cpu-diagnostics")]
        let _cpu = cpu_diagnostics::Span::enter(cpu_diagnostics::Zone::Present);
        unsafe {
            let size = Size {
                cx: self.width,
                cy: self.height,
            };
            let point_zero = Point { x: 0, y: 0 };
            let dst = Point { x, y };
            let blend = BlendFunction {
                blend_op: 0, // AC_SRC_OVER
                blend_flags: 0,
                source_constant_alpha: alpha,
                alpha_format: 1, // AC_SRC_ALPHA
            };
            UpdateLayeredWindow(
                self.hwnd,
                0,
                &dst,
                &size,
                self.dc,
                &point_zero,
                0,
                &blend,
                2, // ULW_ALPHA
            ) != 0
        }
    }

    /// Presenta el contenido ya dibujado en el DIBSection sin copiar.
    pub fn present_existing(&self, x: i32, y: i32, alpha: u8) -> bool {
        self.present_height(x, y, self.height, alpha)
    }

    pub fn present_height(&self, x: i32, y: i32, height: i32, alpha: u8) -> bool {
        #[cfg(feature = "cpu-diagnostics")]
        let _cpu = cpu_diagnostics::Span::enter(cpu_diagnostics::Zone::Present);
        unsafe {
            let size = Size {
                cx: self.width,
                cy: height.clamp(1, self.height),
            };
            let point_zero = Point { x: 0, y: 0 };
            let dst = Point { x, y };
            let blend = BlendFunction {
                blend_op: 0,
                blend_flags: 0,
                source_constant_alpha: alpha,
                alpha_format: 1,
            };
            UpdateLayeredWindow(
                self.hwnd,
                0,
                &dst,
                &size,
                self.dc,
                &point_zero,
                0,
                &blend,
                2,
            ) != 0
        }
    }

    pub fn screen_dc() -> isize {
        unsafe { GetDC(0) }
    }
    pub fn release_screen_dc(dc: isize) {
        unsafe {
            ReleaseDC(0, dc);
        }
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        unsafe {
            if valid_handle(self.previous) {
                SelectObject(self.dc, self.previous);
            }
            if self.dc != 0 {
                DeleteDC(self.dc);
            }
            if self.dib != 0 {
                DeleteObject(self.dib);
            }
        }
    }
}

// ---------- cfgmgr32 (PnpBatteryProvider) ----------

const CM_PRESENT: u32 = 0x100;
const CM_BUFFER_SMALL: u32 = 0x1A;

fn cm_check(result: u32) -> Result<(), String> {
    if result == 0 {
        Ok(())
    } else {
        let code = unsafe { CM_MapCrToWin32Err(result, 31) };
        Err(format!(
            "Error de configuración de dispositivo (Win32 {code})."
        ))
    }
}

/// `PresentIds()`: ids presentes que empiezan por "BTH".
pub fn present_bt_ids() -> Result<Vec<String>, String> {
    for _attempt in 0..3 {
        let mut size: u32 = 0;
        cm_check(unsafe { CM_Get_Device_ID_List_SizeW(&mut size, std::ptr::null(), CM_PRESENT) })?;
        if size > 1_048_576 {
            return Err("Lista PnP demasiado grande.".to_string());
        }
        let mut buffer: Vec<u16> = vec![0; size as usize];
        let result = unsafe {
            CM_Get_Device_ID_ListW(std::ptr::null(), buffer.as_mut_ptr(), size, CM_PRESENT)
        };
        if result == CM_BUFFER_SMALL {
            continue;
        }
        cm_check(result)?;
        let mut ids = Vec::new();
        let mut start = 0usize;
        let mut i = 0usize;
        while i < buffer.len() {
            if buffer[i] == 0 {
                if i > start
                    && i - start >= 6
                    && buffer[start] == b'B' as u16
                    && buffer[start + 1] == b'T' as u16
                    && buffer[start + 2] == b'H' as u16
                {
                    ids.push(String::from_utf16_lossy(&buffer[start..i]));
                }
                start = i + 1;
            }
            i += 1;
        }
        return Ok(ids);
    }
    cm_check(CM_BUFFER_SMALL).map(|_| unreachable!())
}

pub fn locate_devnode(id: &str) -> Option<u32> {
    let w = wide(id);
    let mut node: u32 = 0;
    let result = unsafe { CM_Locate_DevNodeW(&mut node, w.as_ptr(), 0) };
    if result == 0 {
        Some(node)
    } else {
        None
    }
}

/// Devuelve el tamaño leído si el tipo coincide con el esperado
/// (`Read` en PnpBatteryProvider.cs), 0 en caso contrario.
pub fn get_devnode_property(
    node: u32,
    key: &GuidWithPid,
    expected_type: u32,
    buffer: &mut [u8],
) -> usize {
    let mut prop_type: u32 = 0;
    let mut size = buffer.len() as u32;
    let result = unsafe {
        CM_Get_DevNode_PropertyW(node, key, &mut prop_type, buffer.as_mut_ptr(), &mut size, 0)
    };
    if result == 0 && prop_type == expected_type && (size as usize) <= buffer.len() {
        size as usize
    } else {
        0
    }
}
pub mod loopback;
