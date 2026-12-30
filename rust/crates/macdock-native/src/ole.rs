//! Arrastrar archivos fuera de la pila (`DoDragDrop`, como `Stack.cs:427`):
//! `IDataObject` mínimo a mano (CF_HDROP/HGLOBAL) porque el crate
//! `windows` no expone un DataObject de archivos listo para usar.
//! SAFETY: el objeto COM vive en un `Box` con conteo de referencias
//! atómico; la vtable es estática de solo lectura; los punteros de
//! interfaz solo se dereferencian mientras el llamador COM mantiene una
//! referencia viva (la inicial la retiene quien llama a
//! `do_drag_drop_files`, que libera al terminar `DoDragDrop`).

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

type HResult = i32;
const S_OK: HResult = 0;
const S_FALSE: HResult = 1;
const E_NOTIMPL: HResult = 0x8000_4001u32 as i32;
const E_NOINTERFACE: HResult = 0x8000_4002u32 as i32;
const E_INVALIDARG: HResult = 0x8007_0057u32 as i32;
const E_OUTOFMEMORY: HResult = 0x8007_000Eu32 as i32;
const DV_E_FORMATETC: HResult = 0x8004_0064u32 as i32;
const OLE_E_ADVISENOTSUPPORTED: HResult = 0x8004_0003u32 as i32;
const CF_HDROP: u16 = 15;
const TYMED_HGLOBAL: u32 = 1;
const DVASPECT_CONTENT: u32 = 1;

const IID_UNKNOWN: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
const IID_IDATAOBJECT: [u8; 16] = [0x0E, 0x10, 0, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
const IID_IENUMFORMATETC: [u8; 16] = [0x03, 0x13, 0, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

#[repr(C)]
struct FormatEtc {
    cf_format: u16,
    _pad: u16,
    ptd: *mut c_void,
    dw_aspect: u32,
    lindex: i32,
    tymed: u32,
}

#[repr(C)]
struct StgMedium {
    tymed: u32,
    _pad: u32,
    h_global: isize,
    unk_for_release: *mut c_void,
}

#[repr(C)]
struct FileDropObject {
    vtbl: *const DropVtable,
    ref_count: AtomicUsize,
    files: Vec<String>,
}

#[repr(C)]
struct DropVtable {
    query_interface: unsafe extern "system" fn(*mut c_void, *const u8, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_data: unsafe extern "system" fn(*mut c_void, *const FormatEtc, *mut StgMedium) -> HResult,
    get_data_here:
        unsafe extern "system" fn(*mut c_void, *const FormatEtc, *mut StgMedium) -> HResult,
    query_get_data: unsafe extern "system" fn(*mut c_void, *const FormatEtc) -> HResult,
    get_canonical_format_etc:
        unsafe extern "system" fn(*mut c_void, *const FormatEtc, *mut *mut FormatEtc) -> HResult,
    set_data:
        unsafe extern "system" fn(*mut c_void, *const FormatEtc, *mut StgMedium, bool) -> HResult,
    enum_format_etc: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult,
    d_advise: unsafe extern "system" fn(
        *mut c_void,
        *const FormatEtc,
        u32,
        *mut c_void,
        *mut u32,
    ) -> HResult,
    d_unadvise: unsafe extern "system" fn(*mut c_void, u32) -> HResult,
    enum_d_advise: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult,
}

extern "system" {
    fn DoDragDrop(data: *mut c_void, effects: u32, effect: *mut u32) -> HResult;
    fn RegisterDragDrop(hwnd: isize, target: *mut c_void) -> HResult;
    fn RevokeDragDrop(hwnd: isize) -> HResult;
    fn OleInitialize(reserved: *mut c_void) -> HResult;
    fn ReleaseStgMedium(medium: *mut StgMedium);
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(handle: isize) -> *mut u8;
    fn GlobalUnlock(handle: isize) -> i32;
    fn GlobalFree(handle: isize) -> isize;
    fn OpenClipboard(owner: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, data: isize) -> isize;
    fn GetClipboardData(format: u32) -> isize;
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
    fn DestroyWindow(hwnd: isize) -> i32;
}

unsafe fn add_ref_impl(this: *mut c_void) -> u32 {
    let obj = &*(this as *const FileDropObject);
    (obj.ref_count.fetch_add(1, Ordering::SeqCst) + 1) as u32
}

unsafe fn release_impl(this: *mut c_void) -> u32 {
    let obj = &*(this as *const FileDropObject);
    let prev = obj.ref_count.fetch_sub(1, Ordering::SeqCst);
    if prev == 1 {
        drop(Box::from_raw(this as *mut FileDropObject));
        0
    } else {
        (prev - 1) as u32
    }
}

unsafe extern "system" fn qi_drop(
    this: *mut c_void,
    iid: *const u8,
    out: *mut *mut c_void,
) -> HResult {
    if iid.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    let id = std::slice::from_raw_parts(iid, 16);
    if id == IID_UNKNOWN || id == IID_IDATAOBJECT {
        *out = this;
        add_ref_impl(this);
        S_OK
    } else {
        *out = std::ptr::null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn add_ref_drop(this: *mut c_void) -> u32 {
    add_ref_impl(this)
}

unsafe extern "system" fn release_drop(this: *mut c_void) -> u32 {
    release_impl(this)
}

fn dropfiles_bytes(files: &[String]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&20u32.to_le_bytes()); // pFiles
    bytes.extend_from_slice(&0i32.to_le_bytes()); // pt.x
    bytes.extend_from_slice(&0i32.to_le_bytes()); // pt.y
    bytes.extend_from_slice(&0i32.to_le_bytes()); // fNC
    bytes.extend_from_slice(&1i32.to_le_bytes()); // fWide
    for f in files {
        for u in f.encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        bytes.extend_from_slice(&0u16.to_le_bytes());
    }
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes
}

unsafe fn fill_drop_medium(files: &[String], medium: *mut StgMedium) -> HResult {
    let bytes = dropfiles_bytes(files);
    let handle = GlobalAlloc(2, bytes.len()); // GMEM_MOVEABLE
    if handle == 0 {
        return E_OUTOFMEMORY;
    }
    let dst = GlobalLock(handle);
    if dst.is_null() {
        GlobalFree(handle);
        return E_OUTOFMEMORY;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
    GlobalUnlock(handle);
    (*medium).tymed = TYMED_HGLOBAL;
    (*medium).h_global = handle;
    (*medium).unk_for_release = std::ptr::null_mut();
    S_OK
}

unsafe extern "system" fn get_data_drop(
    this: *mut c_void,
    fmt: *const FormatEtc,
    medium: *mut StgMedium,
) -> HResult {
    if fmt.is_null() || medium.is_null() {
        return E_INVALIDARG;
    }
    let f = &*fmt;
    if f.cf_format != CF_HDROP || f.tymed & TYMED_HGLOBAL == 0 {
        return DV_E_FORMATETC;
    }
    let obj = &*(this as *const FileDropObject);
    fill_drop_medium(&obj.files, medium)
}

unsafe extern "system" fn query_get_data_drop(
    _this: *mut c_void,
    fmt: *const FormatEtc,
) -> HResult {
    if fmt.is_null() {
        return E_INVALIDARG;
    }
    let f = &*fmt;
    if f.cf_format == CF_HDROP && f.tymed & TYMED_HGLOBAL != 0 {
        S_OK
    } else {
        DV_E_FORMATETC
    }
}

unsafe extern "system" fn get_canonical_drop(
    _this: *mut c_void,
    fmt: *const FormatEtc,
    out: *mut *mut FormatEtc,
) -> HResult {
    if fmt.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    if query_get_data_drop(_this, fmt) == S_OK {
        *out = std::ptr::null_mut();
        S_OK
    } else {
        DV_E_FORMATETC
    }
}

unsafe extern "system" fn get_data_here_notimpl(
    _this: *mut c_void,
    _fmt: *const FormatEtc,
    _medium: *mut StgMedium,
) -> HResult {
    E_NOTIMPL
}

unsafe extern "system" fn set_data_notimpl(
    _this: *mut c_void,
    _fmt: *const FormatEtc,
    _medium: *mut StgMedium,
    _release: bool,
) -> HResult {
    E_NOTIMPL
}

unsafe extern "system" fn enum_d_advise_notimpl(
    _this: *mut c_void,
    _out: *mut *mut c_void,
) -> HResult {
    E_NOTIMPL
}

unsafe extern "system" fn d_advise_notimpl(
    _this: *mut c_void,
    _fmt: *const FormatEtc,
    _flags: u32,
    _advise: *mut c_void,
    _conn: *mut u32,
) -> HResult {
    OLE_E_ADVISENOTSUPPORTED
}

unsafe extern "system" fn d_unadvise_notimpl(_this: *mut c_void, _conn: u32) -> HResult {
    OLE_E_ADVISENOTSUPPORTED
}

// ---------- IEnumFORMATETC con un solo formato (CF_HDROP) ----------

#[repr(C)]
struct EnumObject {
    vtbl: *const EnumVtable,
    ref_count: AtomicUsize,
    fetched: bool,
}

#[repr(C)]
struct EnumVtable {
    query_interface: unsafe extern "system" fn(*mut c_void, *const u8, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    next: unsafe extern "system" fn(*mut c_void, u32, *mut FormatEtc, *mut u32) -> HResult,
    skip: unsafe extern "system" fn(*mut c_void, u32) -> HResult,
    reset: unsafe extern "system" fn(*mut c_void) -> HResult,
    clone_enum: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult,
}

unsafe extern "system" fn enum_add_ref(this: *mut c_void) -> u32 {
    let obj = &*(this as *const EnumObject);
    (obj.ref_count.fetch_add(1, Ordering::SeqCst) + 1) as u32
}

unsafe extern "system" fn enum_release(this: *mut c_void) -> u32 {
    let obj = &*(this as *const EnumObject);
    let prev = obj.ref_count.fetch_sub(1, Ordering::SeqCst);
    if prev == 1 {
        drop(Box::from_raw(this as *mut EnumObject));
        0
    } else {
        (prev - 1) as u32
    }
}

unsafe extern "system" fn enum_qi(
    this: *mut c_void,
    iid: *const u8,
    out: *mut *mut c_void,
) -> HResult {
    if iid.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    let id = std::slice::from_raw_parts(iid, 16);
    if id == IID_UNKNOWN || id == IID_IENUMFORMATETC {
        *out = this;
        enum_add_ref(this);
        S_OK
    } else {
        *out = std::ptr::null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn enum_next(
    this: *mut c_void,
    celt: u32,
    rgelt: *mut FormatEtc,
    fetched: *mut u32,
) -> HResult {
    let obj = &mut *(this as *mut EnumObject);
    if rgelt.is_null() {
        return E_INVALIDARG;
    }
    if !obj.fetched && celt >= 1 {
        *rgelt = FormatEtc {
            cf_format: CF_HDROP,
            _pad: 0,
            ptd: std::ptr::null_mut(),
            dw_aspect: DVASPECT_CONTENT,
            lindex: -1,
            tymed: TYMED_HGLOBAL,
        };
        obj.fetched = true;
        if !fetched.is_null() {
            *fetched = 1;
        }
        S_OK
    } else {
        if !fetched.is_null() {
            *fetched = 0;
        }
        S_FALSE
    }
}

unsafe extern "system" fn enum_skip(this: *mut c_void, celt: u32) -> HResult {
    let obj = &mut *(this as *mut EnumObject);
    if !obj.fetched && celt >= 1 {
        obj.fetched = true;
        S_OK
    } else {
        S_FALSE
    }
}

unsafe extern "system" fn enum_reset(this: *mut c_void) -> HResult {
    (*(this as *mut EnumObject)).fetched = false;
    S_OK
}

unsafe extern "system" fn enum_clone(this: *mut c_void, out: *mut *mut c_void) -> HResult {
    if out.is_null() {
        return E_INVALIDARG;
    }
    let obj = &*(this as *const EnumObject);
    let clone = Box::new(EnumObject {
        vtbl: &ENUM_VTABLE,
        ref_count: AtomicUsize::new(1),
        fetched: obj.fetched,
    });
    *out = Box::into_raw(clone) as *mut c_void;
    S_OK
}

static ENUM_VTABLE: EnumVtable = EnumVtable {
    query_interface: enum_qi,
    add_ref: enum_add_ref,
    release: enum_release,
    next: enum_next,
    skip: enum_skip,
    reset: enum_reset,
    clone_enum: enum_clone,
};

unsafe extern "system" fn enum_format_etc_drop(
    _this: *mut c_void,
    _dir: u32,
    out: *mut *mut c_void,
) -> HResult {
    if out.is_null() {
        return E_INVALIDARG;
    }
    let obj = Box::new(EnumObject {
        vtbl: &ENUM_VTABLE,
        ref_count: AtomicUsize::new(1),
        fetched: false,
    });
    *out = Box::into_raw(obj) as *mut c_void;
    S_OK
}

static DROP_VTABLE: DropVtable = DropVtable {
    query_interface: qi_drop,
    add_ref: add_ref_drop,
    release: release_drop,
    get_data: get_data_drop,
    get_data_here: get_data_here_notimpl,
    query_get_data: query_get_data_drop,
    get_canonical_format_etc: get_canonical_drop,
    set_data: set_data_notimpl,
    enum_format_etc: enum_format_etc_drop,
    d_advise: d_advise_notimpl,
    d_unadvise: d_unadvise_notimpl,
    enum_d_advise: enum_d_advise_notimpl,
};

/// Crea el objeto IDataObject (referencia inicial del llamador).
pub fn create_file_drop_object(files: Vec<String>) -> *mut c_void {
    let obj = Box::new(FileDropObject {
        vtbl: &DROP_VTABLE,
        ref_count: AtomicUsize::new(1),
        files,
    });
    Box::into_raw(obj) as *mut c_void
}

/// `DoDragDrop` con los archivos (bloquea bombeando mensajes hasta soltar
/// o cancelar, como `StartDrag` de Stack.cs:427). Devuelve true si el
/// arrastre terminó sin error de OLE (soltado o cancelado por el usuario).
/// Nombre del formato "Preferred DropEffect" (corte/pegar de Explorer).
fn preferred_drop_effect_format() -> u32 {
    let name: Vec<u16> = "Preferred DropEffect"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe { RegisterClipboardFormatW(name.as_ptr()) }
}

/// Copia rutas al portapapeles como CF_HDROP (+ Preferred DropEffect
/// 1=copiar, 2=cortar), como `FileOps.ToClipboard` del juez.
/// El HGLOBAL pasa a ser del sistema al entregarlo.
pub fn clipboard_set_files(files: &[String], cut: bool) -> bool {
    if files.is_empty() {
        // Vaciar (Clipboard.Clear del juez tras un corte pegado).
        unsafe {
            if OpenClipboard(0) == 0 {
                return false;
            }
            let ok = EmptyClipboard() != 0;
            CloseClipboard();
            return ok;
        }
    }
    let bytes = dropfiles_bytes(files);
    unsafe {
        if OpenClipboard(0) == 0 {
            return false;
        }
        let mut ok = false;
        if EmptyClipboard() != 0 {
            let hg = GlobalAlloc(2, bytes.len());
            if hg != 0 {
                let dst = GlobalLock(hg);
                if !dst.is_null() {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
                    GlobalUnlock(hg);
                    ok = SetClipboardData(CF_HDROP as u32, hg) != 0;
                    if !ok {
                        GlobalFree(hg);
                    }
                }
            }
            if ok {
                // DropEffect: DWORD 1 (copiar) o 2 (mover/cortar).
                let effect: u32 = if cut { 2 } else { 1 };
                let hg2 = GlobalAlloc(2, 4);
                if hg2 != 0 && GlobalSize(hg2) >= std::mem::size_of::<u32>() {
                    let dst = GlobalLock(hg2) as *mut u32;
                    if !dst.is_null() {
                        *dst = effect;
                        GlobalUnlock(hg2);
                        let fmt = preferred_drop_effect_format();
                        if SetClipboardData(fmt, hg2) == 0 {
                            GlobalFree(hg2);
                        }
                    }
                }
            }
        }
        CloseClipboard();
        ok
    }
}

/// Lee las rutas CF_HDROP del portapapeles y si vienen de un corte
/// (`FileOps.Paste` del juez). None si no hay CF_HDROP utilizable.
pub fn clipboard_get_files() -> Option<(Vec<String>, bool)> {
    unsafe {
        if OpenClipboard(0) == 0 {
            return None;
        }
        let result = (|| {
            let hg = GetClipboardData(CF_HDROP as u32);
            if hg == 0 {
                return None;
            }
            let ptr = GlobalLock(hg);
            if ptr.is_null() {
                return None;
            }
            // SAFETY: el HGLOBAL vive mientras el portapapeles está
            // abierto; copiamos a Vec antes de desbloquear.
            let total = GlobalSize(hg);
            let data = std::slice::from_raw_parts(ptr, total);
            let files = parse_dropfiles(data);
            GlobalUnlock(hg);
            if files.is_empty() {
                return None;
            }
            let fmt = preferred_drop_effect_format();
            let mut cut = false;
            {
                let hg2 = GetClipboardData(fmt);
                if hg2 != 0 {
                    let p2 = GlobalLock(hg2) as *const u32;
                    if !p2.is_null() {
                        cut = *p2 == 2;
                        GlobalUnlock(hg2);
                    }
                }
            }
            Some((files, cut))
        })();
        CloseClipboard();
        result
    }
}

extern "system" {
    fn GlobalSize(handle: isize) -> usize;
}

/// Parsea un DROPFILES (fuera del portapapeles: testeable).
fn parse_dropfiles(data: &[u8]) -> Vec<String> {
    if data.len() < 20 {
        return Vec::new();
    }
    let wide = i32::from_le_bytes([data[16], data[17], data[18], data[19]]) != 0;
    let offset = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    if !(20..data.len()).contains(&offset) {
        return Vec::new();
    }
    let payload = &data[offset..];
    let mut out = Vec::new();
    if wide {
        let words: Vec<u16> = payload
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let mut cur: Vec<u16> = Vec::new();
        for w in words {
            if w == 0 {
                if cur.is_empty() {
                    break;
                }
                out.push(String::from_utf16_lossy(&cur));
                cur.clear();
            } else {
                cur.push(w);
            }
        }
    } else {
        for part in payload.split(|b| *b == 0) {
            if part.is_empty() {
                break;
            }
            out.push(String::from_utf8_lossy(part).into_owned());
        }
    }
    out
}

/// Copia texto como CF_UNICODETEXT (calculadora/copiar ruta de
/// Spotlight del juez). El HGLOBAL pasa al sistema al entregarlo.
pub fn clipboard_set_text(text: &str) -> bool {
    const CF_UNICODETEXT: u32 = 13;
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2) };
    let owned: Vec<u8> = bytes.to_vec();
    unsafe {
        if OpenClipboard(0) == 0 {
            return false;
        }
        let mut ok = false;
        if EmptyClipboard() != 0 {
            let hg = GlobalAlloc(2, owned.len());
            if hg != 0 {
                let dst = GlobalLock(hg);
                if !dst.is_null() {
                    std::ptr::copy_nonoverlapping(owned.as_ptr(), dst, owned.len());
                    GlobalUnlock(hg);
                    ok = SetClipboardData(CF_UNICODETEXT, hg) != 0;
                    if !ok {
                        GlobalFree(hg);
                    }
                }
            }
        }
        CloseClipboard();
        ok
    }
}

pub fn do_drag_drop_files(files: &[String]) -> bool {
    if files.is_empty() {
        return false;
    }
    // OleInitialize perezoso (T0): solo al iniciar un arrastre, una vez
    // por proceso. Antes dependía de que la extracción de iconos hubiera
    // inicializado COM en el arranque; ahora el arrastre no depende de
    // ese orden. SAFETY: CoInitializeEx(STA) es la inicialización OLE
    // documentada; el resultado se ignora (S_FALSE si ya estaba) y el
    // apartamento no se deshace nunca (mismo criterio que ensure_com).
    static OLE_INIT: std::sync::Once = std::sync::Once::new();
    OLE_INIT.call_once(|| unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
    });
    let obj = create_file_drop_object(files.to_vec());
    let mut effect: u32 = 0;
    let hr = unsafe { DoDragDrop(obj, 1 | 2 | 4, &mut effect) };
    // Liberar la referencia inicial (DoDragDrop retiene la suya durante el arrastre).
    unsafe {
        let release = (*(*(obj as *const FileDropObject)).vtbl).release;
        release(obj);
    }
    hr == 0
}

const IID_IDROP_TARGET: [u8; 16] = [0x22, 0x01, 0, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

#[repr(C)]
#[derive(Clone, Copy)]
struct DropPoint {
    x: i32,
    y: i32,
}

#[repr(C)]
struct DropTarget {
    vtbl: *const DropTargetVtable,
    ref_count: AtomicUsize,
    files: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    point: std::sync::Arc<std::sync::Mutex<(i32, i32)>>,
    hwnd: isize,
    message: u32,
}

#[repr(C)]
struct DropTargetVtable {
    query_interface: unsafe extern "system" fn(*mut c_void, *const u8, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    drag_enter:
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, DropPoint, *mut u32) -> HResult,
    drag_over: unsafe extern "system" fn(*mut c_void, u32, DropPoint, *mut u32) -> HResult,
    drag_leave: unsafe extern "system" fn(*mut c_void) -> HResult,
    drop: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, DropPoint, *mut u32) -> HResult,
}

fn drop_effect(files: &[String]) -> u32 {
    if files.is_empty() {
        return 0;
    }
    let all_apps = files.iter().all(|path| {
        let lower = path.to_lowercase();
        lower.ends_with(".lnk")
            || lower.ends_with(".exe")
            || lower.ends_with(".url")
            || lower.ends_with(".appref-ms")
    });
    if all_apps {
        4 // DROPEFFECT_LINK
    } else {
        3 // DROPEFFECT_COPY | DROPEFFECT_MOVE
    }
}

unsafe fn data_object_files(data: *mut c_void) -> Vec<String> {
    if data.is_null() {
        return Vec::new();
    }
    let vtbl = *(data as *const *const DropVtable);
    let fmt = FormatEtc {
        cf_format: CF_HDROP,
        _pad: 0,
        ptd: std::ptr::null_mut(),
        dw_aspect: DVASPECT_CONTENT,
        lindex: -1,
        tymed: TYMED_HGLOBAL,
    };
    let mut medium: StgMedium = std::mem::zeroed();
    if ((*vtbl).get_data)(data, &fmt, &mut medium) != S_OK {
        return Vec::new();
    }
    if medium.tymed != TYMED_HGLOBAL {
        ReleaseStgMedium(&mut medium);
        return Vec::new();
    }
    let size = GlobalSize(medium.h_global);
    let ptr = GlobalLock(medium.h_global) as *const u8;
    let files = if ptr.is_null() || size == 0 {
        Vec::new()
    } else {
        parse_dropfiles(std::slice::from_raw_parts(ptr, size))
    };
    if !ptr.is_null() {
        GlobalUnlock(medium.h_global);
    }
    ReleaseStgMedium(&mut medium);
    files
}

unsafe extern "system" fn target_add_ref(this: *mut c_void) -> u32 {
    let obj = &*(this as *const DropTarget);
    (obj.ref_count.fetch_add(1, Ordering::SeqCst) + 1) as u32
}

unsafe extern "system" fn target_release(this: *mut c_void) -> u32 {
    let obj = &*(this as *const DropTarget);
    let prev = obj.ref_count.fetch_sub(1, Ordering::SeqCst);
    if prev == 1 {
        drop(Box::from_raw(this as *mut DropTarget));
        0
    } else {
        (prev - 1) as u32
    }
}

unsafe extern "system" fn target_qi(
    this: *mut c_void,
    iid: *const u8,
    out: *mut *mut c_void,
) -> HResult {
    if iid.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    let id = std::slice::from_raw_parts(iid, 16);
    if id == IID_UNKNOWN || id == IID_IDROP_TARGET {
        *out = this;
        target_add_ref(this);
        S_OK
    } else {
        *out = std::ptr::null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn target_drag_enter(
    this: *mut c_void,
    data: *mut c_void,
    _keys: u32,
    point: DropPoint,
    effect: *mut u32,
) -> HResult {
    let files = data_object_files(data);
    let obj = &*(this as *const DropTarget);
    *obj.files.lock().unwrap_or_else(|e| e.into_inner()) = files.clone();
    *obj.point.lock().unwrap_or_else(|e| e.into_inner()) = (point.x, point.y);
    if !effect.is_null() {
        *effect = drop_effect(&files);
    }
    if obj.hwnd != 0 {
        let _ = crate::post_message(obj.hwnd as crate::Hwnd, obj.message, 0, 0);
    }
    S_OK
}

unsafe extern "system" fn target_drag_over(
    this: *mut c_void,
    _keys: u32,
    point: DropPoint,
    effect: *mut u32,
) -> HResult {
    let obj = &*(this as *const DropTarget);
    *obj.point.lock().unwrap_or_else(|e| e.into_inner()) = (point.x, point.y);
    if !effect.is_null() {
        let files = obj.files.lock().unwrap_or_else(|e| e.into_inner());
        *effect = drop_effect(&files);
    }
    S_OK
}

unsafe extern "system" fn target_drag_leave(_this: *mut c_void) -> HResult {
    S_OK
}

unsafe extern "system" fn target_drop(
    this: *mut c_void,
    data: *mut c_void,
    _keys: u32,
    point: DropPoint,
    effect: *mut u32,
) -> HResult {
    let files = data_object_files(data);
    let obj = &*(this as *const DropTarget);
    *obj.files.lock().unwrap_or_else(|e| e.into_inner()) = files.clone();
    *obj.point.lock().unwrap_or_else(|e| e.into_inner()) = (point.x, point.y);
    if !effect.is_null() {
        *effect = drop_effect(&files);
    }
    if obj.hwnd != 0 {
        let _ = crate::post_message(obj.hwnd as crate::Hwnd, obj.message, 0, 0);
    }
    S_OK
}

static DROP_TARGET_VTABLE: DropTargetVtable = DropTargetVtable {
    query_interface: target_qi,
    add_ref: target_add_ref,
    release: target_release,
    drag_enter: target_drag_enter,
    drag_over: target_drag_over,
    drag_leave: target_drag_leave,
    drop: target_drop,
};

pub struct DropTargetHandle {
    ptr: *mut c_void,
    hwnd: isize,
    files: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    point: std::sync::Arc<std::sync::Mutex<(i32, i32)>>,
}

impl DropTargetHandle {
    pub fn take_drop(&self) -> Option<(Vec<String>, i32, i32)> {
        let files = std::mem::take(&mut *self.files.lock().unwrap_or_else(|e| e.into_inner()));
        let (x, y) = *self.point.lock().unwrap_or_else(|e| e.into_inner());
        (!files.is_empty()).then_some((files, x, y))
    }
}

impl Drop for DropTargetHandle {
    fn drop(&mut self) {
        unsafe {
            if self.hwnd != 0 {
                RevokeDragDrop(self.hwnd);
            }
            let release = (*(*(self.ptr as *const DropTarget)).vtbl).release;
            release(self.ptr);
        }
    }
}

pub fn register_drop_target(hwnd: isize, message: u32) -> Option<DropTargetHandle> {
    unsafe {
        let _ = OleInitialize(std::ptr::null_mut());
    }
    let files = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let point = std::sync::Arc::new(std::sync::Mutex::new((0, 0)));
    let target = Box::new(DropTarget {
        vtbl: &DROP_TARGET_VTABLE,
        ref_count: AtomicUsize::new(1),
        files: files.clone(),
        point: point.clone(),
        hwnd,
        message,
    });
    let ptr = Box::into_raw(target) as *mut c_void;
    if hwnd != 0 && unsafe { RegisterDragDrop(hwnd, ptr) } != S_OK {
        unsafe {
            let release = (*(*(ptr as *const DropTarget)).vtbl).release;
            release(ptr);
        }
        return None;
    }
    Some(DropTargetHandle {
        ptr,
        hwnd,
        files,
        point,
    })
}

extern "system" {
    fn AssocQueryStringW(
        flags: u32,
        str_id: u32,
        assoc: *const u16,
        extra: *const u16,
        out: *mut u16,
        out_len: *mut u32,
    ) -> i32;
    fn SHCreateStreamOnFileEx(
        file: *const u16,
        mode: u32,
        attr: u32,
        create: i32,
        template: *const std::ffi::c_void,
        out: *mut *mut std::ffi::c_void,
    ) -> i32;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: *const std::ffi::c_void,
    ) -> isize;
    fn GetModuleHandleW(name: *const u16) -> isize;
}

/// Visor COM activo (Quick Look): handler + ventana hija anfitriona.
/// Al terminar hay que llamar a `unload()` (descarga el visor y
/// destruye la hija), como el `Unload` del juez en FormClosed.
pub struct PreviewHost {
    handler: windows::Win32::UI::Shell::IPreviewHandler,
    child: isize,
}

impl PreviewHost {
    pub fn unload(self) {
        unsafe {
            let _ = self.handler.Unload();
            DestroyWindow(self.child);
        }
    }
}

/// Intenta presentar `path` con su visor COM registrado
/// (`TryPreviewHandler` de QuickLook.cs): CLSID por extensión vía
/// AssocQueryString (ASSOCSTR_SHELLEXTENSION para IPreviewHandler),
/// inicialización con archivo o stream, ventana hija en (x,y,w,h)
/// del padre. None si no hay visor o falla cualquier paso.
pub fn try_preview_handler(
    parent: isize,
    path: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Option<PreviewHost> {
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    use windows::Win32::UI::Shell::IPreviewHandler;
    use windows::Win32::UI::Shell::PropertiesSystem::{IInitializeWithFile, IInitializeWithStream};
    let ext = std::path::Path::new(path)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    if ext.is_empty() {
        return None;
    }
    let ext_w: Vec<u16> = ext.encode_utf16().chain(std::iter::once(0)).collect();
    let extra_s = "{8895b1c6-b41f-4c1c-a562-0d564250836f}";
    let extra_w: Vec<u16> = extra_s.encode_utf16().chain(std::iter::once(0)).collect();
    let mut buf = vec![0u16; 64];
    let mut n = buf.len() as u32;
    let hr = unsafe {
        AssocQueryStringW(
            0x4,
            16,
            ext_w.as_ptr(),
            extra_w.as_ptr(),
            buf.as_mut_ptr(),
            &mut n,
        )
    };
    if hr != 0 {
        return None;
    }
    let clsid_s = String::from_utf16_lossy(&buf)
        .trim_matches('\0')
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .to_string();
    let clsid = parse_clsid(&clsid_s)?;
    let obj: windows::core::IUnknown =
        unsafe { CoCreateInstance(&clsid, None, CLSCTX_ALL) }.ok()?;
    let handler: IPreviewHandler = obj.cast().ok()?;
    let path_w: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let init_ok = if let Ok(wf) = obj.cast::<IInitializeWithFile>() {
        unsafe { wf.Initialize(PCWSTR::from_raw(path_w.as_ptr()), 0) }.is_ok()
    } else if let Ok(ws) = obj.cast::<IInitializeWithStream>() {
        let mut raw: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = unsafe {
            SHCreateStreamOnFileEx(path_w.as_ptr(), 0x40, 0, 0, std::ptr::null(), &mut raw)
        };
        if hr < 0 || raw.is_null() {
            false
        } else {
            let stream = unsafe { windows::Win32::System::Com::IStream::from_raw(raw) };
            unsafe { ws.Initialize(&stream, 0) }.is_ok()
        }
    } else {
        false
    };
    if !init_ok {
        return None;
    }
    let static_w: Vec<u16> = "STATIC".encode_utf16().chain(std::iter::once(0)).collect();
    let empty_w: Vec<u16> = vec![0u16];
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let child = unsafe {
        CreateWindowExW(
            0,
            static_w.as_ptr(),
            empty_w.as_ptr(),
            0x5000_0000, // WS_CHILD | WS_VISIBLE
            x,
            y,
            w,
            h,
            parent,
            0,
            instance,
            std::ptr::null(),
        )
    };
    if child == 0 {
        return None;
    }
    let rect = windows::Win32::Foundation::RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    };
    if unsafe { handler.SetWindow(HWND(child as *mut _), &rect) }.is_err() {
        unsafe { DestroyWindow(child) };
        return None;
    }
    if unsafe { handler.DoPreview() }.is_err() {
        unsafe {
            let _ = handler.Unload();
            DestroyWindow(child);
        }
        return None;
    }
    Some(PreviewHost { handler, child })
}

/// Parsea un CLSID "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx" (sin
/// llaves) a GUID: data1/data2/data3 son los enteros hex tal cual
/// (el struct los serializa en little-endian al comparar en memoria).
fn parse_clsid(s: &str) -> Option<windows::core::GUID> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 5 {
        return None;
    }
    let data1 = u32::from_str_radix(parts[0], 16).ok()?;
    let data2 = u16::from_str_radix(parts[1], 16).ok()?;
    let data3 = u16::from_str_radix(parts[2], 16).ok()?;
    let tail = format!("{}{}", parts[3], parts[4]);
    if tail.len() != 16 || !tail.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut data4 = [0u8; 8];
    for k in 0..8 {
        data4[k] = u8::from_str_radix(&tail[k * 2..k * 2 + 2], 16).ok()?;
    }
    Some(windows::core::GUID {
        data1,
        data2,
        data3,
        data4,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_clsid_fields() {
        let g = parse_clsid("8895b1c6-b41f-4c1c-a562-0d564250836f").unwrap();
        assert_eq!(g.data1, 0x8895b1c6);
        assert_eq!(g.data2, 0xb41f);
        assert_eq!(g.data3, 0x4c1c);
        assert_eq!(g.data4[0], 0xa5);
        assert!(parse_clsid("basura").is_none());
    }

    #[test]
    fn drop_target_reports_effect_and_keeps_dropped_files() {
        let target = register_drop_target(0, 0).expect("drop target");
        let data = create_file_drop_object(vec![r"C:\app.exe".into()]);
        let ptr = target.ptr;
        let vtbl = unsafe { &*(*(ptr as *const DropTarget)).vtbl };
        let mut effect = 0;
        assert_eq!(
            unsafe { (vtbl.drag_enter)(ptr, data, 0, DropPoint { x: 10, y: 20 }, &mut effect,) },
            S_OK
        );
        assert_eq!(effect, 4, "aplicaciones: enlace");
        assert_eq!(
            unsafe { (vtbl.drop)(ptr, data, 0, DropPoint { x: 30, y: 40 }, &mut effect,) },
            S_OK
        );
        let (files, x, y) = target.take_drop().expect("archivos soltados");
        assert_eq!(files, vec![r"C:\app.exe"]);
        assert_eq!((x, y), (30, 40));
        unsafe {
            let release = (*(*(data as *const FileDropObject)).vtbl).release;
            release(data);
        }
    }

    #[test]
    fn dropfiles_parse_roundtrip() {
        let files = vec![r"C:\a.txt".to_string(), r"D:\b c.pdf".to_string()];
        let mut bytes = dropfiles_bytes(&files);
        assert_eq!(parse_dropfiles(&bytes), files);
        bytes.splice(20..20, [0; 8]);
        bytes[..4].copy_from_slice(&28u32.to_le_bytes());
        assert_eq!(parse_dropfiles(&bytes), files);
    }

    #[test]
    fn dropfiles_bytes_layout() {
        let b = dropfiles_bytes(&["C:\\a.txt".into(), "D:\\b c.pdf".into()]);
        assert_eq!(u32::from_le_bytes(b[0..4].try_into().unwrap()), 20);
        assert_eq!(i32::from_le_bytes(b[16..20].try_into().unwrap()), 1);
        let text = String::from_utf16_lossy(
            &b[20..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect::<Vec<u16>>(),
        );
        assert_eq!(text, "C:\\a.txt\0D:\\b c.pdf\0\0");
    }

    #[test]
    fn get_data_hdrop_roundtrip() {
        let obj = create_file_drop_object(vec!["C:\\uno.txt".into()]);
        let vtbl = unsafe { &*(*(obj as *const FileDropObject)).vtbl };
        let fmt = FormatEtc {
            cf_format: CF_HDROP,
            _pad: 0,
            ptd: std::ptr::null_mut(),
            dw_aspect: DVASPECT_CONTENT,
            lindex: -1,
            tymed: TYMED_HGLOBAL,
        };
        assert_eq!(unsafe { (vtbl.query_get_data)(obj, &fmt) }, S_OK);
        let mut medium = StgMedium {
            tymed: 0,
            _pad: 0,
            h_global: 0,
            unk_for_release: std::ptr::null_mut(),
        };
        assert_eq!(unsafe { (vtbl.get_data)(obj, &fmt, &mut medium) }, S_OK);
        assert_eq!(medium.tymed, TYMED_HGLOBAL);
        assert_ne!(medium.h_global, 0);
        let ptr = unsafe { GlobalLock(medium.h_global) };
        assert!(!ptr.is_null());
        let mut text = String::new();
        unsafe {
            let mut p = ptr.add(20);
            loop {
                let u = u16::from_le_bytes([*p, *p.add(1)]);
                if u == 0 {
                    break;
                }
                text.push(char::from_u32(u as u32).unwrap_or('?'));
                p = p.add(2);
            }
            GlobalUnlock(medium.h_global);
            GlobalFree(medium.h_global);
        }
        assert_eq!(text, "C:\\uno.txt");
        assert_eq!(unsafe { (vtbl.release)(obj) }, 0);
    }
}
