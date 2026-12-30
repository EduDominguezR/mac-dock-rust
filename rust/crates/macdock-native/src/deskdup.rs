//! DXGI Desktop Duplication + D3D11 mínimo (experimento K0, T2):
//! un solo dispositivo, copia de la región del Dock a un staging
//! texture y lectura a CPU. Solo se usa desde arneses `MACDOCK_TEST_*`
//! por ahora; nada de esto corre en el runtime normal.
//! SAFETY: los objetos COM vienen del crate `windows` (RAII); los
//! punteros de `Map` se leen dentro de la región descrita por
//! `RowPitch`/`Height` del staging creado por nosotros y se desmapea
//! antes de soltar la textura.

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use windows::core::{s, w, Interface, GUID, HRESULT, PCSTR, PCWSTR};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL,
};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_BOX, D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_FLAG, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    IDXGIAdapter1, IDXGIFactory1, IDXGIOutput, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

type CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    D3D_DRIVER_TYPE,
    HMODULE,
    D3D11_CREATE_DEVICE_FLAG,
    *const D3D_FEATURE_LEVEL,
    u32,
    u32,
    *mut *mut c_void,
    *mut D3D_FEATURE_LEVEL,
    *mut *mut c_void,
) -> HRESULT;
type CreateFactory = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;

fn graphics_export(library: PCWSTR, export: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    unsafe {
        let module = LoadLibraryExW(library, None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let address = GetProcAddress(module, export);
        if address.is_none() {
            let _ = FreeLibrary(module);
        }
        // Conserva el módulo cargado mientras existan objetos COM de la API.
        address
    }
}

pub struct DeskDup {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    dup: IDXGIOutputDuplication,
    staging: Option<ID3D11Texture2D>,
    staging_w: i32,
    staging_h: i32,
}

impl DeskDup {
    pub fn create() -> Option<DeskDup> {
        static DEVICE: OnceLock<Option<CreateDevice>> = OnceLock::new();
        static FACTORY: OnceLock<Option<CreateFactory>> = OnceLock::new();
        unsafe {
            let create_device = (*DEVICE.get_or_init(|| {
                graphics_export(w!("d3d11.dll"), s!("D3D11CreateDevice"))
                    .map(|f| std::mem::transmute::<_, CreateDevice>(f))
            }))?;
            let create_factory = (*FACTORY.get_or_init(|| {
                graphics_export(w!("dxgi.dll"), s!("CreateDXGIFactory1"))
                    .map(|f| std::mem::transmute::<_, CreateFactory>(f))
            }))?;
            let mut device: Option<ID3D11Device> = None;
            let mut context: Option<ID3D11DeviceContext> = None;
            create_device(
                null_mut(),
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE(null_mut()),
                D3D11_CREATE_DEVICE_FLAG(0),
                null(),
                0,
                7,
                (&mut device as *mut Option<ID3D11Device>).cast(),
                null_mut(),
                (&mut context as *mut Option<ID3D11DeviceContext>).cast(),
            )
            .ok()
            .ok()?;
            let device = device?;
            let context = context?;
            let mut factory: Option<IDXGIFactory1> = None;
            create_factory(
                &IDXGIFactory1::IID,
                (&mut factory as *mut Option<IDXGIFactory1>).cast(),
            )
            .ok()
            .ok()?;
            let factory = factory?;
            let adapter: IDXGIAdapter1 = factory.EnumAdapters1(0).ok()?;
            let output: IDXGIOutput = adapter.EnumOutputs(0).ok()?;
            let output1: IDXGIOutput1 = output.cast().ok()?;
            let dup: IDXGIOutputDuplication = output1.DuplicateOutput(&device).ok()?;
            Some(DeskDup {
                device,
                context,
                dup,
                staging: None,
                staging_w: 0,
                staging_h: 0,
            })
        }
    }

    /// Adquiere el siguiente fotograma (timeout en ms) y copia `rect`
    /// (coords. de pantalla) a CPU como ARGB. None si no hubo fotograma
    /// nuevo en el plazo o falló la copia.
    pub fn acquire_region(
        &mut self,
        rect: (i32, i32, i32, i32),
        timeout_ms: u32,
    ) -> Option<Vec<u32>> {
        let (x0, y0, x1, y1) = rect;
        let (rw, rh) = (x1 - x0, y1 - y0);
        if rw <= 0 || rh <= 0 {
            return None;
        }
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource: Option<IDXGIResource> = None;
        let hr = unsafe {
            self.dup
                .AcquireNextFrame(timeout_ms, &mut info, &mut resource)
        };
        if let Err(e) = hr {
            if e.code() == DXGI_ERROR_WAIT_TIMEOUT {
                return None;
            }
            return None;
        }
        let resource = resource?;
        let tex: ID3D11Texture2D = resource.cast().ok()?;
        if self.staging.is_none() || self.staging_w != rw || self.staging_h != rh {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: rw as u32,
                Height: rh as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut staging: Option<ID3D11Texture2D> = None;
            unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut staging)) }.ok()?;
            self.staging = staging;
            self.staging_w = rw;
            self.staging_h = rh;
        }
        let staging = self.staging.as_ref()?;
        let out = unsafe {
            self.context.CopySubresourceRegion(
                staging,
                0,
                0,
                0,
                0,
                &tex,
                0,
                Some(&D3D11_BOX {
                    left: x0 as u32,
                    top: y0 as u32,
                    front: 0,
                    right: x1 as u32,
                    bottom: y1 as u32,
                    back: 1,
                }),
            );
            self.context.Flush();
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .ok()?;
            let pitch = mapped.RowPitch as usize;
            let mut out = Vec::with_capacity((rw as usize) * (rh as usize));
            for row in 0..rh as usize {
                let base = mapped.pData.add(row * pitch) as *const u8;
                for col in 0..rw as usize {
                    let p = base.add(col * 4);
                    let b = *p as u32;
                    let g = *p.add(1) as u32;
                    let r = *p.add(2) as u32;
                    let a = *p.add(3) as u32;
                    out.push((a << 24) | (r << 16) | (g << 8) | b);
                }
            }
            self.context.Unmap(staging, 0);
            out
        };
        let _ = resource;
        unsafe {
            let _ = self.dup.ReleaseFrame();
        }
        Some(out)
    }
}
