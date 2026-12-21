//! Familias de sistema propias: powrprof (planes de energía), dxva2
//! (brillo DDC/CI), wlanapi (Wi-Fi), bthprops (Bluetooth emparejado),
//! ntdll/WNF (No molestar) y DEVMODE (frecuencia de pantalla).
//! Reemplazan los DllImport de `Saver.cs`, `SysToggles.cs`,
//! `WindowsPreferences.cs` y `Native.Display` del original.
//! OJO: `set_display_frequency` cambia el modo de vídeo; las pruebas
//! nunca lo llaman (regla del proyecto).

use crate::{wide, Guid};

fn guid(s: &str) -> Option<Guid> {
    Guid::parse(s)
}

// ---------- powrprof ----------

extern "system" {
    fn PowerGetActiveScheme(root: *const std::ffi::c_void, scheme: *mut *mut Guid) -> u32;
    fn PowerSetActiveScheme(root: *const std::ffi::c_void, scheme: *const Guid) -> u32;
    fn PowerReadACValueIndex(
        root: *const std::ffi::c_void,
        scheme: *const Guid,
        group: *const Guid,
        setting: *const Guid,
        value: *mut u32,
    ) -> u32;
    fn PowerReadDCValueIndex(
        root: *const std::ffi::c_void,
        scheme: *const Guid,
        group: *const Guid,
        setting: *const Guid,
        value: *mut u32,
    ) -> u32;
    fn PowerWriteACValueIndex(
        root: *const std::ffi::c_void,
        scheme: *const Guid,
        group: *const Guid,
        setting: *const Guid,
        value: u32,
    ) -> u32;
    fn PowerWriteDCValueIndex(
        root: *const std::ffi::c_void,
        scheme: *const Guid,
        group: *const Guid,
        setting: *const Guid,
        value: u32,
    ) -> u32;
    fn IsPwrSuspendAllowed() -> u8;
    fn IsPwrHibernateAllowed() -> u8;
    fn PowerReadPossibleValue(
        root: *const std::ffi::c_void,
        group: *const Guid,
        setting: *const Guid,
        kind: *mut u32,
        index: u32,
        value: *mut u32,
        size: *mut u32,
    ) -> u32;
    fn PowerReadFriendlyName(
        root: *const std::ffi::c_void,
        scheme: *const Guid,
        subgroup: *const Guid,
        setting: *const Guid,
        buffer: *mut u8,
        size: *mut u32,
    ) -> u32;
    fn SHChangeNotify(event_id: u32, flags: u32, item1: *const u8, item2: *const u8);
    fn LocalFree(memory: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
}

pub fn power_active_scheme() -> Option<String> {
    unsafe {
        let mut ptr: *mut Guid = std::ptr::null_mut();
        if PowerGetActiveScheme(std::ptr::null(), &mut ptr) != 0 || ptr.is_null() {
            return None;
        }
        let text = (*ptr).to_string_d();
        LocalFree(ptr as *mut std::ffi::c_void);
        Some(text)
    }
}

pub fn power_set_active_scheme(scheme: &str) -> bool {
    let Some(g) = guid(scheme) else { return false };
    unsafe { PowerSetActiveScheme(std::ptr::null(), &g) == 0 }
}

pub fn power_read_index(scheme: &str, group: &str, setting: &str, battery: bool) -> Option<u32> {
    let (s, g, st) = (guid(scheme)?, guid(group)?, guid(setting)?);
    let mut value: u32 = 0;
    let rc = unsafe {
        if battery {
            PowerReadDCValueIndex(std::ptr::null(), &s, &g, &st, &mut value)
        } else {
            PowerReadACValueIndex(std::ptr::null(), &s, &g, &st, &mut value)
        }
    };
    if rc == 0 {
        Some(value)
    } else {
        None
    }
}

pub fn power_write_index(
    scheme: &str,
    group: &str,
    setting: &str,
    battery: bool,
    value: u32,
) -> bool {
    let (Some(s), Some(g), Some(st)) = (guid(scheme), guid(group), guid(setting)) else {
        return false;
    };
    let rc = unsafe {
        if battery {
            PowerWriteDCValueIndex(std::ptr::null(), &s, &g, &st, value)
        } else {
            PowerWriteACValueIndex(std::ptr::null(), &s, &g, &st, value)
        }
    };
    rc == 0
}

pub fn power_suspend_allowed() -> bool {
    unsafe {
        // SAFETY: consulta pura de powrprof sin parámetros ni memoria prestada.
        IsPwrSuspendAllowed() != 0
    }
}
pub fn power_hibernate_allowed() -> bool {
    unsafe {
        // SAFETY: consulta pura de powrprof sin parámetros ni memoria prestada.
        IsPwrHibernateAllowed() != 0
    }
}

/// Campos de `SYSTEM_POWER_CAPABILITIES` que usa WindowsPreferences.cs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerCapabilities {
    pub lid_present: bool,
    pub video_dim_present: bool,
    pub aoac: bool,
    pub system_batteries_present: bool,
}

/// `GetPwrCapabilities` (nivel 4 de CallNtPowerInformation).
pub fn power_capabilities() -> Option<PowerCapabilities> {
    let mut buffer = [0u8; 76];
    // SAFETY: el buffer tiene el tamaño exacto de SYSTEM_POWER_CAPABILITIES.
    let rc = unsafe {
        CallNtPowerInformation(
            4,
            std::ptr::null(),
            0,
            buffer.as_mut_ptr(),
            buffer.len() as u32,
        )
    };
    if rc != 0 {
        return None;
    }
    Some(PowerCapabilities {
        lid_present: buffer[2] != 0,
        video_dim_present: buffer[10] != 0,
        aoac: buffer[20] != 0,
        system_batteries_present: buffer[30] != 0,
    })
}

/// Máscara de valores posibles (0..3) de un ajuste de energía (`PowerReadPossibleValue`).
pub fn power_possible_value_mask(group: &str, setting: &str) -> i32 {
    let (Some(g), Some(st)) = (guid(group), guid(setting)) else {
        return 0;
    };
    let mut mask = 0i32;
    for index in 0..16u32 {
        let mut kind: u32 = 0;
        let mut value: u32 = 0;
        let mut size: u32 = 4;
        // SAFETY: punteros válidos a locales; powrprof solo escribe en kind/value/size.
        let rc = unsafe {
            PowerReadPossibleValue(
                std::ptr::null(),
                &g,
                &st,
                &mut kind,
                index,
                &mut value,
                &mut size,
            )
        };
        if rc != 0 {
            break;
        }
        if kind == 4 && size == 4 && value <= 3 {
            mask |= 1 << value;
        }
    }
    mask
}

/// Nombre localizado del plan de energía (`PowerReadFriendlyName`).
pub fn power_friendly_name(scheme: &str) -> Option<String> {
    let g = guid(scheme)?;
    let mut size: u32 = 0;
    // SAFETY: primera llamada de sondeo con buffer nulo; solo escribe el tamaño.
    let rc = unsafe {
        PowerReadFriendlyName(
            std::ptr::null(),
            &g,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if (rc != 0 && rc != 234) || !(2..=4096).contains(&size) {
        return None;
    }
    let mut bytes = vec![0u8; size as usize];
    // SAFETY: el buffer tiene el tamaño pedido por la primera llamada.
    let rc = unsafe {
        PowerReadFriendlyName(
            std::ptr::null(),
            &g,
            std::ptr::null(),
            std::ptr::null(),
            bytes.as_mut_ptr(),
            &mut size,
        )
    };
    if rc != 0 || size as usize > bytes.len() {
        return None;
    }
    let words: Vec<u16> = bytes[..size as usize]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    let name: String = String::from_utf16_lossy(&words);
    let name = name.trim_end_matches('\0').to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// `SHChangeNotify(SHCNE_ASSOCCHANGED)`: refresca iconos/asociaciones del shell.
pub fn sh_change_notify_associations() {
    // SAFETY: notificación global sin punteros ni memoria prestada.
    unsafe {
        SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
    }
}

// ---------- dxva2 (brillo) ----------

#[repr(C)]
#[derive(Clone)]
struct PhysicalMonitor {
    handle: isize,
    description: [u16; 128],
}

extern "system" {
    fn GetNumberOfPhysicalMonitorsFromHMONITOR(monitor: isize, count: *mut u32) -> i32;
    fn GetPhysicalMonitorsFromHMONITOR(
        monitor: isize,
        count: u32,
        monitors: *mut PhysicalMonitor,
    ) -> i32;
    fn DestroyPhysicalMonitors(count: u32, monitors: *const PhysicalMonitor) -> i32;
    fn GetMonitorBrightness(monitor: isize, min: *mut u32, current: *mut u32, max: *mut u32)
        -> i32;
    fn SetMonitorBrightness(monitor: isize, brightness: u32) -> i32;
}

/// (mínimo, actual, máximo) de brillo de cada monitor físico del HMONITOR.
pub fn monitor_brightness(hmonitor: isize) -> Vec<(u32, u32, u32)> {
    unsafe {
        let mut count: u32 = 0;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmonitor, &mut count) == 0 || count == 0 {
            return Vec::new();
        }
        let mut mons = vec![
            PhysicalMonitor {
                handle: 0,
                description: [0; 128]
            };
            count as usize
        ];
        if GetPhysicalMonitorsFromHMONITOR(hmonitor, count, mons.as_mut_ptr()) == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for mon in &mons {
            let (mut min, mut cur, mut max) = (0u32, 0u32, 0u32);
            if GetMonitorBrightness(mon.handle, &mut min, &mut cur, &mut max) != 0 {
                out.push((min, cur, max));
            }
        }
        DestroyPhysicalMonitors(count, mons.as_ptr());
        out
    }
}

/// Objetivo DDC para un monitor (`TrySetHardware` del juez): escala
/// `value` (clamp 0,10..=1) entre min/max; rango inválido → 0..100.
pub fn ddc_target(min: u32, max: u32, value: f32) -> u32 {
    let (min, max) = if max <= min { (0, 100) } else { (min, max) };
    let v = value.clamp(0.10, 1.0) as f64;
    (min as f64 + (max - min) as f64 * v).round_ties_even() as u32
}

/// Fija el brillo DDC/CI en TODOS los monitores físicos del HMONITOR,
/// cada uno con su propio min/max (`TrySetHardware` del juez);
/// true si alguno respondió.
pub fn set_monitors_brightness(hmonitor: isize, value: f32) -> bool {
    unsafe {
        let mut count: u32 = 0;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmonitor, &mut count) == 0 || count == 0 {
            return false;
        }
        let mut mons = vec![
            PhysicalMonitor {
                handle: 0,
                description: [0; 128]
            };
            count as usize
        ];
        if GetPhysicalMonitorsFromHMONITOR(hmonitor, count, mons.as_mut_ptr()) == 0 {
            return false;
        }
        let mut ok = false;
        for mon in &mons {
            let (mut min, mut cur, mut max) = (0u32, 50u32, 100u32);
            let _ = GetMonitorBrightness(mon.handle, &mut min, &mut cur, &mut max);
            let target = ddc_target(min, max, value);
            if SetMonitorBrightness(mon.handle, target) != 0 {
                ok = true;
            }
        }
        DestroyPhysicalMonitors(count, mons.as_ptr());
        ok
    }
}

// ---------- DEVMODE / frecuencia ----------

#[repr(C)]
#[derive(Clone, Copy)]
struct DevModeW {
    dm_device_name: [u16; 32],
    dm_spec_version: i16,
    dm_driver_version: i16,
    dm_size: i16,
    dm_driver_extra: i16,
    dm_fields: i32,
    dm_position_x: i32,
    dm_position_y: i32,
    dm_display_orientation: i32,
    dm_display_fixed_output: i32,
    dm_color: i16,
    dm_duplex: i16,
    dm_y_resolution: i16,
    dm_ttoption: i16,
    dm_collate: i16,
    dm_form_name: [u16; 32],
    dm_log_pixels: i16,
    dm_bits_per_pel: i32,
    dm_pels_width: i32,
    dm_pels_height: i32,
    dm_display_flags: i32,
    dm_display_frequency: i32,
    dm_icm_method: i32,
    dm_icm_intent: i32,
    dm_media_type: i32,
    dm_dither_type: i32,
    dm_reserved1: i32,
    dm_reserved2: i32,
    dm_panning_width: i32,
    dm_panning_height: i32,
}

extern "system" {
    fn EnumDisplaySettingsW(device: *const u16, mode: i32, devmode: *mut DevModeW) -> i32;
    fn ChangeDisplaySettingsExW(
        device: *const u16,
        devmode: *const DevModeW,
        hwnd: isize,
        flags: u32,
        param: *mut std::ffi::c_void,
    ) -> i32;
}

fn new_devmode() -> DevModeW {
    // SAFETY: ceros son un DEVMODE válido; dm_size se fija tras crearla.
    let mut d: DevModeW = unsafe { std::mem::zeroed() };
    d.dm_size = std::mem::size_of::<DevModeW>() as i16;
    d
}

pub fn display_frequency(device: Option<&str>) -> Option<i32> {
    let w = device.map(wide);
    let mut dm = new_devmode();
    let ok = unsafe {
        EnumDisplaySettingsW(
            w.as_deref().map_or(std::ptr::null(), |s| s.as_ptr()),
            -1,
            &mut dm,
        ) != 0
    };
    if ok {
        Some(dm.dm_display_frequency)
    } else {
        None
    }
}

/// Frecuencias disponibles con la resolución actual (`Display.Rates`).
pub fn display_rates(device: Option<&str>) -> Vec<i32> {
    let w = device.map(wide);
    let ptr = w.as_deref().map_or(std::ptr::null(), |s| s.as_ptr());
    unsafe {
        let mut cur = new_devmode();
        if EnumDisplaySettingsW(ptr, -1, &mut cur) == 0 {
            return Vec::new();
        }
        let mut rates: Vec<i32> = Vec::new();
        let mut i = 0;
        loop {
            let mut dm = new_devmode();
            if EnumDisplaySettingsW(ptr, i, &mut dm) == 0 {
                break;
            }
            if dm.dm_pels_width == cur.dm_pels_width
                && dm.dm_pels_height == cur.dm_pels_height
                && dm.dm_bits_per_pel == cur.dm_bits_per_pel
                && dm.dm_display_frequency > 1
                && !rates.contains(&dm.dm_display_frequency)
            {
                rates.push(dm.dm_display_frequency);
            }
            i += 1;
        }
        rates.sort_unstable();
        rates
    }
}

/// Cambia la frecuencia (DMfld_DISPLAY_FREQUENCY). ⚠ Nunca en pruebas.
pub fn set_display_frequency(device: Option<&str>, hz: i32) -> bool {
    let w = device.map(wide);
    let ptr = w.as_deref().map_or(std::ptr::null(), |s| s.as_ptr());
    unsafe {
        let mut dm = new_devmode();
        if EnumDisplaySettingsW(ptr, -1, &mut dm) == 0 {
            return false;
        }
        if dm.dm_display_frequency == hz {
            return true;
        }
        dm.dm_display_frequency = hz;
        dm.dm_fields = 0x0040_0000;
        ChangeDisplaySettingsExW(ptr, &dm, 0, 0, std::ptr::null_mut()) == 0
    }
}

// ---------- wlanapi ----------

#[repr(C)]
#[derive(Clone, Copy)]
struct WlanInterfaceInfo {
    guid: Guid,
    description: [u16; 256],
    state: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AvailableNetwork {
    profile: [u16; 256],
    ssid_length: u32,
    ssid: [u8; 32],
    bss_type: i32,
    bssids: u32,
    connectable: u32,
    reason: u32,
    phy_count: u32,
    phy_types: [u32; 8],
    more_phy: u32,
    signal: u32,
    security: u32,
    auth: u32,
    cipher: u32,
    flags: u32,
    reserved: u32,
}

#[derive(Clone, Debug)]
pub struct WifiInterface {
    pub guid: String,
    pub description: String,
    pub state: i32,
}

#[derive(Clone, Debug)]
pub struct WifiNetwork {
    pub profile: String,
    pub ssid: String,
    pub signal: u32,
    pub security: u32,
    pub connectable: bool,
    pub connected: bool,
    pub has_profile: bool,
}

extern "system" {
    fn WlanOpenHandle(
        version: u32,
        reserved: *const std::ffi::c_void,
        negotiated: *mut u32,
        handle: *mut isize,
    ) -> u32;
    fn WlanCloseHandle(handle: isize, reserved: *const std::ffi::c_void) -> u32;
    fn WlanEnumInterfaces(
        handle: isize,
        reserved: *const std::ffi::c_void,
        list: *mut *mut std::ffi::c_void,
    ) -> u32;
    fn WlanFreeMemory(memory: *const std::ffi::c_void);
    fn WlanScan(
        handle: isize,
        guid: *const Guid,
        ssid: *const std::ffi::c_void,
        data: *const std::ffi::c_void,
        reserved: *mut std::ffi::c_void,
    ) -> u32;
    fn WlanGetAvailableNetworkList(
        handle: isize,
        guid: *const Guid,
        flags: u32,
        reserved: *const std::ffi::c_void,
        list: *mut *mut std::ffi::c_void,
    ) -> u32;
    fn WlanRegisterNotification(
        handle: isize,
        source: u32,
        ignore_duplicate: i32,
        callback: Option<unsafe extern "system" fn(*const WlanNotificationData, usize)>,
        context: usize,
        reserved: *const std::ffi::c_void,
        previous: *mut u32,
    ) -> u32;
    fn WlanConnect(
        handle: isize,
        guid: *const Guid,
        connection: *const WlanConnection,
        reserved: *mut std::ffi::c_void,
    ) -> u32;
    fn GetLastError() -> u32;
    fn WlanQueryInterface(
        handle: isize,
        guid: *const Guid,
        opcode: u32,
        reserved: *mut std::ffi::c_void,
        data_size: *mut u32,
        data: *mut *mut std::ffi::c_void,
        memory: *mut *mut std::ffi::c_void,
    ) -> u32;
}

#[repr(C)]
struct WlanConnection {
    mode: i32,
    profile: *const u16,
    ssid: *mut std::ffi::c_void,
    bssid_list: *mut std::ffi::c_void,
    bss_type: i32,
    flags: u32,
}

pub struct WlanHandle {
    handle: isize,
}

impl WlanHandle {
    pub fn open() -> Option<WlanHandle> {
        let mut negotiated: u32 = 0;
        let mut handle: isize = 0;
        let rc = unsafe { WlanOpenHandle(2, std::ptr::null(), &mut negotiated, &mut handle) };
        if rc == 0 && handle != 0 {
            Some(WlanHandle { handle })
        } else {
            None
        }
    }

    pub fn interfaces(&self) -> Vec<WifiInterface> {
        unsafe {
            let mut list: *mut std::ffi::c_void = std::ptr::null_mut();
            if WlanEnumInterfaces(self.handle, std::ptr::null(), &mut list) != 0 || list.is_null() {
                return Vec::new();
            }
            let count = *(list as *const u32) as usize;
            let base = (list as *const u8).add(8) as *const WlanInterfaceInfo;
            let mut out = Vec::new();
            for i in 0..count {
                let info = &*base.add(i);
                out.push(WifiInterface {
                    guid: info.guid.to_string_d(),
                    description: String::from_utf16_lossy(&info.description)
                        .trim_end_matches('\0')
                        .to_string(),
                    state: info.state,
                });
            }
            WlanFreeMemory(list);
            out
        }
    }

    /// SSID de la red conectada (`WLAN_OPCODE_CURRENT_CONNECTION`):
    /// Saver.GetNetworkInfo lee el nombre de la Wi-Fi activa así.
    pub fn connected_ssid(&self, interface_guid: &str) -> Option<String> {
        let g = guid(interface_guid)?;
        let mut size: u32 = 0;
        let mut data: *mut std::ffi::c_void = std::ptr::null_mut();
        let rc = unsafe {
            WlanQueryInterface(
                self.handle,
                &g,
                7,
                std::ptr::null_mut(),
                &mut size,
                &mut data,
                std::ptr::null_mut(),
            )
        };
        if rc != 0 || data.is_null() || size < 556 {
            return None;
        }
        let ssid = unsafe {
            // WLAN_CONNECTION_ATTRIBUTES: wlanState@0, profileName[257]@4
            // (514 bytes), Ssid alineado@520: uSsidLength@520, ucSSID@524.
            let base = data as *const u8;
            let len = u32::from_le_bytes([
                *base.add(520),
                *base.add(521),
                *base.add(522),
                *base.add(523),
            ]) as usize;
            if len == 0 || len > 32 || size < 524 + len as u32 {
                WlanFreeMemory(data);
                return None;
            }
            let bytes = std::slice::from_raw_parts(base.add(524), len);
            String::from_utf8_lossy(bytes).into_owned()
        };
        unsafe {
            WlanFreeMemory(data);
        }
        Some(ssid)
    }

    pub fn scan(&self, interface_guid: &str) -> bool {
        let Some(g) = guid(interface_guid) else {
            return false;
        };
        unsafe {
            WlanScan(
                self.handle,
                &g,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
            ) == 0
        }
    }

    pub fn available_networks(&self, interface_guid: &str) -> Result<Vec<WifiNetwork>, u32> {
        let Some(g) = guid(interface_guid) else {
            return Ok(Vec::new());
        };
        unsafe {
            let mut list: *mut std::ffi::c_void = std::ptr::null_mut();
            let rc = WlanGetAvailableNetworkList(self.handle, &g, 0, std::ptr::null(), &mut list);
            if rc != 0 {
                return Err(rc);
            }
            if list.is_null() {
                return Ok(Vec::new());
            }
            let count = *(list as *const u32) as usize;
            let base = (list as *const u8).add(8) as *const AvailableNetwork;
            let mut out = Vec::new();
            for i in 0..count {
                let n = &*base.add(i);
                let ssid_len = (n.ssid_length as usize).min(32);
                out.push(WifiNetwork {
                    profile: String::from_utf16_lossy(&n.profile)
                        .trim_end_matches('\0')
                        .to_string(),
                    ssid: String::from_utf8_lossy(&n.ssid[..ssid_len])
                        .trim_matches('\0')
                        .trim()
                        .to_string(),
                    signal: n.signal,
                    security: n.security,
                    connectable: n.connectable != 0,
                    connected: (n.flags & 1) != 0,
                    has_profile: (n.flags & 2) != 0,
                });
            }
            WlanFreeMemory(list);
            Ok(out)
        }
    }
}

impl Drop for WlanHandle {
    fn drop(&mut self) {
        unsafe {
            WlanCloseHandle(self.handle, std::ptr::null());
        }
    }
}

/// Red Wi-Fi visible con perfil guardado (`SavedWifi.Profile`).
#[derive(Clone, Debug, PartialEq)]
pub struct WifiProfile {
    pub adapter: String,
    pub name: String,
    pub profile_name: Option<String>,
    pub signal: u32,
    pub connected: bool,
}

#[repr(C)]
struct WlanNotificationData {
    source: u32,
    code: u32,
    interface_guid: Guid,
    client_handle: isize,
    data: *const std::ffi::c_void,
    data_size: u32,
}

static WLAN_SCAN_STATUS: std::sync::Mutex<Vec<(Guid, u32)>> = std::sync::Mutex::new(Vec::new());

unsafe extern "system" fn wlan_scan_notify(data: *const WlanNotificationData, _context: usize) {
    if data.is_null() {
        return;
    }
    let d = &*data;
    // WLAN_NOTIFICATION_SOURCE_ACM=8; SCAN_COMPLETE=7, SCAN_FAIL=8.
    if d.source != 8 || (d.code != 7 && d.code != 8) {
        return;
    }
    let status = if d.code == 7 {
        0
    } else if d.data_size >= 4 && !d.data.is_null() {
        *(d.data as *const u32)
    } else {
        1
    };
    if let Ok(mut done) = WLAN_SCAN_STATUS.lock() {
        if let Some(e) = done.iter_mut().find(|(g, _)| *g == d.interface_guid) {
            e.1 = status;
        } else {
            done.push((d.interface_guid, status));
        }
    }
}

/// `SavedWifi.Read`: perfiles visibles agrupados por SSID.
pub fn wifi_profiles() -> Result<Vec<WifiProfile>, u32> {
    let Some(w) = WlanHandle::open() else {
        return Err(5);
    };
    let ifaces = w.interfaces();
    if ifaces.is_empty() {
        return Ok(Vec::new());
    }
    if let Ok(mut done) = WLAN_SCAN_STATUS.lock() {
        done.clear();
    }
    let mut previous = 0u32;
    let registered = unsafe {
        WlanRegisterNotification(
            w.handle,
            8,
            0,
            Some(wlan_scan_notify),
            0,
            std::ptr::null(),
            &mut previous,
        ) == 0
    };
    let mut pending: Vec<Guid> = Vec::new();
    for iface in &ifaces {
        let rc = match guid(&iface.guid) {
            Some(g) => unsafe {
                WlanScan(
                    w.handle,
                    &g,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                )
            },
            None => 5,
        };
        if rc == 5 {
            if registered {
                unsafe {
                    WlanRegisterNotification(
                        w.handle,
                        0,
                        0,
                        None,
                        0,
                        std::ptr::null(),
                        &mut previous,
                    );
                }
            }
            return Err(5);
        }
        if rc == 0 {
            if let Some(g) = guid(&iface.guid) {
                pending.push(g);
            }
        }
    }
    if registered && !pending.is_empty() {
        let started = std::time::Instant::now();
        for id in &pending {
            let mut status = 1460u32;
            while started.elapsed().as_millis() < 4000 {
                if let Ok(done) = WLAN_SCAN_STATUS.lock() {
                    if let Some((_, s)) = done.iter().find(|(g, _)| g == id) {
                        status = *s;
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            if status == 5 {
                unsafe {
                    WlanRegisterNotification(
                        w.handle,
                        0,
                        0,
                        None,
                        0,
                        std::ptr::null(),
                        &mut previous,
                    );
                }
                return Err(5);
            }
        }
        unsafe {
            WlanRegisterNotification(w.handle, 0, 0, None, 0, std::ptr::null(), &mut previous);
        }
    }
    let mut map: Vec<(String, WifiProfile)> = Vec::new();
    let mut first_err: Option<u32> = None;
    let mut fatal: Option<u32> = None;
    for iface in &ifaces {
        let networks = match w.available_networks(&iface.guid) {
            Ok(n) => n,
            Err(e) => {
                if e == 5 || ifaces.len() == 1 {
                    fatal = Some(e);
                    break;
                }
                if first_err.is_none() {
                    first_err = Some(e);
                }
                continue;
            }
        };
        for n in networks {
            if n.ssid.is_empty() || n.ssid.len() > 32 {
                continue;
            }
            let key = n.ssid.clone();
            let pos = match map.iter().position(|(k, _)| *k == key) {
                Some(i) => i,
                None => {
                    map.push((
                        key,
                        WifiProfile {
                            adapter: String::new(),
                            name: n.ssid.clone(),
                            profile_name: None,
                            signal: 0,
                            connected: false,
                        },
                    ));
                    map.len() - 1
                }
            };
            let row = &mut map[pos].1;
            if n.has_profile
                && !n.profile.is_empty()
                && (row.profile_name.is_none()
                    || n.connected
                    || (!row.connected && n.signal >= row.signal))
            {
                row.adapter = iface.guid.clone();
                row.profile_name = Some(n.profile.clone());
            }
            row.connected |= n.connected;
            row.signal = row.signal.max(n.signal.min(100));
        }
    }
    if let Some(e) = fatal {
        return Err(e);
    }
    let _ = first_err;
    Ok(map.into_iter().map(|(_, p)| p).collect())
}

/// `SavedWifi.Connect`: WlanConnect al perfil guardado del adaptador.
pub fn wifi_connect(adapter: &str, profile_name: &str) -> bool {
    let Some(w) = WlanHandle::open() else {
        return false;
    };
    let Some(g) = guid(adapter) else {
        return false;
    };
    let profile = wide(profile_name);
    let conn = WlanConnection {
        mode: 0,
        profile: profile.as_ptr(),
        ssid: std::ptr::null_mut(),
        bssid_list: std::ptr::null_mut(),
        bss_type: 3,
        flags: 0,
    };
    unsafe { WlanConnect(w.handle, &g, &conn, std::ptr::null_mut()) == 0 }
}

/// `SavedWifi.LocationDenied`: consentimiento de ubicación en HKCU/HKLM.
pub fn location_denied() -> bool {
    const KEY: &str =
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location";
    if let Some(v) = crate::registry::read_hkcu_string(KEY, "Value") {
        if v.eq_ignore_ascii_case("Deny") {
            return true;
        }
    }
    if let Some((kind, buf)) = crate::registry::read_hklm_value_raw(KEY, "Value") {
        if kind == 1 && buf.len() >= 2 {
            let words: Vec<u16> = buf
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .take_while(|w| *w != 0)
                .collect();
            if String::from_utf16_lossy(&words).eq_ignore_ascii_case("Deny") {
                return true;
            }
        }
    }
    false
}

// ---------- bthprops (Bluetooth emparejado) ----------

#[repr(C)]
struct BluetoothSearch {
    size: i32,
    authenticated: i32,
    remembered: i32,
    unknown: i32,
    connected: i32,
    inquiry: i32,
    timeout: u8,
    _pad: [u8; 3],
    radio: isize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct BluetoothTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}
#[repr(C)]
struct BluetoothDevice {
    size: i32,
    _pad: u32,
    address: u64,
    class: u32,
    connected: i32,
    remembered: i32,
    authenticated: i32,
    last_seen: BluetoothTime,
    last_used: BluetoothTime,
    name: [u16; 248],
}

#[derive(Clone, Debug)]
pub struct PairedBluetooth {
    pub name: String,
    pub address: u64,
    pub connected: bool,
    pub remembered: bool,
    pub authenticated: bool,
}

extern "system" {
    fn BluetoothFindFirstDevice(
        search: *mut BluetoothSearch,
        device: *mut BluetoothDevice,
    ) -> isize;
    fn BluetoothFindNextDevice(handle: isize, device: *mut BluetoothDevice) -> i32;
    fn BluetoothFindDeviceClose(handle: isize) -> i32;
}

/// Dispositivos Bluetooth cercanos clásicos (`ReadNearbyBluetooth`).
pub fn nearby_bluetooth_devices() -> Result<Vec<PairedBluetooth>, u32> {
    unsafe {
        let mut search = BluetoothSearch {
            size: std::mem::size_of::<BluetoothSearch>() as i32,
            authenticated: 0,
            remembered: 0,
            unknown: 1,
            connected: 0,
            inquiry: 1,
            timeout: 4,
            _pad: [0; 3],
            radio: 0,
        };
        let mut device = BluetoothDevice {
            size: std::mem::size_of::<BluetoothDevice>() as i32,
            _pad: 0,
            address: 0,
            class: 0,
            connected: 0,
            remembered: 0,
            authenticated: 0,
            last_seen: BluetoothTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            },
            last_used: BluetoothTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            },
            name: [0; 248],
        };
        let handle = BluetoothFindFirstDevice(&mut search, &mut device);
        if handle == 0 || handle == -1 {
            let err = GetLastError();
            if err == 259 || err == 1168 || handle == -1 {
                return Ok(Vec::new());
            }
            return Err(err);
        }
        let mut out = Vec::new();
        let mut seen: Vec<u64> = Vec::new();
        loop {
            if device.authenticated == 0
                && device.remembered == 0
                && !seen.contains(&device.address)
            {
                seen.push(device.address);
                let mut name = String::from_utf16_lossy(&device.name)
                    .trim_end_matches('\0')
                    .trim()
                    .to_string();
                if name.is_empty() {
                    name = "Dispositivo sin nombre".to_string();
                }
                out.push(PairedBluetooth {
                    name,
                    address: device.address,
                    connected: device.connected != 0,
                    remembered: false,
                    authenticated: false,
                });
            }
            if BluetoothFindNextDevice(handle, &mut device) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(handle);
        Ok(out)
    }
}

/// Dispositivos Bluetooth emparejados/recodados (`SysToggles`).
pub fn paired_bluetooth_devices() -> Vec<PairedBluetooth> {
    unsafe {
        let mut search = BluetoothSearch {
            size: std::mem::size_of::<BluetoothSearch>() as i32,
            authenticated: 0,
            remembered: 0,
            unknown: 0,
            connected: 0,
            inquiry: 0,
            timeout: 0,
            _pad: [0; 3],
            radio: 0,
        };
        let mut device = BluetoothDevice {
            size: std::mem::size_of::<BluetoothDevice>() as i32,
            _pad: 0,
            address: 0,
            class: 0,
            connected: 0,
            remembered: 0,
            authenticated: 0,
            last_seen: BluetoothTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            },
            last_used: BluetoothTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            },
            name: [0; 248],
        };
        let handle = BluetoothFindFirstDevice(&mut search, &mut device);
        if handle == 0 || handle == -1 {
            return Vec::new();
        }
        let mut out = Vec::new();
        loop {
            out.push(PairedBluetooth {
                name: String::from_utf16_lossy(&device.name)
                    .trim_end_matches('\0')
                    .trim()
                    .to_string(),
                address: device.address,
                connected: device.connected != 0,
                remembered: device.remembered != 0,
                authenticated: device.authenticated != 0,
            });
            if BluetoothFindNextDevice(handle, &mut device) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(handle);
        out
    }
}

// ---------- Acciones de energía (WindowsPowerBackend) ----------

extern "system" {
    fn LockWorkStation() -> i32;
    fn SetSuspendState(hibernate: i32, force_critical: i32, disable_wake: i32) -> i32;
    fn ExitWindowsEx(flags: u32, reason: u32) -> i32;
    fn CallNtPowerInformation(
        level: i32,
        input: *const std::ffi::c_void,
        input_size: u32,
        output: *mut u8,
        output_size: u32,
    ) -> i32;
}

pub fn lock_work_station() -> bool {
    unsafe { LockWorkStation() != 0 }
}

/// Suspensión sin hibernar: SetSuspendState(false,false,false), como el original.
pub fn set_suspend_state() -> bool {
    unsafe { SetSuspendState(0, 0, 0) != 0 }
}

pub const EWX_LOGOFF: u32 = 0x0000_0000;
pub const EWX_SHUTDOWN: u32 = 0x0000_0001;
pub const EWX_REBOOT: u32 = 0x0000_0002;
pub const EWX_POWEROFF: u32 = 0x0000_0008;

pub fn exit_windows_ex(flags: u32) -> bool {
    if !crate::win32::enable_token_privilege("SeShutdownPrivilege") {
        return false;
    }
    unsafe { ExitWindowsEx(flags, 0) != 0 }
}

/// S3 o AoAc: bytes 5 y 20 de SYSTEM_POWER_CAPABILITIES (nivel 4).
/// Si la consulta falla se devuelve true, igual que el original.
pub fn sleep_supported() -> bool {
    let mut buffer = [0u8; 256];
    let rc = unsafe { CallNtPowerInformation(4, std::ptr::null(), 0, buffer.as_mut_ptr(), 256) };
    if rc != 0 {
        return true;
    }
    buffer[5] != 0 || buffer[20] != 0
}

// ---------- Batería del sistema (GetSystemPowerStatus) ----------

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SystemPowerStatus {
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
    battery_life_time: u32,
    battery_full_life_time: u32,
}

extern "system" {
    fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
}

/// (percent, charging, present): percent 255 = desconocido (se devuelve 0-100 si hay batería).
pub fn system_battery() -> Option<(i32, bool, bool)> {
    let mut status = SystemPowerStatus::default();
    if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
        return None;
    }
    let present = status.battery_flag & 0x80 == 0 && status.battery_flag != 255;
    let percent = if status.battery_life_percent <= 100 {
        status.battery_life_percent as i32
    } else {
        -1
    };
    Some((percent, status.ac_line_status == 1, present))
}

// ---------- App Nap (Saver.cs:13-89): EcoQoS con batería ----------

/// `NeverNap` del juez: por nombre de archivo, sin importar la ruta.
const NEVER_NAP: &[&str] = &[
    "explorer.exe",
    "macdock.exe",
    "spotify.exe",
    "obs64.exe",
    "obs32.exe",
    "zoom.exe",
    "teams.exe",
    "ms-teams.exe",
    "discord.exe",
    "vlc.exe",
    "wmplayer.exe",
    "music.ui.exe",
    "audacity.exe",
    "steam.exe",
    "steamwebhelper.exe",
    "windowsterminal.exe",
    "openconsole.exe",
    "conhost.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "docker desktop.exe",
    "com.docker.backend.exe",
    "vmmem.exe",
    "surfshark.exe",
    "taskmgr.exe",
    "dwm.exe",
];

fn nap_base_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Destinos de `AppNap.Update`: rutas de ventana (en minúsculas)
/// menos NeverNap (por basename), la app en primer plano y las
/// que están sonando. Puro para poder probarlo.
fn plan_app_nap_targets(
    app_exes: &[String],
    fg_exe: &str,
    audible_exes: &[String],
) -> std::collections::HashSet<String> {
    let audible: std::collections::HashSet<String> =
        audible_exes.iter().map(|p| p.to_lowercase()).collect();
    let mut targets = std::collections::HashSet::new();
    for exe in app_exes {
        if exe.is_empty() {
            continue;
        }
        let base = nap_base_name(exe).to_lowercase();
        if NEVER_NAP.contains(&base.as_str()) {
            continue;
        }
        if exe.eq_ignore_ascii_case(fg_exe) {
            continue;
        }
        let key = exe.to_lowercase();
        if audible.contains(&key) {
            continue;
        }
        targets.insert(key);
    }
    targets
}

/// Estado AppNap (pid -> ruta frenada). Solo actúa si el Dock lo
/// activa con `AppNap=1` y batería; en cualquier otro caso despierta
/// lo que tuviera frenado, igual que `UpdateNap` del juez.
pub struct AppNap {
    napped: std::collections::HashMap<u32, String>,
}

impl Default for AppNap {
    fn default() -> Self {
        Self::new()
    }
}

impl AppNap {
    pub fn new() -> Self {
        AppNap {
            napped: std::collections::HashMap::new(),
        }
    }

    pub fn count(&self) -> usize {
        self.napped.len()
    }

    /// Transición con backend inyectable (tests sin tocar procesos
    /// reales): frena los destinos nuevos, despierta los que salen
    /// de la lista pero siguen vivos, y olvida los muertos.
    fn update_with<F: FnMut(u32, bool) -> bool>(
        &mut self,
        app_exes: &[String],
        fg_exe: &str,
        audible_exes: &[String],
        processes: &[(u32, String)],
        setter: &mut F,
    ) {
        let targets = plan_app_nap_targets(app_exes, fg_exe, audible_exes);
        let mut keep: std::collections::HashMap<u32, String> = Default::default();
        for (pid, path) in processes {
            if path.is_empty() || !targets.contains(&path.to_lowercase()) {
                continue;
            }
            if !self.napped.contains_key(pid) {
                setter(*pid, true);
            }
            keep.insert(*pid, path.clone());
        }
        let alive: std::collections::HashSet<u32> = processes.iter().map(|(pid, _)| *pid).collect();
        for pid in self.napped.keys() {
            if !keep.contains_key(pid) && alive.contains(pid) {
                setter(*pid, false);
            }
        }
        self.napped = keep;
    }

    fn wake_all_with<F: FnMut(u32, bool) -> bool>(&mut self, setter: &mut F) {
        for pid in self.napped.keys() {
            setter(*pid, false);
        }
        self.napped.clear();
    }

    /// Rutas (minúsculas, sin duplicar) de las ventanas visibles
    /// top-level ajenas, como `windowExes` de `RefreshRunning`.
    fn window_app_exes() -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let my_pid = std::process::id();
        crate::win32::enum_windows(|h| {
            if !crate::win32::is_window_visible(h) {
                return true;
            }
            let pid = crate::win32::window_process_id(h);
            if pid == 0 || pid == my_pid {
                return true;
            }
            if crate::win32::window_owner(h).is_some() {
                return true;
            }
            if crate::win32::get_window_long_ptr(h, -20) as i32 & 0x80 != 0 {
                return true;
            }
            if crate::win32::window_text(h).is_empty() {
                return true;
            }
            if crate::dwm::dwm_get_window_attribute_i32(h, 14).unwrap_or(0) != 0 {
                return true;
            }
            let Some(path) = crate::win32::process_path(pid) else {
                return true;
            };
            if path.is_empty() {
                return true;
            }
            if path.to_lowercase().ends_with("\\explorer.exe")
                && crate::win32::class_name(h) != "CabinetWClass"
            {
                return true;
            }
            if !out.iter().any(|p| p.eq_ignore_ascii_case(&path)) {
                out.push(path);
            }
            true
        });
        out
    }

    /// `AppNap.Update` completo: procesos con su ruta, audibles por
    /// `active_audio_pids`, primer plano por ventana activa.
    pub fn update(&mut self) {
        let processes: Vec<(u32, String)> = crate::win32::process_list()
            .into_iter()
            .map(|(pid, _)| (pid, crate::win32::process_path(pid).unwrap_or_default()))
            .collect();
        let path_of: std::collections::HashMap<u32, String> = processes.iter().cloned().collect();
        let mut audible_exes: Vec<String> = Vec::new();
        for pid in active_audio_pids() {
            if let Some(path) = path_of.get(&pid) {
                if !path.is_empty() {
                    audible_exes.push(path.clone());
                }
            }
        }
        let fg = crate::win32::foreground_window();
        let fg_pid = crate::win32::window_process_id(fg);
        let fg_exe = path_of.get(&fg_pid).cloned().unwrap_or_default();
        let app_exes = Self::window_app_exes();
        self.update_with(
            &app_exes,
            &fg_exe,
            &audible_exes,
            &processes,
            &mut crate::win32::set_process_eco,
        );
    }

    pub fn wake_all(&mut self) {
        self.wake_all_with(&mut crate::win32::set_process_eco);
    }
}

// ---------- ntdll/WNF: No molestar ----------

extern "system" {
    fn NtQueryWnfStateData(
        name: *mut u64,
        type_id: *const std::ffi::c_void,
        scope: *const std::ffi::c_void,
        stamp: *mut u32,
        buffer: *mut u8,
        size: *mut u32,
    ) -> i32;
    fn NtUpdateWnfStateData(
        name: *mut u64,
        buffer: *const u8,
        len: i32,
        type_id: *const std::ffi::c_void,
        scope: *const std::ffi::c_void,
        matching_stamp: u32,
        check_stamp: u32,
    ) -> i32;
}

/// WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED (SysToggles).
pub const QUIET_HOURS_WNF: u64 = 0x0D83_063E_A3BF_1C75;

/// `SysToggles.GetDnd`: None si Windows no responde (reintenta a los 30 s en el original).
pub fn get_dnd() -> Option<bool> {
    let mut name = QUIET_HOURS_WNF;
    let mut stamp: u32 = 0;
    let mut buf = [0u8; 4];
    let mut size: u32 = 4;
    let rc = unsafe {
        NtQueryWnfStateData(
            &mut name,
            std::ptr::null(),
            std::ptr::null(),
            &mut stamp,
            buf.as_mut_ptr(),
            &mut size,
        )
    };
    if rc != 0 || size < 1 {
        None
    } else {
        Some(buf[0] != 0)
    }
}

/// `SysToggles.SetDnd` (sin verificar de vuelta aquí; el llamador compara).
pub fn set_dnd(on: bool) -> bool {
    let mut name = QUIET_HOURS_WNF;
    let buf = [u8::from(on), 0, 0, 0];
    let rc = unsafe {
        NtUpdateWnfStateData(
            &mut name,
            buf.as_ptr(),
            4,
            std::ptr::null(),
            std::ptr::null(),
            0,
            0,
        )
    };
    rc == 0 && get_dnd() == Some(on)
}

// ---------- Volumen maestro (Core Audio) y radios WinRT (Ola D) ----------

fn endpoint_volume() -> Option<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume> {
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    if !crate::shell_com::ensure_com() {
        return None;
    }
    let enumerator: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
    let device: IMMDevice =
        unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) }.ok()?;
    unsafe {
        device.Activate::<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume>(
            CLSCTX_ALL, None,
        )
    }
    .ok()
}

/// (nivel 0..1, silenciado) del endpoint de reproducción por defecto.
pub fn master_volume() -> Option<(f32, bool)> {
    let ep = endpoint_volume()?;
    let level: f32 = unsafe { ep.GetMasterVolumeLevelScalar() }.ok()?;
    let mute = unsafe { ep.GetMute() }.ok()?;
    Some((level.clamp(0.0, 1.0), mute.as_bool()))
}

/// Fija nivel (y mute si se da) del endpoint por defecto.
pub fn set_master_volume(level: f32, mute: Option<bool>) -> bool {
    let Some(ep) = endpoint_volume() else {
        return false;
    };
    let ctx = windows::core::GUID::zeroed();
    let mut ok = unsafe {
        ep.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0), &ctx)
            .is_ok()
    };
    if let Some(m) = mute {
        ok = unsafe { ep.SetMute(m, &ctx) }.is_ok() && ok;
    }
    ok
}

/// Último valor gana con aplicación mínima cada 50 ms: la lógica
/// común de los trabajadores de volumen y brillo del juez
/// (`VolumeLoop` y `Loop` de DisplayBrightness, Saver.cs:526 y 689).
/// Puro a propósito: los tests no tocan volumen ni brillo reales.
pub struct Coalescer50<T> {
    pending: Option<T>,
    last_apply_ms: Option<i64>,
}

impl<T> Coalescer50<T> {
    pub fn new() -> Self {
        Self {
            pending: None,
            last_apply_ms: None,
        }
    }

    pub fn offer(&mut self, value: T) {
        self.pending = Some(value);
    }

    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Extrae el pendiente si han pasado >= 50 ms desde la última
    /// aplicación (la primera es inmediata, como `DateTime.MinValue`).
    pub fn take_due(&mut self, now_ms: i64) -> Option<T> {
        self.pending.as_ref()?;
        let due = match self.last_apply_ms {
            None => true,
            Some(t) => now_ms - t >= 50,
        };
        if due {
            self.last_apply_ms = Some(now_ms);
            self.pending.take()
        } else {
            None
        }
    }

    /// Ms hasta poder aplicar (0 si ya se puede).
    pub fn wait_ms(&self, now_ms: i64) -> i64 {
        match self.last_apply_ms {
            None => 0,
            Some(t) => (50 - (now_ms - t)).clamp(0, 50),
        }
    }
}

impl<T> Default for Coalescer50<T> {
    fn default() -> Self {
        Self::new()
    }
}

struct WorkerSlot<T> {
    coal: Coalescer50<T>,
    started: bool,
}

type WorkerShared<T> = std::sync::Arc<(std::sync::Mutex<WorkerSlot<T>>, std::sync::Condvar)>;

fn lock_unpoisoned<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match m.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    }
}

fn now_ms_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Bucle del trabajador: espera señal, respeta el intervalo de 50 ms
/// y aplica el último valor en un hilo dedicado (el COM del volumen
/// se crea y se suelta en ese hilo, como en el juez).
fn worker50<T: Send + 'static>(shared: WorkerShared<T>, apply: fn(T)) {
    let (lock, cvar) = &*shared;
    loop {
        {
            let mut st = lock_unpoisoned(lock);
            while !st.coal.has_pending() {
                let (guard, _) = cvar
                    .wait_timeout(st, std::time::Duration::from_millis(250))
                    .unwrap_or_else(|p| p.into_inner());
                st = guard;
            }
        }
        loop {
            let wait = lock_unpoisoned(lock).coal.wait_ms(now_ms_unix());
            if wait > 0 {
                std::thread::sleep(std::time::Duration::from_millis(wait as u64));
            }
            let due = lock_unpoisoned(lock).coal.take_due(now_ms_unix());
            match due {
                Some(v) => apply(v),
                None => break,
            }
            if !lock_unpoisoned(lock).coal.has_pending() {
                break;
            }
        }
    }
}

fn offer_worker50<T: Send + 'static>(shared: &WorkerShared<T>, value: T, apply: fn(T)) {
    let start = {
        let mut st = lock_unpoisoned(&shared.0);
        st.coal.offer(value);
        let s = !st.started;
        st.started = true;
        s
    };
    if start {
        let shared2 = shared.clone();
        std::thread::spawn(move || worker50(shared2, apply));
    }
    shared.1.notify_one();
}

fn worker_slot<T>() -> WorkerShared<T> {
    std::sync::Arc::new((
        std::sync::Mutex::new(WorkerSlot {
            coal: Coalescer50::new(),
            started: false,
        }),
        std::sync::Condvar::new(),
    ))
}

fn volume_slot() -> &'static WorkerShared<(f32, Option<bool>)> {
    static SLOT: std::sync::OnceLock<WorkerShared<(f32, Option<bool>)>> =
        std::sync::OnceLock::new();
    SLOT.get_or_init(worker_slot)
}

/// `AudioSessions.SetMasterVolume`: encola en el trabajador (el
/// slider responde al instante; el COM va en segundo plano).
pub fn queue_master_volume(level: f32, mute: Option<bool>) {
    offer_worker50(
        volume_slot(),
        (level.clamp(0.0, 1.0), mute),
        |v: (f32, Option<bool>)| {
            set_master_volume(v.0, v.1);
        },
    );
}

fn brightness_slot() -> &'static WorkerShared<(f32, bool)> {
    static SLOT: std::sync::OnceLock<WorkerShared<(f32, bool)>> = std::sync::OnceLock::new();
    SLOT.get_or_init(worker_slot)
}

/// Aplica brillo ya: DDC/CI del monitor primario y, si no responde,
/// rampa gamma (como `apply_primary_brightness` del Centro).
fn apply_brightness_now(value: f32) {
    // 1) Panel interno por \\.\LCD (TrySetHardware del juez).
    if set_lcd_brightness(value) {
        if gamma_active_or_marker() {
            restore_gamma();
        }
        return;
    }
    let hmon = crate::win32::monitor_from_point(crate::cursor_pos(), 2);
    if hmon != 0 && set_monitors_brightness(hmon, value) {
        // Como `Apply` del juez: si había gamma, vuelve la original.
        if gamma_active_or_marker() {
            restore_gamma();
        }
        return;
    }
    set_gamma_brightness(value);
}

/// `DisplayBrightness.Set`: encola en el trabajador de brillo
/// (clamp del juez 0,10..=1). `panel_only` (cápsulas): panel WMI y,
/// si no responde, DDC/gamma.
pub fn queue_brightness(value: f32, panel_only: bool) {
    offer_worker50(
        brightness_slot(),
        (value.clamp(0.10, 1.0), panel_only),
        |(v, panel)| {
            if panel && set_panel_brightness(v) {
                return;
            }
            apply_brightness_now(v);
        },
    );
}

extern "system" {
    fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32;
    fn GetTokenInformation(
        token: isize,
        class: u32,
        buffer: *mut std::ffi::c_void,
        len: u32,
        needed: *mut u32,
    ) -> i32;
    fn GetCurrentProcess() -> isize;
    fn GetCurrentProcessId() -> u32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn GetShellWindow() -> isize;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
    fn WaitForSingleObject(handle: isize, timeout_ms: u32) -> u32;
    fn GetExitCodeProcess(handle: isize, code: *mut u32) -> i32;
    fn FormatMessageW(
        flags: u32,
        source: *const std::ffi::c_void,
        message_id: u32,
        language_id: u32,
        buffer: *mut u16,
        size: u32,
        args: *mut std::ffi::c_void,
    ) -> u32;
}

const TOKEN_QUERY: u32 = 0x0008;

/// ¿El proceso actual está elevado? (`AdminRestart.Elevated`).
pub fn is_elevated() -> bool {
    unsafe {
        let mut token: isize = 0;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = 0i32;
        let mut needed = 0u32;
        let ok = GetTokenInformation(
            token,
            20, // TokenElevation
            &mut elevation as *mut i32 as *mut std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
            &mut needed,
        );
        CloseHandle(token);
        ok != 0 && elevation != 0
    }
}

/// SID binario → texto `S-<rev>-<autoridad>-<sub...>`.
pub fn sid_bytes_to_string(sid: &[u8]) -> Option<String> {
    if sid.len() < 8 {
        return None;
    }
    let revision = sid[0];
    let authority = u64::from_be_bytes([0, 0, sid[2], sid[3], sid[4], sid[5], sid[6], sid[7]]);
    let count = sid[1] as usize;
    if sid.len() < 8 + 4 * count {
        return None;
    }
    let mut out = format!("S-{revision}-{authority}");
    for i in 0..count {
        let o = 8 + 4 * i;
        let v = u32::from_le_bytes([sid[o], sid[o + 1], sid[o + 2], sid[o + 3]]);
        out.push_str(&format!("-{v}"));
    }
    Some(out)
}

fn token_sid_string(token: isize) -> Option<String> {
    unsafe {
        let mut needed = 0u32;
        let _ = GetTokenInformation(token, 1, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            return None;
        }
        let mut buf = vec![0u8; needed as usize];
        if GetTokenInformation(
            token,
            1,
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            needed,
            &mut needed,
        ) == 0
        {
            return None;
        }
        // TokenUser: SID_AND_ATTRIBUTES { PSID, DWORD } — el SID va
        // primero y apunta dentro del propio búfer.
        let sid_ptr = *(buf.as_ptr() as *const *const u8);
        if sid_ptr.is_null() {
            return None;
        }
        let mut header = [0u8; 8];
        std::ptr::copy_nonoverlapping(sid_ptr, header.as_mut_ptr(), 8);
        let total = 8 + 4 * header[1] as usize;
        let mut sid = vec![0u8; total];
        std::ptr::copy_nonoverlapping(sid_ptr, sid.as_mut_ptr(), total);
        sid_bytes_to_string(&sid)
    }
}

/// ¿El token actual es de la misma cuenta que el shell de la sesión?
/// Cualquier fallo cuenta como "sí" (como el juez).
pub fn same_user() -> bool {
    unsafe {
        let mut mine_token: isize = 0;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut mine_token) == 0 {
            return true;
        }
        let mine = token_sid_string(mine_token);
        CloseHandle(mine_token);
        let Some(mine) = mine else {
            return true;
        };
        let shell = GetShellWindow();
        if shell == 0 {
            return true;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(shell, &mut pid);
        if pid == 0 || pid == GetCurrentProcessId() {
            return true;
        }
        let process = OpenProcess(0x1000, 0, pid); // PROCESS_QUERY_LIMITED_INFORMATION
        if process == 0 {
            return true;
        }
        let mut token: isize = 0;
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            CloseHandle(process);
            return true;
        }
        let theirs = token_sid_string(token);
        CloseHandle(token);
        CloseHandle(process);
        match theirs {
            None => true,
            Some(t) => mine.eq_ignore_ascii_case(&t),
        }
    }
}

/// Espera a que el proceso `pid` termine (hasta `timeout_ms`);
/// si no existe o no abre, vuelve enseguida (como el juez).
pub fn wait_for_parent(pid: u32, timeout_ms: u32) {
    unsafe {
        let h = OpenProcess(0x0010_0000, 0, pid); // SYNCHRONIZE
        if h == 0 {
            return;
        }
        WaitForSingleObject(h, timeout_ms);
        CloseHandle(h);
    }
}

/// Espera hasta `timeout_ms` la salida del proceso `handle` y lo
/// cierra siempre; true si terminó dentro del plazo.
pub fn wait_process_exit(handle: isize, timeout_ms: u32) -> bool {
    wait_process_exit_code(handle, timeout_ms).is_some()
}

/// Como `wait_process_exit` pero devuelve el código de salida
/// (None si no terminó en el plazo o no se pudo leer).
pub fn wait_process_exit_code(handle: isize, timeout_ms: u32) -> Option<u32> {
    if handle == 0 {
        return Some(0);
    }
    let exited = unsafe { WaitForSingleObject(handle, timeout_ms) } == 0;
    let code = if exited {
        let mut c = 0u32;
        let ok = unsafe { GetExitCodeProcess(handle, &mut c) };
        (ok != 0).then_some(c)
    } else {
        None
    };
    unsafe { CloseHandle(handle) };
    code
}

/// Lanza `exe` elevado con el verbo "runas" (UAC lo muestra Windows).
/// Devuelve el handle del proceso (sin cerrar) o el código Win32.
pub fn launch_elevated(exe: &str, args: &str) -> Result<isize, i32> {
    crate::fileops::launch_elevated(exe, args)
}

/// Lanza vía el Explorador (copia estándar cuando ésta está elevada).
pub fn launch_via_explorer(exe: &str, args: &str) -> bool {
    crate::shell_execute_open_args(
        std::path::Path::new("explorer.exe"),
        &format!("\"{exe}\" {args}"),
    )
}

/// ¿Hay otra instancia de MacDock.exe en curso? (sondeo de procesos).
pub fn other_instance_running() -> bool {
    let me = unsafe { GetCurrentProcessId() };
    crate::win32::process_list()
        .iter()
        .any(|(pid, name)| *pid != me && name.eq_ignore_ascii_case("MacDock.exe"))
}

/// Texto del sistema para un código Win32 (FormatMessage).
pub fn win32_error_text(code: u32) -> String {
    let mut buf = vec![0u16; 512];
    let n = unsafe {
        FormatMessageW(
            0x1000 | 0x200, // FROM_SYSTEM | IGNORE_INSERTS
            std::ptr::null(),
            code,
            0,
            buf.as_mut_ptr(),
            buf.len() as u32,
            std::ptr::null_mut(),
        )
    };
    if n == 0 {
        return format!("error {code}");
    }
    String::from_utf16_lossy(&buf[..n as usize])
        .trim()
        .to_string()
}

/// `IAudioMeterInformation` del endpoint de reproducción por defecto
/// (`AudioSessions.PeakMeter` del juez): vivo mientras se muestrea el
/// pico en bucle; `None` si no hay endpoint utilizable.
pub struct OutputPeakMeter {
    meter: windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation,
}

impl OutputPeakMeter {
    pub fn new() -> Option<Self> {
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        if !crate::shell_com::ensure_com() {
            return None;
        }
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
        let device: IMMDevice =
            unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) }.ok()?;
        let meter = unsafe {
            device.Activate::<windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation>(
                CLSCTX_ALL, None,
            )
        }
        .ok()?;
        Some(Self { meter })
    }

    /// Pico actual del endpoint si está en 0..=1 (como el juez).
    pub fn sample(&self) -> Option<f32> {
        let v = unsafe { self.meter.GetPeakValue() }.ok()?;
        valid_output_peak(v)
    }
}

fn valid_output_peak(value: f32) -> Option<f32> {
    (0.0..=1.0).contains(&value).then_some(value)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioOutputInfo {
    pub id: String,
    pub name: String,
    pub default: bool,
}

fn audio_endpoint_id(
    enumerator: &windows::Win32::Media::Audio::IMMDeviceEnumerator,
    role: windows::Win32::Media::Audio::ERole,
) -> Option<String> {
    use windows::Win32::Media::Audio::eRender;
    use windows::Win32::System::Com::CoTaskMemFree;
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, role) }.ok()?;
    let id = unsafe { device.GetId() }.ok()?;
    let text = unsafe { id.to_string() }.ok().filter(|s| !s.is_empty());
    unsafe {
        CoTaskMemFree(Some(id.0 as *const std::ffi::c_void));
    }
    text
}

/// `AudioSessions.GetOutputs`: salidas de reproducción activas con nombre.
pub fn audio_outputs() -> Vec<AudioOutputInfo> {
    radio_thread(|| {
        use windows::Win32::Foundation::PROPERTYKEY;
        use windows::Win32::Media::Audio::{
            eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};
        use windows::Win32::System::Variant::VT_LPWSTR;
        use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
        extern "system" {
            fn PropVariantClear(pvar: *mut std::ffi::c_void) -> i32;
        }
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
        let devices =
            unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }.ok()?;
        let active_id = audio_endpoint_id(&enumerator, eConsole);
        let count = unsafe { devices.GetCount() }.ok()?;
        let mut out = Vec::new();
        let key = PROPERTYKEY {
            fmtid: windows::core::GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
            pid: 14,
        };
        for i in 0..count {
            let Ok(device) = (unsafe { devices.Item(i) }) else {
                continue;
            };
            let Ok(store) = (unsafe { device.OpenPropertyStore(STGM_READ) }) else {
                continue;
            };
            let store: IPropertyStore = store;
            let Ok(mut value) = (unsafe { store.GetValue(&key) }) else {
                continue;
            };
            let ptr = &mut value as *mut _ as *mut std::ffi::c_void;
            let (vt, name) = unsafe {
                let vt = value.Anonymous.Anonymous.vt;
                let name = if vt == VT_LPWSTR {
                    let pwsz = value.Anonymous.Anonymous.Anonymous.pwszVal;
                    if pwsz.0.is_null() {
                        String::new()
                    } else {
                        pwsz.to_string().unwrap_or_default()
                    }
                } else {
                    String::new()
                };
                (vt, name)
            };
            if vt == VT_LPWSTR {
                if let Ok(id_pw) = unsafe { device.GetId() } {
                    let id = unsafe { id_pw.to_string() }.unwrap_or_default();
                    unsafe {
                        CoTaskMemFree(Some(id_pw.0 as *const std::ffi::c_void));
                    }
                    if !id.is_empty() && !name.is_empty() {
                        out.push(AudioOutputInfo {
                            default: active_id.as_deref() == Some(id.as_str()),
                            id,
                            name,
                        });
                    }
                }
            }
            unsafe {
                PropVariantClear(ptr);
            }
        }
        Some(out)
    })
    .unwrap_or_default()
}

/// `AudioSessions.SetDefaultOutput`: IPolicyConfig::SetDefaultEndpoint en los
/// tres roles, con verificación y rollback si Windows no lo aplica.
pub fn set_default_audio_output(id: &str) -> bool {
    let target = id.to_string();
    radio_thread(move || {
        use windows::core::{Interface, GUID};
        use windows::Win32::Media::Audio::{
            eCommunications, eConsole, eMultimedia, IMMDeviceEnumerator, MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
        let roles = [eConsole, eMultimedia, eCommunications];
        let mut previous = [String::new(), String::new(), String::new()];
        for (i, role) in roles.iter().enumerate() {
            previous[i] = audio_endpoint_id(&enumerator, *role)?;
        }
        let clsid = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        let client: windows::core::IUnknown =
            unsafe { CoCreateInstance(&clsid, None, CLSCTX_ALL) }.ok()?;
        let raw = client.as_raw();
        // SAFETY: `client` es CPolicyConfigClient; su vtable sigue
        // IUnknown (0..2) + IPolicyConfig hasta SetDefaultEndpoint (10).
        let set_default: unsafe extern "system" fn(
            *mut std::ffi::c_void,
            *const u16,
            windows::Win32::Media::Audio::ERole,
        ) -> i32 = unsafe {
            let vtable = *(raw as *const *const *const std::ffi::c_void);
            let f = *vtable.add(3 + 10);
            std::mem::transmute(f)
        };
        let wide_target = wide(&target);
        let wide_prev: Vec<Vec<u16>> = previous.iter().map(|p| wide(p)).collect();
        let mut changed = 0usize;
        let mut failed = false;
        for role in roles.iter() {
            let hr = unsafe { set_default(raw, wide_target.as_ptr(), *role) };
            if hr != 0 {
                failed = true;
                break;
            }
            changed += 1;
        }
        if !failed {
            for role in roles {
                if audio_endpoint_id(&enumerator, role).as_deref() != Some(target.as_str()) {
                    failed = true;
                    break;
                }
            }
        }
        if failed {
            for i in 0..changed {
                let _ = unsafe { set_default(raw, wide_prev[i].as_ptr(), roles[i]) };
            }
            return Some(false);
        }
        Some(true)
    })
    .unwrap_or(false)
}

/// Ejecuta `f` en un hilo MTA corto con COM inicializado (las radios
/// WinRT se consultan/fijan ahí, como `ReadRadiosAsync` del original,
/// sin bloquear el hilo de UI más allá del join).
fn radio_thread<F, R>(f: F) -> Option<R>
where
    F: FnOnce() -> Option<R> + Send + 'static,
    R: Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        init_com_security();
        let _ = tx.send(f());
    })
    .join()
    .ok()?;
    rx.recv().ok()?
}

/// Inicializa la seguridad COM del proceso para WMI (como hace el
/// runtime .NET). Debe llamarse DESPUÉS del primer CoInitializeEx
/// (antes falla con RPC_E_NO_COM_AUTH y consume el único intento);
/// sin ella, WMI devuelve WBEM_E_ACCESS_DENIED. Una sola vez.
pub fn init_com_security() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let _ = windows::Win32::System::Com::CoInitializeSecurity(
            None,
            -1,
            None,
            None,
            windows::Win32::System::Com::RPC_C_AUTHN_LEVEL_CALL,
            windows::Win32::System::Com::RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            windows::Win32::System::Com::EOLE_AUTHENTICATION_CAPABILITIES(0),
            None,
        );
    });
}

/// Brillo actual del panel interno vía WMI
/// (`WmiMonitorBrightness.CurrentBrightness`, como
/// `DisplayBrightness.TryReadPanelBrightness` de Saver.cs).
/// Corre en el hilo MTA corto compartido con las radios.
pub fn panel_brightness() -> Option<f32> {
    radio_thread(|| {
        use windows::core::BSTR;
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        use windows::Win32::System::Variant::VT_EMPTY;
        use windows::Win32::System::Wmi::{
            IWbemLocator, WbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_INFINITE,
        };
        let locator: IWbemLocator =
            unsafe { CoCreateInstance(&WbemLocator, None, CLSCTX_ALL) }.ok()?;
        let services = unsafe {
            locator.ConnectServer(
                &BSTR::from("ROOT\\WMI"),
                &BSTR::default(),
                &BSTR::default(),
                &BSTR::default(),
                0,
                &BSTR::default(),
                None,
            )
        }
        .ok()?;
        // Blanket de seguridad como el que aplica
        // ManagementObjectSearcher de .NET (sin él, Next da
        // WBEM_E_ACCESS_DENIED 0x80041003).
        {
            use windows::core::Interface;
            if let Ok(unk) = services.cast::<windows::core::IUnknown>() {
                unsafe {
                    let _ = windows::Win32::System::Com::CoSetProxyBlanket(
                        Some(&unk),
                        10,
                        0,
                        None,
                        windows::Win32::System::Com::RPC_C_AUTHN_LEVEL_CALL,
                        windows::Win32::System::Com::RPC_C_IMP_LEVEL_IMPERSONATE,
                        None,
                        windows::Win32::System::Com::EOLE_AUTHENTICATION_CAPABILITIES(0),
                    );
                }
            }
        }
        let iter = unsafe {
            services.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from(
                    "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active = TRUE",
                ),
                WBEM_FLAG_FORWARD_ONLY,
                None,
            )
        }
        .ok()?;
        let mut objects: [Option<windows::Win32::System::Wmi::IWbemClassObject>; 1] = [None];
        let mut returned: u32 = 0;
        let hr = unsafe { iter.Next(WBEM_INFINITE, &mut objects, &mut returned) };
        if hr.is_err() || returned == 0 {
            return None;
        }
        let obj = objects.into_iter().next().flatten()?;
        let mut variant = windows::Win32::System::Variant::VARIANT::default();
        unsafe {
            obj.Get(
                &BSTR::from("CurrentBrightness"),
                0,
                &mut variant,
                None,
                None,
            )
        }
        .ok()?;
        // SAFETY: el VARIANT lo rellenó IWbemClassObject::Get en esta
        // llamada; leemos vt/bVal solo si vt == VT_UI1 (17).
        unsafe {
            if variant.Anonymous.Anonymous.vt.0 == 17 {
                Some(variant.Anonymous.Anonymous.Anonymous.bVal as f32 / 100.0)
            } else {
                let _ = VT_EMPTY;
                None
            }
        }
    })
}

extern "system" {
    fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security: *const std::ffi::c_void,
        creation: u32,
        flags: u32,
        template: isize,
    ) -> isize;
    fn DeviceIoControl(
        device: isize,
        code: u32,
        in_buf: *const std::ffi::c_void,
        in_size: u32,
        out_buf: *mut std::ffi::c_void,
        out_size: u32,
        returned: *mut u32,
        overlapped: *mut std::ffi::c_void,
    ) -> i32;
    fn CloseHandle(handle: isize) -> i32;
}

/// Valor leído del panel LCD: byte según alimentación (AC=buf[1],
/// batería=buf[2], como `TryGetHardware` del juez).
pub fn lcd_value_from_bytes(buf: [u8; 3], on_battery: bool) -> f32 {
    (if on_battery { buf[2] } else { buf[1] }) as f32 / 100.0
}

/// Búfer de escritura LCD `{3, b, b}` con `b=round(clamp·100)`
/// (redondeo al par de `Math.Round` del juez).
pub fn lcd_set_bytes(value: f32) -> [u8; 3] {
    let b = (value.clamp(0.10, 1.0) * 100.0).round_ties_even() as u8;
    [3, b, b]
}

fn lcd_handle() -> Option<isize> {
    let path = wide_z(r"\\.\LCD");
    let h = unsafe {
        CreateFileW(
            path.as_ptr(),
            0x8000_0000 | 0x4000_0000,
            3,
            std::ptr::null(),
            3,
            0,
            0,
        )
    };
    (h != 0 && h != -1).then_some(h)
}

/// Brillo actual del panel interno vía `\\.\LCD` (ioctl 0x230498);
/// el byte útil depende de si hay alimentación de red.
pub fn lcd_brightness() -> Option<f32> {
    let h = lcd_handle()?;
    let mut buf = [0u8; 3];
    let mut ret = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            h,
            0x230498,
            std::ptr::null(),
            0,
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            3,
            &mut ret,
            std::ptr::null_mut(),
        )
    };
    unsafe { CloseHandle(h) };
    if ok == 0 || ret < 3 {
        return None;
    }
    let on_battery = system_battery().is_some_and(|(_, charging, present)| present && !charging);
    Some(lcd_value_from_bytes(buf, on_battery))
}

/// Fija el brillo del panel interno vía `\\.\LCD` (ioctl 0x23049C).
/// Solo lo llama el trabajador de brillo ante la acción del usuario.
pub fn set_lcd_brightness(value: f32) -> bool {
    let Some(h) = lcd_handle() else {
        return false;
    };
    let buf = lcd_set_bytes(value);
    let mut ret = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            h,
            0x23049C,
            buf.as_ptr() as *const std::ffi::c_void,
            3,
            std::ptr::null_mut(),
            0,
            &mut ret,
            std::ptr::null_mut(),
        )
    };
    unsafe { CloseHandle(h) };
    ok != 0
}

/// Fija el brillo del panel interno por WMI
/// (`WmiMonitorBrightnessMethods.WmiSetBrightness`, timeout 0).
/// Solo lo llama el trabajador de brillo ante la acción del usuario.
pub fn set_panel_brightness(value: f32) -> bool {
    let level = (value.clamp(0.0, 1.0) * 100.0).round() as u8;
    radio_thread(move || {
        use windows::core::{Interface, BSTR};
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        use windows::Win32::System::Variant::{VARIANT, VARIANT_0, VARIANT_0_0, VT_UI1, VT_UI4};
        use windows::Win32::System::Wmi::{
            IWbemLocator, WbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_INFINITE,
        };
        let locator: IWbemLocator =
            unsafe { CoCreateInstance(&WbemLocator, None, CLSCTX_ALL) }.ok()?;
        let services = unsafe {
            locator.ConnectServer(
                &BSTR::from("ROOT\\WMI"),
                &BSTR::default(),
                &BSTR::default(),
                &BSTR::default(),
                0,
                &BSTR::default(),
                None,
            )
        }
        .ok()?;
        {
            if let Ok(unk) = services.cast::<windows::core::IUnknown>() {
                unsafe {
                    let _ = windows::Win32::System::Com::CoSetProxyBlanket(
                        Some(&unk),
                        10,
                        0,
                        None,
                        windows::Win32::System::Com::RPC_C_AUTHN_LEVEL_CALL,
                        windows::Win32::System::Com::RPC_C_IMP_LEVEL_IMPERSONATE,
                        None,
                        windows::Win32::System::Com::EOLE_AUTHENTICATION_CAPABILITIES(0),
                    );
                }
            }
        }
        let iter = unsafe {
            services.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT * FROM WmiMonitorBrightnessMethods WHERE Active = TRUE"),
                WBEM_FLAG_FORWARD_ONLY,
                None,
            )
        }
        .ok()?;
        let mut objects: [Option<windows::Win32::System::Wmi::IWbemClassObject>; 1] = [None];
        let mut returned: u32 = 0;
        if unsafe { iter.Next(WBEM_INFINITE, &mut objects, &mut returned) }.is_err()
            || returned == 0
        {
            return Some(false);
        }
        let obj = objects.into_iter().next().flatten()?;
        // Clase del método -> firma de entrada -> instancia de
        // parámetros (patrón GetMethodParameters + InvokeMethod de .NET).
        let mut class: Option<windows::Win32::System::Wmi::IWbemClassObject> = None;
        unsafe {
            services
                .GetObject(
                    &BSTR::from("WmiMonitorBrightnessMethods"),
                    windows::Win32::System::Wmi::WBEM_GENERIC_FLAG_TYPE(0),
                    None,
                    Some(&mut class as *mut _),
                    None,
                )
                .ok()?;
        }
        let class = class?;
        let mut in_sig: Option<windows::Win32::System::Wmi::IWbemClassObject> = None;
        let mut out_sig: Option<windows::Win32::System::Wmi::IWbemClassObject> = None;
        unsafe {
            class
                .GetMethod(
                    &BSTR::from("WmiSetBrightness"),
                    0,
                    std::ptr::addr_of_mut!(in_sig),
                    std::ptr::addr_of_mut!(out_sig),
                )
                .ok()?;
        }
        let in_sig = in_sig?;
        // SAFETY: SpawnInstance crea el objeto de parámetros desde la
        // firma; los VARIANT son propios y viven durante Put/ExecMethod.
        let params = unsafe { in_sig.SpawnInstance(0) }.ok()?;
        let mut variant = VARIANT::default();
        unsafe {
            let mut inner = VARIANT_0_0 {
                vt: VT_UI1,
                ..Default::default()
            };
            inner.Anonymous.bVal = level;
            variant.Anonymous = VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(inner),
            };
            params.Put(&BSTR::from("Brightness"), 0, &variant, 0).ok()?;
        }
        let mut variant = VARIANT::default();
        unsafe {
            let mut inner = VARIANT_0_0 {
                vt: VT_UI4,
                ..Default::default()
            };
            inner.Anonymous.ulVal = 0;
            variant.Anonymous = VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(inner),
            };
            params.Put(&BSTR::from("Timeout"), 0, &variant, 0).ok()?;
        }
        let path = unsafe { obj.GetObjectText(0) }.ok()?;
        unsafe {
            services.ExecMethod(
                &path,
                &BSTR::from("WmiSetBrightness"),
                windows::Win32::System::Wmi::WBEM_GENERIC_FLAG_TYPE(0),
                None,
                &params,
                None,
                None,
            )
        }
        .ok()?;
        Some(true)
    })
    .unwrap_or(false)
}

extern "system" {
    fn CreateDCW(
        driver: *const u16,
        device: *const u16,
        port: *const u16,
        devmode: *const std::ffi::c_void,
    ) -> isize;
    fn DeleteDC(dc: isize) -> i32;
    fn SetDeviceGammaRamp(dc: isize, ramp: *const std::ffi::c_void) -> i32;
    fn GetDeviceGammaRamp(dc: isize, ramp: *mut std::ffi::c_void) -> i32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, dc: isize) -> i32;
    fn EnumDisplayDevicesW(
        device: *const u16,
        num: u32,
        display_device: *mut DisplayDeviceRaw,
        flags: u32,
    ) -> i32;
}

/// `DISPLAY_DEVICEW` del juez (Saver.cs:586): 840 bytes.
#[repr(C)]
struct DisplayDeviceRaw {
    cb: u32,
    device_name: [u16; 32],
    device_string: [u16; 128],
    state_flags: u32,
    device_id: [u16; 128],
    device_key: [u16; 128],
}

/// Rampa gamma cruda (R, G, B × 256 u16), como `RAMP` del juez.
#[repr(C)]
#[derive(Clone, Copy)]
struct GammaRampRaw {
    red: [u16; 256],
    green: [u16; 256],
    blue: [u16; 256],
}

/// Codifica base64 estándar (compartido con `macdock-battery`).
pub fn base64_encode(data: &[u8]) -> String {
    const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            B64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Decodifica base64 estándar (errores como en `macdock-battery`).
pub fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    fn b64_value(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !clean.len().is_multiple_of(4) {
        return Err("base64 de longitud inválida".to_string());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let mut vals = [0u32; 4];
        let mut pad = 0usize;
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                pad += 1;
                vals[i] = 0;
            } else {
                if pad > 0 {
                    return Err("relleno base64 en medio".to_string());
                }
                vals[i] = b64_value(c).ok_or("carácter base64 inválido")?;
            }
        }
        let n = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

fn ramp_to_bytes(ramp: &GammaRampRaw) -> [u8; 1536] {
    let mut bytes = [0u8; 1536];
    for i in 0..256 {
        let o = i * 2;
        bytes[o] = (ramp.red[i] & 0xFF) as u8;
        bytes[o + 1] = (ramp.red[i] >> 8) as u8;
        bytes[512 + o] = (ramp.green[i] & 0xFF) as u8;
        bytes[512 + o + 1] = (ramp.green[i] >> 8) as u8;
        bytes[1024 + o] = (ramp.blue[i] & 0xFF) as u8;
        bytes[1024 + o + 1] = (ramp.blue[i] >> 8) as u8;
    }
    bytes
}

fn ramp_from_bytes(bytes: &[u8]) -> Option<GammaRampRaw> {
    if bytes.len() != 1536 {
        return None;
    }
    let mut ramp = GammaRampRaw {
        red: [0; 256],
        green: [0; 256],
        blue: [0; 256],
    };
    for i in 0..256 {
        let o = i * 2;
        ramp.red[i] = u16::from_le_bytes([bytes[o], bytes[o + 1]]);
        ramp.green[i] = u16::from_le_bytes([bytes[512 + o], bytes[512 + o + 1]]);
        ramp.blue[i] = u16::from_le_bytes([bytes[1024 + o], bytes[1024 + o + 1]]);
    }
    Some(ramp)
}

/// `RampLooksValid` del juez: últimos > 0 en los tres canales y rojo creciente.
fn ramp_looks_valid_raw(ramp: &GammaRampRaw) -> bool {
    ramp.red[255] > 0 && ramp.green[255] > 0 && ramp.blue[255] > 0 && ramp.red[255] > ramp.red[0]
}

/// Contenido de `gamma.marker`: legacy (sin tabla) o entradas v2 con
/// marca de línea mala (la restauración sigue con el resto, como el juez).
enum GammaMarkerContent {
    Legacy,
    Entries(Vec<(String, GammaRampRaw)>, bool),
}

fn gamma_marker_text(entries: &[(String, GammaRampRaw)]) -> String {
    let mut out = String::from("V2\r\n");
    for (dev, ramp) in entries {
        out.push_str(dev);
        out.push('|');
        out.push_str(&base64_encode(&ramp_to_bytes(ramp)));
        out.push_str("\r\n");
    }
    out
}

fn parse_gamma_marker(text: &str) -> GammaMarkerContent {
    let mut lines = text.lines();
    if lines.next() != Some("V2") {
        return GammaMarkerContent::Legacy;
    }
    let mut entries = Vec::new();
    let mut bad = false;
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(cut) = line.find('|') else {
            bad = true;
            continue;
        };
        if cut == 0 {
            bad = true;
            continue;
        }
        match base64_decode(&line[cut + 1..])
            .ok()
            .and_then(|b| ramp_from_bytes(&b))
        {
            Some(ramp) => entries.push((line[..cut].to_string(), ramp)),
            None => bad = true,
        }
    }
    GammaMarkerContent::Entries(entries, bad)
}

struct GammaState {
    dir: Option<std::path::PathBuf>,
    active: bool,
    blocked: bool,
    off: Vec<String>,
}

static GAMMA_STATE: std::sync::Mutex<GammaState> = std::sync::Mutex::new(GammaState {
    dir: None,
    active: false,
    blocked: false,
    off: Vec::new(),
});
static GAMMA_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn gamma_marker_path() -> Option<std::path::PathBuf> {
    lock_unpoisoned(&GAMMA_STATE)
        .dir
        .as_ref()
        .map(|d| d.join("gamma.marker"))
}

fn gamma_active_or_marker() -> bool {
    lock_unpoisoned(&GAMMA_STATE).active || gamma_marker_path().is_some_and(|p| p.exists())
}

fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_to_string(units: &[u16]) -> String {
    let end = units.iter().position(|u| *u == 0).unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

/// Pantallas adjuntas (`EnumDisplayDevices` con ATTACHED_TO_DESKTOP).
fn display_devices() -> Vec<String> {
    let mut out = Vec::new();
    for i in 0u32.. {
        let mut dd: DisplayDeviceRaw = unsafe { std::mem::zeroed() };
        dd.cb = std::mem::size_of::<DisplayDeviceRaw>() as u32;
        let ok = unsafe {
            EnumDisplayDevicesW(std::ptr::null(), i, &mut dd as *mut DisplayDeviceRaw, 0)
        };
        if ok == 0 {
            break;
        }
        if dd.state_flags & 1 != 0 {
            out.push(wide_to_string(&dd.device_name));
        }
    }
    out
}

/// DC de la pantalla indicada, o del escritorio virtual si falla
/// (`DcOf` del juez; el búfer `dev` vacío también cae al virtual).
fn dc_of(dev: Option<&str>) -> isize {
    match dev {
        None => unsafe { GetDC(0) },
        Some(name) => {
            let w = wide_z(name);
            let h = unsafe {
                CreateDCW(
                    w.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                )
            };
            if h != 0 {
                h
            } else {
                unsafe { GetDC(0) }
            }
        }
    }
}

fn free_dc(dev: Option<&str>, dc: isize) {
    if dc == 0 {
        return;
    }
    unsafe {
        match dev {
            None => {
                ReleaseDC(0, dc);
            }
            Some(_) => {
                DeleteDC(dc);
            }
        }
    }
}

fn get_gamma_ramp(dc: isize) -> Option<GammaRampRaw> {
    let mut ramp = GammaRampRaw {
        red: [0; 256],
        green: [0; 256],
        blue: [0; 256],
    };
    let ok =
        unsafe { GetDeviceGammaRamp(dc, &mut ramp as *mut GammaRampRaw as *mut std::ffi::c_void) };
    (ok != 0).then_some(ramp)
}

fn set_gamma_ramp(dc: isize, ramp: &GammaRampRaw) -> bool {
    unsafe { SetDeviceGammaRamp(dc, ramp as *const GammaRampRaw as *const std::ffi::c_void) != 0 }
}

/// Tabla identidad atenuada (`factor 0.45+0.55*clamp`, como el juez).
fn scaled_identity(value: f32) -> GammaRampRaw {
    let factor = 0.45 + 0.55 * value.clamp(0.10, 1.0) as f64;
    let mut ch = [0u16; 256];
    for (i, v) in ch.iter_mut().enumerate() {
        *v = (i as f64 * 256.0 * factor)
            .round_ties_even()
            .clamp(0.0, 65535.0) as u16;
    }
    GammaRampRaw {
        red: ch,
        green: ch,
        blue: ch,
    }
}

/// `DisplayBrightness.Init`: fija la carpeta de datos y restaura una
/// gamma que un proceso anterior hubiera dejado aplicada.
pub fn gamma_init(data_dir: &str) {
    {
        let mut st = lock_unpoisoned(&GAMMA_STATE);
        st.dir = Some(std::path::PathBuf::from(data_dir));
    }
    restore_gamma();
}

/// Restaura la tabla original guardada en el marcador, si lo hay
/// (los avisos del juez van a su log; aquí se conserva el marcador
/// ante cualquier duda y nunca se inventa una tabla).
pub fn restore_gamma() {
    let _g = lock_unpoisoned(&GAMMA_LOCK);
    restore_gamma_locked();
}

fn restore_gamma_locked() {
    let Some(marker) = gamma_marker_path() else {
        lock_unpoisoned(&GAMMA_STATE).active = false;
        return;
    };
    if !marker.exists() {
        lock_unpoisoned(&GAMMA_STATE).active = false;
        return;
    }
    let Ok(text) = std::fs::read_to_string(&marker) else {
        return;
    };
    match parse_gamma_marker(&text) {
        GammaMarkerContent::Legacy => {
            let mut st = lock_unpoisoned(&GAMMA_STATE);
            st.active = false;
            st.blocked = true;
        }
        GammaMarkerContent::Entries(entries, bad) => {
            let mut ok = !bad;
            for (dev, ramp) in &entries {
                let name = (!dev.is_empty()).then_some(dev.as_str());
                let dc = dc_of(name);
                if dc == 0 {
                    ok = false;
                    continue;
                }
                if !set_gamma_ramp(dc, ramp) {
                    ok = false;
                }
                free_dc(name, dc);
            }
            if ok {
                let _ = std::fs::remove_file(&marker);
                lock_unpoisoned(&GAMMA_STATE).active = false;
            }
        }
    }
}

/// Respaldo gamma con marcador (`ApplyGamma` de Saver): restaura
/// primero si hay marca pendiente, guarda las tablas originales por
/// pantalla (marcador V2 atómico) y solo entonces aplica. Sin
/// `gamma_init` previo no hay marcador posible y devuelve false.
pub fn set_gamma_brightness(value: f32) -> bool {
    let _g = lock_unpoisoned(&GAMMA_LOCK);
    let Some(marker) = gamma_marker_path() else {
        return false;
    };
    if marker.exists() {
        restore_gamma_locked();
        if marker.exists() {
            return false;
        }
    }
    if lock_unpoisoned(&GAMMA_STATE).blocked {
        return false;
    }
    let mut entries: Vec<(String, GammaRampRaw)> = Vec::new();
    for dev in display_devices() {
        if lock_unpoisoned(&GAMMA_STATE).off.iter().any(|d| d == &dev) {
            continue;
        }
        let name = (!dev.is_empty()).then_some(dev.as_str());
        let dc = dc_of(name);
        if dc == 0 {
            lock_unpoisoned(&GAMMA_STATE).off.push(dev);
            continue;
        }
        let orig = get_gamma_ramp(dc);
        free_dc(name, dc);
        match orig {
            Some(r) if ramp_looks_valid_raw(&r) => entries.push((dev, r)),
            _ => lock_unpoisoned(&GAMMA_STATE).off.push(dev),
        }
    }
    if entries.is_empty() {
        return false;
    }
    crate::write_marker_file(&marker, Some(&gamma_marker_text(&entries)));
    if !marker.exists() {
        return false;
    }
    let scaled = scaled_identity(value);
    let mut ok = true;
    for (dev, _) in &entries {
        let name = (!dev.is_empty()).then_some(dev.as_str());
        let dc = dc_of(name);
        if dc == 0 {
            ok = false;
            continue;
        }
        if !set_gamma_ramp(dc, &scaled) {
            ok = false;
        }
        free_dc(name, dc);
    }
    lock_unpoisoned(&GAMMA_STATE).active = ok;
    if !ok {
        let _ = std::fs::remove_file(&marker);
    }
    ok
}

/// Compartir en proximidad (`SysToggles.NearShare*`): DWORD
/// NearShareChannelUserAuthzPolicy en HKCU\...\CDP. None si la clave
/// no existe (no disponible, sin inventarla).
pub fn near_share() -> Option<bool> {
    crate::registry::read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\CDP",
        "NearShareChannelUserAuthzPolicy",
    )
    .map(|v| v > 0)
}

/// Escribe el DWORD oficial de Windows para Compartir en proximidad.
pub fn set_near_share(on: bool) -> bool {
    if near_share().is_none() {
        return false;
    }
    crate::registry::write_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\CDP",
        "NearShareChannelUserAuthzPolicy",
        if on { 1 } else { 0 },
    ) && near_share() == Some(on)
}

/// Pista actual según GSMTC (`MediaControl.GetArtwork` de Saver.cs,
/// sin reflexión: tipos WinRT directos). `position` en segundos o -1.
#[derive(Clone, Debug, Default)]
pub struct NowPlaying {
    pub key: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source: String,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub thumb: Option<std::sync::Arc<[u8]>>,
}

impl NowPlaying {
    pub fn advance(&mut self, elapsed: std::time::Duration) {
        if self.playing && self.position >= 0.0 && self.duration > 0.0 {
            self.position = (self.position + elapsed.as_secs_f64()).min(self.duration);
        }
    }
}

/// Espera un IAsyncOperation por sondeo de estado (como las radios):
/// hasta ~4 s, el timeout del `AwaitOp` del juez.
fn await_op<T: windows::core::RuntimeType>(op: windows_future::IAsyncOperation<T>) -> Option<T> {
    use windows_future::AsyncStatus;
    for _ in 0..800 {
        match op.Status() {
            Ok(AsyncStatus::Completed) => return op.GetResults().ok(),
            Ok(AsyncStatus::Started) => {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            _ => return None,
        }
    }
    None
}

type MediaReply = std::sync::mpsc::Sender<Option<NowPlaying>>;
type MediaManager = windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

#[cfg(feature = "test-harness")]
static MEDIA_OWNER_TID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[cfg(feature = "test-harness")]
pub fn media_owner_thread_id() -> u32 {
    MEDIA_OWNER_TID.load(std::sync::atomic::Ordering::Relaxed)
}

/// Lectura para trabajadores. El gestor WinRT y la última muestra viven
/// en un solo MTA, independientemente de cuántas ventanas los consulten.
pub fn now_playing() -> Option<NowPlaying> {
    request_now_playing()?
        .recv_timeout(std::time::Duration::from_secs(18))
        .ok()
        .flatten()
}

pub fn request_now_playing() -> Option<std::sync::mpsc::Receiver<Option<NowPlaying>>> {
    use std::sync::{mpsc, OnceLock};
    static OWNER: OnceLock<Option<mpsc::SyncSender<MediaReply>>> = OnceLock::new();
    let sender = OWNER
        .get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel(8);
            std::thread::Builder::new()
                .name("macdock-media".into())
                .spawn(move || media_owner(rx))
                .ok()?;
            Some(tx)
        })
        .as_ref()?;
    let (reply, result) = mpsc::channel();
    sender.try_send(reply).ok()?;
    Some(result)
}

fn media_owner(requests: std::sync::mpsc::Receiver<MediaReply>) {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::{Duration, Instant};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    #[cfg(feature = "test-harness")]
    MEDIA_OWNER_TID.store(
        crate::window::current_thread_id(),
        std::sync::atomic::Ordering::Relaxed,
    );
    let mut cached: Option<(Instant, Option<NowPlaying>)> = None;
    let mut manager = None;
    let mut initialized = false;
    loop {
        let request = match requests.recv_timeout(Duration::from_secs(10)) {
            Ok(request) => request,
            Err(RecvTimeoutError::Timeout) => {
                cached = None;
                manager = None;
                if initialized {
                    unsafe { CoUninitialize() };
                    initialized = false;
                }
                let Ok(request) = requests.recv() else { break };
                request
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if let Some((sampled, track)) = &cached {
            let age = sampled.elapsed();
            if age < Duration::from_millis(750) {
                let mut track = track.clone();
                if let Some(track) = &mut track {
                    track.advance(age);
                }
                let _ = request.send(track);
                continue;
            }
        }
        if !initialized {
            initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        }
        if initialized && manager.is_none() {
            manager = MediaManager::RequestAsync().ok().and_then(await_op);
        }
        let sampled = Instant::now();
        let track = manager
            .as_ref()
            .and_then(|manager| {
                gsmc_now_playing(manager, cached.as_ref().and_then(|(_, t)| t.as_ref()))
            })
            .or_else(fallback_now_playing);
        let mut track = track;
        if let Some(track) = &mut track {
            track.advance(sampled.elapsed());
        }
        let _ = request.send(track.clone());
        cached = Some((Instant::now(), track));
    }
    drop(manager);
    if initialized {
        unsafe { CoUninitialize() };
    }
}

fn gsmc_now_playing(mgr: &MediaManager, previous: Option<&NowPlaying>) -> Option<NowPlaying> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus;
    // Sin sesión actual, GetCurrentSession devuelve error (nulo).
    let session = mgr.GetCurrentSession().ok()?;
    let playing = session
        .GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);
    let mut position = -1.0f64;
    let mut duration = -1.0f64;
    if let Ok(tl) = session.GetTimelineProperties() {
        let end = tl
            .EndTime()
            .map(|d| d.Duration as f64 / 10_000_000.0)
            .unwrap_or(0.0);
        if end > 0.0 {
            let elapsed = tl
                .Position()
                .map(|d| d.Duration as f64 / 10_000_000.0)
                .unwrap_or(0.0);
            let mut pos = elapsed;
            if playing {
                if let Ok(upd) = tl.LastUpdatedTime() {
                    let now_ft = {
                        let unix = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default();
                        (unix.as_secs() + 11_644_473_600) * 10_000_000
                            + (unix.subsec_nanos() / 100) as u64
                    } as i64;
                    let delta = ((now_ft - upd.UniversalTime).max(0) as f64) / 10_000_000.0;
                    pos += delta;
                }
            }
            position = pos.min(end).max(0.0);
            duration = end;
        }
    }
    let props = await_op(session.TryGetMediaPropertiesAsync().ok()?)?;
    let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
    let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
    let album = props
        .AlbumTitle()
        .map(|s| s.to_string())
        .unwrap_or_default();
    if title.is_empty() && artist.is_empty() && album.is_empty() {
        return None;
    }
    let source = session
        .SourceAppUserModelId()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let key = format!("{source}|{title}|{artist}|{album}");
    let thumb = previous
        .filter(|track| track.key == key)
        .and_then(|track| track.thumb.clone())
        .or_else(|| read_thumb(&props).map(Into::into));
    Some(NowPlaying {
        key,
        title,
        artist,
        album,
        source,
        playing,
        position,
        duration,
        thumb,
    })
}

fn read_thumb(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Vec<u8>> {
    use windows::Storage::Streams::{Buffer, DataReader};
    use windows_future::AsyncStatus;
    let thumb = props.Thumbnail().ok()?;
    let stream = await_op(thumb.OpenReadAsync().ok()?)?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 8 * 1024 * 1024 {
        return None;
    }
    let buffer = Buffer::Create(size as u32).ok()?;
    let op = stream
        .ReadAsync(
            &buffer,
            size as u32,
            windows::Storage::Streams::InputStreamOptions(0),
        )
        .ok()?;
    for _ in 0..800 {
        match op.Status() {
            Ok(AsyncStatus::Completed) => break,
            Ok(AsyncStatus::Started) => {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            _ => return None,
        }
    }
    op.GetResults().ok()?;
    let len = buffer.Length().ok()? as usize;
    if len == 0 {
        return None;
    }
    let reader = DataReader::FromBuffer(&buffer).ok()?;
    let mut v = vec![0u8; len];
    reader.ReadBytes(&mut v).ok()?;
    Some(v)
}

/// Teclas multimedia del juez (`MediaControl.PlayPause/Next/Prev`):
/// VK_MEDIA_PLAY_PAUSE 0xB3, NEXT 0xB0, PREVIOUS 0xB1 vía keybd_event.
pub fn media_key(codes: &[u8]) {
    crate::win32::press_keys(codes);
}

/// Procesos con sesión de audio activa en el endpoint de
/// reproducción por defecto (`AudioSessions.ActivePids` de Saver.cs:
/// estado 1 = AudioSessionStateActive).
pub fn active_audio_pids() -> Vec<u32> {
    radio_thread(|| {
        use windows::core::Interface;
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, AudioSessionStateActive, IAudioSessionControl2,
            IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
        let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) }.ok()?;
        let mgr: IAudioSessionManager2 = unsafe { device.Activate(CLSCTX_ALL, None) }.ok()?;
        let sessions = unsafe { mgr.GetSessionEnumerator() }.ok()?;
        let count = unsafe { sessions.GetCount() }.ok()?;
        let mut pids = Vec::new();
        for i in 0..count {
            let Ok(s) = (unsafe { sessions.GetSession(i) }) else {
                continue;
            };
            let state = unsafe { s.GetState() };
            let Ok(s2) = s.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let pid = unsafe { s2.GetProcessId() };
            if state == Ok(AudioSessionStateActive) {
                if let Ok(pid) = pid {
                    if pid != 0 && !pids.contains(&pid) {
                        pids.push(pid);
                    }
                }
            }
        }
        Some(pids)
    })
    .unwrap_or_default()
}

/// Título de la ventana principal visible de un proceso (aprox. de
/// `Process.MainWindowTitle` del juez): primera ventana visible del
/// pid con título no vacío.
fn main_window_title(pid: u32) -> Option<String> {
    let mut found: Option<String> = None;
    crate::win32::enum_windows(|hwnd| {
        if crate::win32::window_process_id(hwnd) == pid && crate::win32::is_window_visible(hwnd) {
            let text = crate::win32::window_text(hwnd);
            if !text.trim().is_empty() {
                found = Some(text);
                return false;
            }
        }
        true
    });
    found
}

/// `FormatTrack` de Saver.cs: etiqueta de app por nombre de proceso y
/// recorte de sufijos de título conocidos.
fn format_track(raw_title: &str, proc_name: &str) -> (String, String) {
    let pn = proc_name.to_lowercase();
    let app = if pn.contains("spotify") {
        "Spotify"
    } else if pn.contains("music") {
        "Música"
    } else if pn.contains("vlc") {
        "VLC"
    } else if pn.contains("chrome") {
        "Chrome"
    } else if pn.contains("msedge") {
        "Edge"
    } else if pn.contains("brave") {
        "Brave"
    } else if pn.contains("firefox") {
        "Firefox"
    } else {
        proc_name
    };
    let mut title = raw_title.trim().to_string();
    for sf in [
        " - Google Chrome",
        " - Microsoft\u{200B} Edge",
        " - Microsoft Edge",
        " - Brave",
        " - YouTube",
        " \u{2014} Mozilla Firefox",
        " - VLC media player",
    ] {
        if let Some(split) = title.len().checked_sub(sf.len()) {
            if title
                .get(split..)
                .is_some_and(|tail| tail.eq_ignore_ascii_case(sf))
            {
                title.truncate(split);
                title = title.trim().to_string();
                break;
            }
        }
    }
    (title, app.to_string())
}

/// Fallback sin sesión GSMTC (`MediaControl.GetNowPlaying` de
/// Saver.cs): primero procesos audibles con título; después,
/// escaneo de procesos media (`IsMediaProcess`) con título.
fn is_media_process(pn: &str) -> bool {
    let pn = pn.to_lowercase();
    pn.contains("spotify")
        || pn.contains("applemusic")
        || pn.contains("music.ui")
        || pn.contains("vlc")
        || pn.contains("foobar")
        || pn.contains("aimp")
        || pn.contains("wmplayer")
        || pn.contains("chrome")
        || pn.contains("msedge")
        || pn.contains("brave")
        || pn.contains("firefox")
        || pn.contains("opera")
}

fn fallback_now_playing() -> Option<NowPlaying> {
    let audible = active_audio_pids();
    for &pid in &audible {
        let Some(raw) = main_window_title(pid) else {
            continue;
        };
        let path = crate::win32::process_path(pid).unwrap_or_default();
        let exe = path.rsplit(['\\', '/']).next().unwrap_or("");
        let proc = exe.strip_suffix(".exe").unwrap_or(exe);
        if proc.is_empty() {
            continue;
        }
        let (title, app) = format_track(&raw, proc);
        if title.is_empty() {
            continue;
        }
        return Some(NowPlaying {
            key: format!("{pid}|{title}|{app}"),
            title,
            artist: app.clone(),
            album: String::new(),
            source: proc.to_string(),
            playing: true,
            position: -1.0,
            duration: -1.0,
            thumb: None,
        });
    }
    // Segunda pasada del juez: procesos media con título de ventana.
    // `playing` conserva "hay procesos audibles" de la primera pasada.
    for (pid, exe) in crate::win32::process_list() {
        let proc = exe.strip_suffix(".exe").unwrap_or(&exe);
        if !is_media_process(proc) {
            continue;
        }
        let Some(raw) = main_window_title(pid) else {
            continue;
        };
        let (title, app) = format_track(&raw, proc);
        if title.is_empty() {
            continue;
        }
        return Some(NowPlaying {
            key: format!("{pid}|{title}|{app}"),
            title,
            artist: app.clone(),
            album: String::new(),
            source: proc.to_string(),
            playing: !audible.is_empty(),
            position: -1.0,
            duration: -1.0,
            thumb: None,
        });
    }
    None
}

/// Una sesión de audio por proceso (volumen por app, Ola M):
/// nombre visible, nivel 0..1 y silencio.
#[derive(Clone, Debug)]
pub struct AudioSessionInfo {
    pub pid: u32,
    pub name: String,
    pub exe_path: String,
    /// AUMID empaquetado (`Paquete!App`) si la sesión lo expone.
    pub aumid: String,
    pub active: bool,
    pub volume: f32,
    pub muted: bool,
}

fn packaged_aumid_from_instance(id: &str) -> Option<String> {
    id.rsplit('|')
        .map(str::trim)
        .find(|part| crate::shell_com::packaged_id_valid(part))
        .map(str::to_string)
}

/// AUMID de la sesión: identificador de instancia de Core Audio, luego
/// propiedades de la ruta del ejecutable y por último una ventana del
/// proceso. Solo se acepta un identificador empaquetado válido.
pub(crate) fn session_aumid(
    control: &windows::Win32::Media::Audio::IAudioSessionControl2,
    pid: u32,
    exe_path: &str,
) -> String {
    use windows::Win32::System::Com::CoTaskMemFree;
    if let Ok(pw) = unsafe { control.GetSessionInstanceIdentifier() } {
        if !pw.is_null() {
            let text = unsafe {
                let value = pw.to_string().unwrap_or_default();
                CoTaskMemFree(Some(pw.0.cast()));
                value
            };
            if let Some(id) = packaged_aumid_from_instance(&text) {
                return id;
            }
        }
    }
    let path = exe_path.trim();
    if !path.is_empty() {
        if let Some(id) = crate::shell_com::path_aumid(std::path::Path::new(path)) {
            if crate::shell_com::packaged_id_valid(&id) {
                return id;
            }
        }
    }
    let found = std::cell::RefCell::new(None);
    crate::win32::enum_windows(|hwnd| {
        if crate::win32::window_process_id(hwnd) != pid {
            return true;
        }
        if let Some(id) = crate::shell_com::window_aumid(hwnd) {
            if crate::shell_com::packaged_id_valid(&id) {
                *found.borrow_mut() = Some(id);
                return false;
            }
        }
        true
    });
    found.into_inner().unwrap_or_default()
}

fn audio_session_manager() -> Option<windows::Win32::Media::Audio::IAudioSessionManager2> {
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    let enumerator: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) }.ok()?;
    unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) }.ok()
}

/// Lista las sesiones de audio con proceso (todos los estados
/// salvo expiradas), con nombre visible o nombre del proceso.
pub fn audio_sessions() -> Vec<AudioSessionInfo> {
    radio_thread(|| {
        use windows::core::Interface;
        use windows::Win32::Media::Audio::{
            AudioSessionState, AudioSessionStateExpired, IAudioSessionControl2, ISimpleAudioVolume,
        };
        let mgr = audio_session_manager()?;
        let sessions = unsafe { mgr.GetSessionEnumerator() }.ok()?;
        let count = unsafe { sessions.GetCount() }.ok()?;
        let mut out: Vec<AudioSessionInfo> = Vec::new();
        for i in 0..count {
            let Ok(s) = (unsafe { sessions.GetSession(i) }) else {
                continue;
            };
            if unsafe { s.GetState() } == Ok(AudioSessionStateExpired) {
                continue;
            }
            let active = unsafe { s.GetState() } == Ok(AudioSessionState(1));
            let Ok(s2) = s.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = (unsafe { s2.GetProcessId() }) else {
                continue;
            };
            if pid == 0 {
                continue;
            }
            let exe_path = crate::win32::process_path(pid).unwrap_or_default();
            let mut name = String::new();
            if let Ok(pw) = unsafe { s2.GetDisplayName() } {
                if !pw.is_null() {
                    // SAFETY: Core Audio gives the caller a CoTaskMemAlloc string.
                    name = unsafe {
                        let name = pw.to_string().unwrap_or_default();
                        windows::Win32::System::Com::CoTaskMemFree(Some(pw.0.cast()));
                        name
                    };
                }
            }
            if name.is_empty() {
                let path = exe_path.clone();
                name = path
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or("Proceso")
                    .trim_end_matches(".exe")
                    .to_string();
                if name.is_empty() {
                    name = format!("Proceso {pid}");
                }
            }
            let (mut volume, mut muted) = (1.0f32, false);
            if let Ok(sv) = s2.cast::<ISimpleAudioVolume>() {
                if let Ok(v) = unsafe { sv.GetMasterVolume() } {
                    volume = v.clamp(0.0, 1.0);
                }
                if let Ok(m) = unsafe { sv.GetMute() } {
                    muted = m.as_bool();
                }
            }
            if out.iter().any(|x| x.pid == pid) {
                // Múltiples sesiones del mismo proceso: se queda la
                // primera enumerada (misma app, un control).
                continue;
            }
            let aumid = session_aumid(&s2, pid, &exe_path);
            out.push(AudioSessionInfo {
                pid,
                name,
                exe_path,
                aumid,
                active,
                volume,
                muted,
            });
        }
        Some(out)
    })
    .unwrap_or_default()
}

/// Fija nivel/silencio de todas las sesiones de un proceso
/// (volumen por app). Devuelve true si alguna se aplicó.
pub fn set_audio_session_volume(pid: u32, level: f32, muted: bool) -> bool {
    radio_thread(move || {
        use windows::core::Interface;
        use windows::Win32::Media::Audio::{IAudioSessionControl2, ISimpleAudioVolume};
        let mgr = audio_session_manager()?;
        let sessions = unsafe { mgr.GetSessionEnumerator() }.ok()?;
        let count = unsafe { sessions.GetCount() }.ok()?;
        let mut any = false;
        for i in 0..count {
            let Ok(s) = (unsafe { sessions.GetSession(i) }) else {
                continue;
            };
            let Ok(s2) = s.cast::<IAudioSessionControl2>() else {
                continue;
            };
            if unsafe { s2.GetProcessId() } != Ok(pid) {
                continue;
            }
            if let Ok(sv) = s2.cast::<ISimpleAudioVolume>() {
                let _ = unsafe { sv.SetMasterVolume(level.clamp(0.0, 1.0), std::ptr::null()) };
                let _ = unsafe { sv.SetMute(muted, std::ptr::null()) };
                any = true;
            }
        }
        Some(any)
    })
    .unwrap_or(false)
}

/// Estado de radios WinRT: (Wi-Fi, Bluetooth) encendida si se conoce.
pub fn radio_states() -> Option<(Option<bool>, Option<bool>)> {
    use windows::Devices::Radios::{Radio, RadioKind, RadioState};
    use windows_future::AsyncStatus;
    radio_thread(|| {
        let op = Radio::GetRadiosAsync().ok()?;
        let mut radios = None;
        for _ in 0..400 {
            match op.Status() {
                Ok(AsyncStatus::Started) => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Ok(_) => {
                    radios = op.GetResults().ok();
                    break;
                }
                Err(_) => return None,
            }
        }
        let radios = radios?;
        let (mut wifi, mut bt) = (None, None);
        for i in 0..radios.Size().ok()? {
            let Ok(radio) = radios.GetAt(i) else { continue };
            let Ok(kind) = radio.Kind() else { continue };
            let Ok(state) = radio.State() else { continue };
            match kind {
                RadioKind::WiFi => wifi = Some(state == RadioState::On),
                RadioKind::Bluetooth => bt = Some(state == RadioState::On),
                _ => {}
            }
        }
        Some((wifi, bt))
    })
}

/// Enciende/apaga una radio por WinRT (`SysToggles.SetRadio`).
pub fn radio_set(wifi: bool, on: bool) -> bool {
    use windows::Devices::Radios::{Radio, RadioKind, RadioState};
    use windows_future::AsyncStatus;
    radio_thread(move || {
        let op = Radio::GetRadiosAsync().ok()?;
        let mut radios = None;
        for _ in 0..400 {
            match op.Status() {
                Ok(AsyncStatus::Started) => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Ok(_) => {
                    radios = op.GetResults().ok();
                    break;
                }
                Err(_) => return Some(false),
            }
        }
        let radios = radios?;
        for i in 0..radios.Size().ok()? {
            let Ok(radio) = radios.GetAt(i) else { continue };
            let Ok(kind) = radio.Kind() else { continue };
            let target = if wifi {
                kind == RadioKind::WiFi
            } else {
                kind == RadioKind::Bluetooth
            };
            if target {
                let want = if on { RadioState::On } else { RadioState::Off };
                let op = radio.SetStateAsync(want).ok()?;
                for _ in 0..400 {
                    match op.Status() {
                        Ok(AsyncStatus::Started) => {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                        }
                        Ok(_) => return Some(true),
                        Err(_) => return Some(false),
                    }
                }
                return Some(false);
            }
        }
        Some(false)
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_timeline_advances_only_known_playing_positions() {
        let mut track = NowPlaying {
            duration: 6.0,
            position: 4.0,
            playing: true,
            ..Default::default()
        };
        track.advance(std::time::Duration::from_secs(3));
        assert_eq!(track.position, 6.0);
        track.position = -1.0;
        track.advance(std::time::Duration::from_secs(1));
        assert_eq!(track.position, -1.0);
        track.playing = false;
        track.position = 2.0;
        track.advance(std::time::Duration::from_secs(1));
        assert_eq!(track.position, 2.0);
    }

    #[test]
    fn format_track_matches_judge() {
        assert_eq!(
            format_track("Canción - YouTube", "msedge"),
            ("Canción".into(), "Edge".into())
        );
        assert_eq!(
            format_track("Tema - Spotify", "Spotify"),
            ("Tema - Spotify".into(), "Spotify".into())
        );
        assert_eq!(
            format_track("  Vídeo  ", "vlc"),
            ("Vídeo".into(), "VLC".into())
        );
    }

    #[test]
    fn app_nap_plan_excludes_never_fg_and_audible() {
        let apps = vec![
            "C:\\Apps\\Nota.exe".to_string(),
            "C:\\Apps\\Discord.exe".to_string(),
            "D:\\Otra\\spotify.exe".to_string(),
            "C:\\Apps\\Frente.exe".to_string(),
            "C:\\Apps\\Suena.exe".to_string(),
            String::new(),
        ];
        let audible = vec!["c:\\apps\\suena.exe".to_string()];
        let targets = plan_app_nap_targets(&apps, "c:\\apps\\frente.exe", &audible);
        assert_eq!(targets.len(), 1);
        assert!(targets.contains("c:\\apps\\nota.exe"));
    }

    #[test]
    fn app_nap_transitions_with_fake_backend() {
        let calls = std::cell::RefCell::new(Vec::<(u32, bool)>::new());
        let mut setter = |pid: u32, on: bool| {
            calls.borrow_mut().push((pid, on));
            true
        };
        let processes = vec![
            (10u32, "C:\\Apps\\Nota.exe".to_string()),
            (11u32, "C:\\Apps\\Frente.exe".to_string()),
            (12u32, "C:\\Apps\\Discord.exe".to_string()),
        ];
        let apps: Vec<String> = processes.iter().map(|(_, p)| p.clone()).collect();
        let mut nap = AppNap::new();
        nap.update_with(&apps, "C:\\Apps\\Frente.exe", &[], &processes, &mut setter);
        assert_eq!(nap.count(), 1);
        assert_eq!(*calls.borrow(), vec![(10, true)]);
        // La misma app pasa a primer plano: se despierta ella y
        // frena la que estaba en primer plano (como el juez).
        nap.update_with(&apps, "C:\\Apps\\Nota.exe", &[], &processes, &mut setter);
        assert_eq!(nap.count(), 1);
        assert_eq!(*calls.borrow(), vec![(10, true), (11, true), (10, false)]);
        // Despertar con todo frenado (vía wake_all_with) limpia el estado.
        nap.update_with(&apps, "C:\\Apps\\Frente.exe", &[], &processes, &mut setter);
        assert_eq!(nap.count(), 1);
        nap.wake_all_with(&mut setter);
        assert_eq!(nap.count(), 0);
        assert_eq!(calls.borrow().last(), Some(&(10, false)));
    }

    #[test]
    fn struct_sizes() {
        assert_eq!(std::mem::size_of::<BluetoothSearch>(), 40);
        assert_eq!(std::mem::size_of::<DevModeW>(), 220);
        assert_eq!(std::mem::size_of::<AvailableNetwork>(), 628);
    }

    #[test]
    fn coalescer50_last_wins_and_throttles() {
        let mut c: Coalescer50<i32> = Coalescer50::new();
        assert!(!c.has_pending());
        assert_eq!(c.take_due(0), None);
        c.offer(1);
        assert_eq!(c.take_due(0), Some(1));
        c.offer(2);
        c.offer(3);
        assert_eq!(c.take_due(49), None);
        assert_eq!(c.wait_ms(49), 1);
        assert_eq!(c.take_due(50), Some(3));
        assert!(!c.has_pending());
        assert_eq!(c.wait_ms(50), 50);
        assert_eq!(c.wait_ms(200), 0);
    }

    #[test]
    fn sid_bytes_to_string_parses() {
        let sid: [u8; 24] = [
            1, 4, 0, 0, 0, 0, 0, 5, 21, 0, 0, 0, 100, 0, 0, 0, 200, 0, 0, 0, 232, 3, 0, 0,
        ];
        assert_eq!(
            sid_bytes_to_string(&sid),
            Some("S-1-5-21-100-200-1000".to_string())
        );
        assert_eq!(sid_bytes_to_string(&sid[..10]), None);
        assert_eq!(sid_bytes_to_string(&[]), None);
    }

    #[test]
    fn ddc_target_scales_like_judge() {
        assert_eq!(ddc_target(0, 100, 0.5), 50);
        assert_eq!(ddc_target(10, 90, 1.0), 90);
        assert_eq!(ddc_target(10, 90, 0.0), 18);
        assert_eq!(ddc_target(50, 50, 0.5), 50);
        assert_eq!(ddc_target(0, 5, 0.5), 2);
    }

    #[test]
    fn lcd_byte_helpers_match_judge() {
        assert_eq!(lcd_value_from_bytes([3, 80, 40], false), 0.8);
        assert_eq!(lcd_value_from_bytes([3, 80, 40], true), 0.4);
        assert_eq!(lcd_set_bytes(0.5), [3, 50, 50]);
        assert_eq!(lcd_set_bytes(0.0), [3, 10, 10]);
        assert_eq!(lcd_set_bytes(2.0), [3, 100, 100]);
        assert_eq!(lcd_set_bytes(0.85), [3, 85, 85]);
    }

    #[test]
    fn gamma_marker_roundtrip_legacy_and_bad_lines() {
        assert_eq!(std::mem::size_of::<DisplayDeviceRaw>(), 840);
        let mut ramp = GammaRampRaw {
            red: [0; 256],
            green: [0; 256],
            blue: [0; 256],
        };
        ramp.red[255] = 65535;
        ramp.green[255] = 60000;
        ramp.blue[128] = 12345;
        let entries = vec![("\\\\.\\DISPLAY1".to_string(), ramp)];
        let text = gamma_marker_text(&entries);
        assert!(text.starts_with("V2\r\n"));
        match parse_gamma_marker(&text) {
            GammaMarkerContent::Entries(parsed, bad) => {
                assert!(!bad);
                assert_eq!(parsed.len(), 1);
                assert_eq!(parsed[0].0, "\\\\.\\DISPLAY1");
                assert_eq!(parsed[0].1.red, ramp.red);
                assert_eq!(parsed[0].1.blue, ramp.blue);
            }
            GammaMarkerContent::Legacy => panic!("V2 debe parsear como entradas"),
        }
        // Legacy (solo fecha) y vacío: sin tabla recuperable.
        assert!(matches!(
            parse_gamma_marker("05/12/2026 10:00:00\r\n"),
            GammaMarkerContent::Legacy
        ));
        assert!(matches!(parse_gamma_marker(""), GammaMarkerContent::Legacy));
        // Línea mala no pierde las buenas.
        let mut mixed = String::from("V2\r\nsin-barra\n");
        mixed.push_str(text.trim_end());
        mixed.push_str("\n|basura\n");
        match parse_gamma_marker(&mixed) {
            GammaMarkerContent::Entries(parsed, bad) => {
                assert!(bad);
                assert_eq!(parsed.len(), 1);
            }
            GammaMarkerContent::Legacy => panic!("debe ser V2"),
        }
    }

    #[test]
    fn read_only_queries_do_not_crash() {
        let _ = power_active_scheme();
        let _ = power_suspend_allowed();
        let _ = is_elevated();
        let _ = same_user();
        let _ = display_frequency(None);
        // No molestar solo se lee en tests (nunca se escribe: ver set_dnd).
        let _ = get_dnd();
    }

    #[test]
    fn output_peak_rejects_invalid_synthetic_samples() {
        assert_eq!(valid_output_peak(0.0), Some(0.0));
        assert_eq!(valid_output_peak(0.625), Some(0.625));
        assert_eq!(valid_output_peak(1.0), Some(1.0));
        for value in [-0.001, 1.001, f32::NAN, f32::INFINITY] {
            assert_eq!(valid_output_peak(value), None);
        }
    }
}
