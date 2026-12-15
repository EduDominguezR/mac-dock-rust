//! DWM vía el crate `windows`: atributos de ventana y miniaturas de la
//! vista previa (`DockPreview.cs`). Los tipos se convierten en la frontera.

use crate::{Hwnd, Rect};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DwmQueryThumbnailSourceSize, DwmRegisterThumbnail,
    DwmSetWindowAttribute, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
    DWMWINDOWATTRIBUTE, DWM_THUMBNAIL_PROPERTIES,
};

fn to_hwnd(v: Hwnd) -> HWND {
    HWND(v as *mut std::ffi::c_void)
}
fn rect(r: Rect) -> RECT {
    RECT {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}
fn from_rect(r: RECT) -> Rect {
    Rect {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}

const DWM_TNP_RECTDESTINATION: u32 = 1;
const DWM_TNP_RECTSOURCE: u32 = 2;
const DWM_TNP_OPACITY: u32 = 4;
const DWM_TNP_VISIBLE: u32 = 8;
const DWM_TNP_SOURCECLIENTAREAONLY: u32 = 16;

/// `N.DWM_THUMBNAIL_PROPERTIES` usados por DockPreview.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThumbnailProps {
    pub dest: Rect,
    pub source: Rect,
    pub opacity: u8,
    pub visible: bool,
    pub source_client_area_only: bool,
}

pub fn dwm_set_window_attribute(hwnd: Hwnd, attribute: u32, value: i32) -> bool {
    unsafe {
        DwmSetWindowAttribute(
            to_hwnd(hwnd),
            DWMWINDOWATTRIBUTE(attribute as i32),
            &value as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        )
        .is_ok()
    }
}

pub fn dwm_get_window_attribute_i32(hwnd: Hwnd, attribute: u32) -> Option<i32> {
    let mut value: i32 = 0;
    unsafe {
        DwmGetWindowAttribute(
            to_hwnd(hwnd),
            DWMWINDOWATTRIBUTE(attribute as i32),
            &mut value as *mut i32 as *mut std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        )
        .ok()?;
    }
    Some(value)
}

pub fn dwm_get_window_attribute_rect(hwnd: Hwnd, attribute: u32) -> Option<Rect> {
    let mut r = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            to_hwnd(hwnd),
            DWMWINDOWATTRIBUTE(attribute as i32),
            &mut r as *mut RECT as *mut std::ffi::c_void,
            std::mem::size_of::<RECT>() as u32,
        )
        .ok()?;
    }
    Some(from_rect(r))
}

/// Miniatura DWM registrada (DockPreview). `Drop` la desregistra.
pub struct Thumbnail {
    handle: isize,
}

impl Thumbnail {
    pub fn register(dest: Hwnd, source: Hwnd) -> Option<Thumbnail> {
        let handle = unsafe { DwmRegisterThumbnail(to_hwnd(dest), to_hwnd(source)).ok()? };
        Some(Thumbnail { handle })
    }
    pub fn source_size(&self) -> Option<(i32, i32)> {
        let size = unsafe { DwmQueryThumbnailSourceSize(self.handle).ok()? };
        Some((size.cx, size.cy))
    }
    pub fn update(&self, props: &ThumbnailProps) {
        // Como DockPreview.cs:145: sin RECTSOURCE ni CLIENTAREAONLY salvo
        // petición expresa; fijarlos siempre desplaza la miniatura.
        let mut flags = DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE;
        if props.source_client_area_only {
            flags |= DWM_TNP_RECTSOURCE | DWM_TNP_SOURCECLIENTAREAONLY;
        }
        let dwm_props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: flags,
            rcDestination: rect(props.dest),
            rcSource: rect(props.source),
            opacity: props.opacity,
            fVisible: BOOL(props.visible as i32),
            fSourceClientAreaOnly: BOOL(props.source_client_area_only as i32),
        };
        unsafe {
            let _ = DwmUpdateThumbnailProperties(self.handle, &dwm_props);
        }
    }
}

impl Drop for Thumbnail {
    fn drop(&mut self) {
        unsafe {
            let _ = DwmUnregisterThumbnail(self.handle);
        }
    }
}
