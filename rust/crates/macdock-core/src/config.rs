//! Puerto de `Config` (`Dock.cs`): lectura/escritura de `config.ini` con
//! los mismos valores por defecto, clamps, alias y orden de guardado.
//! El texto guardado usa CRLF y la misma cabecera que el original.

use std::collections::BTreeMap;

/// `ControlCenter.ClampGlassIntensity` (ControlCenterCapsules.cs).
pub fn clamp_glass(value: i32) -> i32 {
    value.clamp(0, 100)
}

pub const DEFAULT_PIECE_ORDER: &str = "0213456789";
pub const DEFAULT_PIECE_SIZES: &str = "0000000011";

/// `ControlCenter.ValidatePieceOrder`.
pub fn validate_piece_order(value: Option<&str>) -> String {
    let Some(value) = value else {
        return DEFAULT_PIECE_ORDER.to_string();
    };
    let bytes = value.as_bytes();
    if bytes.len() != 10 {
        return DEFAULT_PIECE_ORDER.to_string();
    }
    let mut seen: u32 = 0;
    for &c in bytes {
        let id = c.wrapping_sub(b'0') as i32;
        if !(0..=9).contains(&id) || (seen & (1u32 << id)) != 0 {
            return DEFAULT_PIECE_ORDER.to_string();
        }
        seen |= 1u32 << id;
    }
    value.to_string()
}

/// `ControlCenter.ValidatePieceSizes` (ScreenPiece=8..9 deben ser '1').
pub fn validate_piece_sizes(value: Option<&str>) -> String {
    let Some(value) = value else {
        return DEFAULT_PIECE_SIZES.to_string();
    };
    let bytes = value.as_bytes();
    if bytes.len() != 10 {
        return DEFAULT_PIECE_SIZES.to_string();
    }
    for (i, &c) in bytes.iter().enumerate() {
        let ok = if i >= 8 {
            c == b'1'
        } else {
            c == b'0' || c == b'1'
        };
        if !ok {
            return DEFAULT_PIECE_SIZES.to_string();
        }
    }
    value.to_string()
}

pub const ISLA_HOVER_STEP_MS: i32 = 50;

pub fn normalize_isla_hover_ms(value: i32) -> i32 {
    ((value / ISLA_HOVER_STEP_MS) * ISLA_HOVER_STEP_MS).clamp(150, 1500)
}

/// `Island.BoundOffset`.
pub fn bound_offset(value: i32) -> i32 {
    value.clamp(-16384, 16384)
}

/// `Config.CleanCity`.
pub fn clean_city(value: &str) -> String {
    if value.trim().is_empty() {
        return String::new();
    }
    let trimmed = value.trim();
    let truncated: String = trimmed.chars().take(64).collect();
    if truncated.chars().any(|c| c.is_control() || c == '|') {
        return String::new();
    }
    truncated
}

fn percent_decode(s: &str) -> Result<String, ()> {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(());
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).map_err(|_| ())?;
            let v = u8::from_str_radix(hex, 16).map_err(|_| ())?;
            out.push(v);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| ())
}

fn percent_encode(s: &str) -> String {
    // Uri.EscapeDataString: deja sin escapar A-Za-z0-9-_.~
    let mut out = String::new();
    for &b in s.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerLook {
    pub disc: bool,
    pub lyrics: bool,
    pub artist: bool,
    pub progress: bool,
    pub controls: bool,
    pub mix_label: bool,
    pub disc_style: i32,
    pub accent: i32,
    pub opacity: i32,
    pub radius: i32,
}

impl Default for PlayerLook {
    fn default() -> Self {
        Self {
            disc: true,
            lyrics: true,
            artist: true,
            progress: true,
            controls: true,
            mix_label: true,
            disc_style: 0,
            accent: 0,
            opacity: 100,
            radius: 26,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub widgets: [crate::widgets::WidgetOptions; 3],
    pub glass_surfaces: [crate::glass::Optics; 6],
    pub widget_clock: crate::widgets::ClockOptions,
    pub widgets_above: bool,
    pub icon_size: i32,
    pub magnification: f32,
    pub magnifier_quality: i32,
    pub game_mode: crate::game_mode::Options,
    pub reserve_space: bool,
    pub auto_hide: bool,
    pub auto_refresh: bool,
    pub app_nap: bool,
    pub hot_corners: bool,
    pub menu_bar: bool,
    pub menu_bar_auto_hide: bool,
    pub mostrar_iconos_ocultos: bool,
    pub idioma_teclado: bool,
    pub barra_minima: bool,
    pub menu_sistema_compacto: bool,
    pub auto_theme: bool,
    pub use_finder: bool,
    pub spotlight_key: bool,
    pub lanzador_en_dock: bool,
    pub inicio_en_dock: bool,
    pub lanzador_en_barra: bool,
    pub lanzador_tecla_win: bool,
    pub lanzador_atajo: i32,
    pub lanzador_buscador_web: i32,
    pub lanzador_categorias: bool,
    pub lanzador_anclados_iniciales: bool,
    pub lanzador_herramientas: bool,
    pub lanzador_vidrio: bool,
    pub lanzador_perfil_vidrio: Option<crate::glass::GlassMode>,
    pub lanzador_vidrio_intensidad: i32,
    pub lanzador_vidrio_desenfoque: i32,
    pub lanzador_esquina: i32,
    pub quick_look_explorer: bool,
    pub desktop_menu: bool,
    pub spotlight_history: bool,
    pub finder_hidden: bool,
    pub battery_hub: bool,
    pub perifericos_dock: bool,
    pub perifericos_isla: bool,
    pub perifericos_centro: bool,
    pub perifericos_porcentaje: bool,
    pub perifericos_lado: i32,
    pub perifericos_color: i32,
    pub perifericos_forma: i32,
    pub finder_default_view: i32,
    pub light_from: (i32, i32),
    pub dark_from: (i32, i32),
    pub hide_taskbar: bool,
    pub clock12h: bool,
    /// Legacy, solo migración a AnimVentanas.
    pub anim_apertura: bool,
    pub anim_ventanas: bool,
    pub anim_abrir_scale: bool,
    pub anim_min_genie: bool,
    pub anim_launch_bounce: bool,
    pub anim_genie_vel: i32,
    pub vista_previa: bool,
    pub mostrar_aplicaciones_abiertas: bool,
    pub anim_cerrar_scale: bool,
    pub magnify: bool,
    pub diagnostico: bool,
    pub volume_hud: bool,
    pub volumen_app_dock: bool,
    pub volumen_app_menu: bool,
    pub volumen_app_centro: bool,
    pub volumen_app_paso: i32,
    pub volumen_app_osd: bool,
    pub volumen_app_osd_seg: f32,
    pub volumen_app_agrupar: i32,
    pub volumen_app_sistema: bool,
    pub volumen_app_ocultas: Vec<String>,
    pub volume_hud_style: i32,
    pub volume_hud_position: i32,
    pub volume_hud_duration_ms: i32,
    pub isla: bool,
    pub isla_media: bool,
    pub musica_letras_en_linea: bool,
    pub musica_centro: bool,
    pub musica_ventana: bool,
    pub musica_tamano: i32,
    pub player_look: PlayerLook,
    pub musica_visualizador: bool,
    pub isla_bateria: bool,
    pub isla_letras: bool,
    pub isla_prioridad: i32,
    pub isla_tamano: i32,
    pub isla_ojos: i32,
    pub isla_parpadeo: bool,
    pub isla_reposo: i32,
    pub isla_brillo: bool,
    pub isla_vidrio: bool,
    pub isla_brillo_caratula: bool,
    pub isla_recordar_panel: bool,
    pub isla_ultimo_panel: i32,
    pub isla_modo: i32,
    pub isla_ancho: i32,
    pub isla_escala: i32,
    pub isla_tema: i32,
    pub isla_umbral_bateria: i32,
    pub isla_aviso_seg: i32,
    pub isla_posicion: i32,
    pub isla_separacion: i32,
    pub isla_movible: bool,
    pub isla_panel_hoy: bool,
    pub isla_panel_sistema: bool,
    pub isla_dx: i32,
    pub isla_dy: i32,
    pub isla_animaciones: i32,
    pub isla_auto_contraer: bool,
    pub isla_expandir_hover: bool,
    pub isla_expandir_eventos: bool,
    pub isla_auto_contraer_seg: i32,
    pub isla_expandir_hover_ms: i32,
    pub centro_estilo: i32,
    pub centro_piezas: i32,
    pub centro_vidrio: bool,
    pub centro_perfil_vidrio: Option<crate::glass::GlassMode>,
    pub centro_vidrio_intensidad: i32,
    pub centro_vidrio_desenfoque: i32,
    pub centro_orden: String,
    pub centro_tamanos: String,
    pub isla_clima: bool,
    pub isla_ciudad: String,
    /// `BatteryHubDevice=id|nombre`, en orden de inserción (como el Dictionary).
    pub battery_names: Vec<(String, String)>,
}

impl Default for Config {
    /// Defaults de los inicializadores de campo en `Dock.cs` (líneas 256-376).
    /// Ojo: al arrancar sin `config.ini`, el original además pone
    /// `LanzadorAncladosIniciales=true` antes de guardar (ver `load`).
    fn default() -> Self {
        Config {
            widgets: Default::default(),
            glass_surfaces: Default::default(),
            widget_clock: Default::default(),
            widgets_above: false,
            icon_size: 48,
            magnification: 1.8,
            magnifier_quality: 2,
            game_mode: crate::game_mode::Options::default(),
            reserve_space: false,
            auto_hide: true,
            auto_refresh: false,
            app_nap: false,
            hot_corners: false,
            menu_bar: true,
            menu_bar_auto_hide: false,
            mostrar_iconos_ocultos: true,
            idioma_teclado: true,
            barra_minima: false,
            menu_sistema_compacto: true,
            auto_theme: false,
            use_finder: true,
            spotlight_key: true,
            lanzador_en_dock: true,
            inicio_en_dock: true,
            lanzador_en_barra: false,
            lanzador_tecla_win: false,
            lanzador_atajo: 1,
            lanzador_buscador_web: 0,
            lanzador_categorias: true,
            lanzador_anclados_iniciales: false,
            lanzador_herramientas: false,
            lanzador_vidrio: false,
            lanzador_perfil_vidrio: None,
            lanzador_vidrio_intensidad: 65,
            lanzador_vidrio_desenfoque: 35,
            lanzador_esquina: 0,
            quick_look_explorer: false,
            desktop_menu: false,
            spotlight_history: true,
            finder_hidden: false,
            battery_hub: true,
            perifericos_dock: true,
            perifericos_isla: true,
            perifericos_centro: false,
            perifericos_porcentaje: true,
            perifericos_lado: 1,
            perifericos_color: 0,
            perifericos_forma: 0,
            finder_default_view: 0,
            light_from: (7, 0),
            dark_from: (18, 30),
            hide_taskbar: true,
            clock12h: false,
            anim_apertura: false,
            anim_ventanas: false,
            anim_abrir_scale: false,
            anim_min_genie: false,
            anim_launch_bounce: false,
            anim_genie_vel: -1,
            vista_previa: true,
            mostrar_aplicaciones_abiertas: true,
            anim_cerrar_scale: false,
            magnify: true,
            diagnostico: false,
            volume_hud: false,
            volumen_app_dock: true,
            volumen_app_menu: true,
            volumen_app_centro: true,
            volumen_app_paso: 5,
            volumen_app_osd: true,
            volumen_app_osd_seg: 1.5,
            volumen_app_agrupar: 0,
            volumen_app_sistema: false,
            volumen_app_ocultas: Vec::new(),
            volume_hud_style: 0,
            volume_hud_position: 0,
            volume_hud_duration_ms: 1500,
            isla: false,
            isla_media: false,
            musica_letras_en_linea: false,
            musica_centro: true,
            musica_ventana: false,
            musica_tamano: 1,
            player_look: PlayerLook::default(),
            musica_visualizador: true,
            isla_bateria: false,
            isla_letras: false,
            isla_prioridad: 0,
            isla_tamano: 1,
            isla_ojos: 0,
            isla_parpadeo: false,
            isla_reposo: 0,
            isla_brillo: true,
            isla_vidrio: true,
            isla_brillo_caratula: true,
            isla_recordar_panel: true,
            isla_ultimo_panel: 0,
            isla_modo: 0,
            isla_ancho: 1,
            isla_escala: 100,
            isla_tema: 0,
            isla_umbral_bateria: 20,
            isla_aviso_seg: 4,
            isla_posicion: 0,
            isla_separacion: 8,
            isla_movible: true,
            isla_panel_hoy: true,
            isla_panel_sistema: true,
            isla_dx: 0,
            isla_dy: 0,
            isla_animaciones: 1,
            isla_auto_contraer: false,
            isla_expandir_hover: false,
            isla_expandir_eventos: false,
            isla_auto_contraer_seg: 5,
            isla_expandir_hover_ms: 350,
            centro_estilo: 0,
            centro_piezas: 1023,
            centro_vidrio: true,
            centro_perfil_vidrio: None,
            centro_vidrio_intensidad: 65,
            centro_vidrio_desenfoque: 35,
            centro_orden: DEFAULT_PIECE_ORDER.to_string(),
            centro_tamanos: DEFAULT_PIECE_SIZES.to_string(),
            isla_clima: false,
            isla_ciudad: String::new(),
            battery_names: Vec::new(),
        }
    }
}

fn parse_hhmm(v: &str) -> Option<(i32, i32)> {
    // TimeSpan.TryParse acepta "h:mm" (y formas más largas que aquí no
    // aparecen: el propio Save escribe siempre "hh:mm").
    let (h, rest) = v.split_once(':')?;
    let h: i32 = h.trim().parse().ok()?;
    let m: i32 = rest.trim().parse().ok()?;
    if (0..24).contains(&h) && (0..60).contains(&m) {
        Some((h, m))
    } else {
        None
    }
}

impl Config {
    pub fn fast_motion_magnifier(&self, scale: f32) -> bool {
        match self.magnifier_quality {
            0 => false,
            1 => true,
            _ => scale >= 1.5,
        }
    }

    pub fn battery_name(&self, id: &str) -> Option<&str> {
        self.battery_names
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(id))
            .map(|(_, v)| v.as_str())
    }

    pub fn battery_hidden(&self, id: &str) -> bool {
        self.battery_name(id) == Some("")
    }

    /// `Config.SetBatteryName`.
    pub fn set_battery_name(&mut self, id: &str, name: &str) {
        if id.is_empty()
            || id.chars().count() > 512
            || name.chars().count() > 64
            || name.chars().any(|c| c.is_control())
        {
            return;
        }
        if let Some(slot) = self
            .battery_names
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(id))
        {
            slot.1 = name.to_string();
            return;
        }
        if self.battery_names.len() < 256 {
            self.battery_names.push((id.to_string(), name.to_string()));
        }
    }

    pub fn has_hidden_peripherals(&self) -> bool {
        self.battery_names.iter().any(|(_, v)| v.is_empty())
    }

    pub fn unhide_peripherals(&mut self) {
        self.battery_names.retain(|(_, v)| !v.is_empty());
    }

    fn read_battery_name(&mut self, entry: &str) {
        let Some(split) = entry.find('|') else { return };
        if split < 1 || entry.chars().count() > 2400 {
            return;
        }
        if let (Ok(id), Ok(name)) = (
            percent_decode(&entry[..split]),
            percent_decode(&entry[split + 1..]),
        ) {
            self.set_battery_name(&id, &name);
        }
    }

    /// Lectura equivalente al bucle del constructor `Config(string p)` de
    /// `Dock.cs` (sin el `Save()` inmediato si falta el archivo).
    pub fn parse(text: &str) -> Config {
        let mut cfg = Config::default();
        let mut have_master = false;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let Some(eq) = line.find('=') else { continue };
            let k = line[..eq].trim().to_lowercase();
            let v = line[eq + 1..].trim();
            let is1 = v == "1";
            let iv: Option<i32> = v.parse().ok();
            if let Some(surface) = k.strip_prefix("vidrio.").and_then(|key| {
                crate::glass::Surface::ALL
                    .into_iter()
                    .find(|surface| surface.key() == key)
            }) {
                cfg.glass_surfaces[surface as usize] = crate::glass::Optics::parse(v);
                continue;
            }
            match k.as_str() {
                "widgetreloj" | "widgetcalendario" | "widgetbateria" => {
                    use crate::widgets::Widget::*;
                    let widget = match k.as_str() {
                        "widgetreloj" => Clock,
                        "widgetcalendario" => Calendar,
                        _ => Battery,
                    };
                    cfg.widgets[widget.index()] = crate::widgets::WidgetOptions::parse(v);
                }
                "widgetrelojanalogico" => cfg.widget_clock.analog = is1,
                "widgetreloj12h" => cfg.widget_clock.twelve_hour = is1,
                "widgetrelojsegundos" => cfg.widget_clock.seconds = is1,
                "widgetrelojfecha" => cfg.widget_clock.date = is1,
                "widgetsubicacion" => cfg.widgets_above = is1,
                "iconsize" => {
                    if let Some(i) = iv {
                        cfg.icon_size = i.clamp(24, 96)
                    }
                }
                "magnification" => {
                    if let Some(f) = v.parse::<f32>().ok().filter(|f| !f.is_nan()) {
                        cfg.magnification = f.clamp(1.0, 2.5)
                    }
                }
                "reservespace" => cfg.reserve_space = is1,
                "hidetaskbar" => cfg.hide_taskbar = is1,
                "clock12h" => cfg.clock12h = is1,
                "animapertura" => cfg.anim_apertura = is1,
                "animventanas" => {
                    cfg.anim_ventanas = is1;
                    have_master = true;
                }
                "animabrirscale" => cfg.anim_abrir_scale = is1,
                "animmingenie" => cfg.anim_min_genie = is1,
                "animlaunchbounce" => cfg.anim_launch_bounce = is1,
                "animgenievel" => {
                    if let Some(i) = iv {
                        if (0..=2).contains(&i) {
                            cfg.anim_genie_vel = i
                        }
                    }
                }
                "vistaprevia" => cfg.vista_previa = is1,
                "mostraraplicacionesabiertas" => cfg.mostrar_aplicaciones_abiertas = is1,
                "animcerrarscale" | "animcerrascale" => cfg.anim_cerrar_scale = is1,
                "diagnostico" => cfg.diagnostico = is1,
                "isla" => cfg.isla = is1,
                "islamedia" => cfg.isla_media = is1,
                "lanzadorperfilvidrio" => {
                    cfg.lanzador_perfil_vidrio = iv.and_then(crate::glass::GlassMode::from_setting);
                }
                "centroperfilvidrio" => {
                    cfg.centro_perfil_vidrio = iv.and_then(crate::glass::GlassMode::from_setting);
                }
                "musicaletrasenlinea" => cfg.musica_letras_en_linea = is1,
                "musicacentro" => cfg.musica_centro = is1,
                "musicaventana" => cfg.musica_ventana = is1,
                "musicatamano" => {
                    if let Some(i) = iv {
                        cfg.musica_tamano = i.clamp(0, 2);
                    }
                }
                "musicavisualizador" => cfg.musica_visualizador = is1,
                "musicadisco" => cfg.player_look.disc = is1,
                "musicaletras" => cfg.player_look.lyrics = is1,
                "musicaartista" => cfg.player_look.artist = is1,
                "musicaprogreso" => cfg.player_look.progress = is1,
                "musicacontroles" => cfg.player_look.controls = is1,
                "musicaetiquetamezcla" => cfg.player_look.mix_label = is1,
                "musicaestilodisco" => {
                    if let Some(i) = iv {
                        cfg.player_look.disc_style = i.clamp(0, 2);
                    }
                }
                "musicaacento" => {
                    if let Some(i) = iv {
                        cfg.player_look.accent = i.clamp(0, 4);
                    }
                }
                "musicaopacidad" => {
                    if let Some(i) = iv {
                        cfg.player_look.opacity = i.clamp(80, 100);
                    }
                }
                "musicaradio" => {
                    if let Some(i) = iv {
                        cfg.player_look.radius = i.clamp(0, 40);
                    }
                }
                "volumenappdock" => cfg.volumen_app_dock = is1,
                "volumenappmenu" => cfg.volumen_app_menu = is1,
                "volumenappcentro" => cfg.volumen_app_centro = is1,
                "volumenapppaso" => {
                    if let Some(i) = iv {
                        cfg.volumen_app_paso = i.clamp(1, 10);
                    }
                }
                "volumenapposd" => cfg.volumen_app_osd = is1,
                "volumenapposdseg" => {
                    if let Ok(v) = v.replace(',', ".").parse::<f32>() {
                        cfg.volumen_app_osd_seg = if v.is_finite() {
                            v.clamp(0.5, 5.0)
                        } else {
                            1.5
                        };
                    }
                }
                "volumenappagrupar" => {
                    if let Some(i) = iv {
                        cfg.volumen_app_agrupar = i.clamp(0, 1);
                    }
                }
                "volumenappsistema" => cfg.volumen_app_sistema = is1,
                "volumenappocultas" => {
                    cfg.volumen_app_ocultas = v
                        .split(['|', ';'])
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .take(64)
                        .map(str::to_string)
                        .collect();
                }
                "islabateria" => cfg.isla_bateria = is1,
                "islaletras" => cfg.isla_letras = is1,
                "islaprioridad" => {
                    if let Some(i) = iv {
                        cfg.isla_prioridad = i.clamp(0, 1)
                    }
                }
                "islatamano" => {
                    if let Some(i) = iv {
                        cfg.isla_tamano = i.clamp(0, 2)
                    }
                }
                "islaojos" => {
                    if let Some(i) = iv {
                        cfg.isla_ojos = i.clamp(0, 3)
                    }
                }
                "islareposo" => {
                    if let Some(i) = iv {
                        cfg.isla_reposo = i.clamp(0, 1)
                    }
                }
                "islabrillo" => {
                    if v == "0" || v == "1" {
                        cfg.isla_brillo = is1
                    }
                }
                "islavidrio" => {
                    if let Some(i) = iv {
                        cfg.isla_vidrio = i > 0
                    }
                }
                "islabrillocaratula" => {
                    if v == "0" || v == "1" {
                        cfg.isla_brillo_caratula = is1
                    }
                }
                "islarecordarpanel" => {
                    if v == "0" || v == "1" {
                        cfg.isla_recordar_panel = is1
                    }
                }
                "islaultimopanel" => {
                    if let Some(i) = iv {
                        cfg.isla_ultimo_panel = i.clamp(0, 1)
                    }
                }
                "islaparpadeo" => cfg.isla_parpadeo = is1,
                "islamodo" => {
                    if let Some(i) = iv {
                        cfg.isla_modo = i.clamp(0, 2)
                    }
                }
                "islaposicion" => {
                    if let Some(i) = iv {
                        cfg.isla_posicion = i.clamp(0, 1)
                    }
                }
                "islaseparacion" => {
                    if let Some(i) = iv {
                        cfg.isla_separacion = i.clamp(4, 16)
                    }
                }
                "islamovible" => {
                    if let Some(i) = iv {
                        cfg.isla_movible = i > 0
                    }
                }
                "islapanelhoy" => {
                    if let Some(i) = iv {
                        cfg.isla_panel_hoy = i > 0
                    }
                }
                "islapanelsistema" => {
                    if let Some(i) = iv {
                        cfg.isla_panel_sistema = i > 0
                    }
                }
                "isladx" => {
                    if let Some(i) = iv {
                        cfg.isla_dx = bound_offset(i)
                    }
                }
                "islady" => {
                    if let Some(i) = iv {
                        cfg.isla_dy = bound_offset(i)
                    }
                }
                "islaanimaciones" => {
                    if let Some(i) = iv {
                        cfg.isla_animaciones = i.clamp(0, 2)
                    }
                }
                "lanzadorendock" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_en_dock = is1
                    }
                }
                "inicioendock" => {
                    if v == "0" || v == "1" {
                        cfg.inicio_en_dock = is1
                    }
                }
                "lanzadorenbarra" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_en_barra = is1
                    }
                }
                "lanzadorteclawin" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_tecla_win = is1
                    }
                }
                "lanzadoratajo" => {
                    if let Some(i) = iv {
                        cfg.lanzador_atajo = i.clamp(0, 3)
                    }
                }
                "lanzadorbuscadorweb" => {
                    if let Some(i) = iv {
                        cfg.lanzador_buscador_web = i.clamp(0, 3)
                    }
                }
                "lanzadorcategorias" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_categorias = is1
                    }
                }
                "lanzadorherramientas" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_herramientas = is1
                    }
                }
                "lanzadorancladosiniciales" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_anclados_iniciales = is1
                    }
                }
                "lanzadorvidrio" => {
                    if v == "0" || v == "1" {
                        cfg.lanzador_vidrio = is1
                    }
                }
                "lanzadorvidriointensidad" => {
                    if let Some(i) = iv {
                        cfg.lanzador_vidrio_intensidad = clamp_glass(i)
                    }
                }
                "lanzadorvidriodesenfoque" => {
                    if let Some(i) = iv {
                        cfg.lanzador_vidrio_desenfoque = clamp_glass(i)
                    }
                }
                "lanzadoresquina" => {
                    if let Some(i) = iv {
                        cfg.lanzador_esquina = i.clamp(0, 4)
                    }
                }
                "islaautocontraer" => {
                    if let Some(i) = iv {
                        cfg.isla_auto_contraer = i != 0
                    }
                }
                "islaautocontraerseg" => {
                    if let Some(i) = iv {
                        cfg.isla_auto_contraer_seg = i.clamp(1, 60)
                    }
                }
                "islaexpandirhover" => {
                    if let Some(i) = iv {
                        cfg.isla_expandir_hover = i != 0
                    }
                }
                "islaexpandirhoverms" => {
                    if let Some(i) = iv {
                        cfg.isla_expandir_hover_ms = normalize_isla_hover_ms(i)
                    }
                }
                "islaexpandireventos" => {
                    if let Some(i) = iv {
                        cfg.isla_expandir_eventos = i != 0
                    }
                }
                "centroestilo" => {
                    if let Some(i) = iv {
                        cfg.centro_estilo = i.clamp(0, 1)
                    }
                }
                "centrovidrio" => {
                    if let Some(i) = iv {
                        cfg.centro_vidrio = i != 0
                    }
                }
                "centrovidriointensidad" => {
                    if let Some(i) = iv {
                        cfg.centro_vidrio_intensidad = clamp_glass(i)
                    }
                }
                "centrovidriodesenfoque" => {
                    if let Some(i) = iv {
                        cfg.centro_vidrio_desenfoque = clamp_glass(i)
                    }
                }
                "centropiezas" => {
                    if let Some(i) = iv {
                        cfg.centro_piezas = i.clamp(0, 1023)
                    }
                }
                "centroorden" => cfg.centro_orden = validate_piece_order(Some(v)),
                "centrotamanos" => cfg.centro_tamanos = validate_piece_sizes(Some(v)),
                "islaancho" => {
                    if let Some(i) = iv {
                        cfg.isla_ancho = i.clamp(0, 2)
                    }
                }
                "islaescala" => {
                    if let Some(i) = iv {
                        cfg.isla_escala = ((i / 10) * 10).clamp(80, 130)
                    }
                }
                "islatema" => {
                    if let Some(i) = iv {
                        cfg.isla_tema = i.clamp(0, 2)
                    }
                }
                "islaumbralbateria" => {
                    if let Some(i) = iv {
                        cfg.isla_umbral_bateria = i.clamp(5, 50)
                    }
                }
                "islaavisoseg" => {
                    if let Some(i) = iv {
                        cfg.isla_aviso_seg = i.clamp(2, 10)
                    }
                }
                "islaclima" => cfg.isla_clima = is1,
                "islaciudad" => cfg.isla_ciudad = clean_city(v),
                "volumehud" => cfg.volume_hud = is1,
                "volumehudstyle" => {
                    if let Some(i) = iv {
                        if (0..=1).contains(&i) {
                            cfg.volume_hud_style = i
                        }
                    }
                }
                "volumehudposition" => {
                    if let Some(i) = iv {
                        cfg.volume_hud_position = if i == 1 { 1 } else { 0 }
                    }
                }
                "volumehuddurationms" => {
                    if let Some(i) = iv {
                        cfg.volume_hud_duration_ms = match i {
                            600 | 1000 => 1000,
                            1800 | 2500 => 2500,
                            980 | 1500 => 1500,
                            _ => cfg.volume_hud_duration_ms,
                        };
                    }
                }
                "magnify" => cfg.magnify = is1,
                "magnifierquality" => {
                    if let Some(value @ 0..=2) = iv {
                        cfg.magnifier_quality = value;
                    }
                }
                "modojuego" => {
                    if let Some(mode) = iv.and_then(crate::game_mode::Mode::from_index) {
                        cfg.game_mode.mode = mode;
                    }
                }
                "modojuegovidrioestatico" => cfg.game_mode.static_glass = is1,
                "modojuegopausarlecturas" => cfg.game_mode.pause_updates = is1,
                "modojuegoocultarpantallacompleta" => cfg.game_mode.hide_fullscreen = is1,
                "modojuegosinenganches" => cfg.game_mode.remove_hooks = is1,
                "modojuegoprioridadbaja" => cfg.game_mode.lower_priority = is1,
                "juegosmanuales" => cfg.game_mode.games = crate::game_mode::executable_names(v),
                "juegosignorar" => cfg.game_mode.ignore = crate::game_mode::executable_names(v),
                "autohide" => cfg.auto_hide = is1,
                "autorefresh" => cfg.auto_refresh = is1,
                "appnap" => cfg.app_nap = is1,
                "hotcorners" => cfg.hot_corners = is1,
                "menubar" => cfg.menu_bar = is1,
                "menubarautohide" => cfg.menu_bar_auto_hide = is1,
                "mostrariconosocultos" => {
                    if v == "0" || v == "1" {
                        cfg.mostrar_iconos_ocultos = is1
                    }
                }
                "idiomateclado" => {
                    if v == "0" || v == "1" {
                        cfg.idioma_teclado = is1
                    }
                }
                "barraminima" => cfg.barra_minima = is1,
                "menusistemacompacto" => cfg.menu_sistema_compacto = is1,
                "autotheme" => cfg.auto_theme = is1,
                "usefinder" => cfg.use_finder = is1,
                "spotlight" => cfg.spotlight_key = is1,
                "spotlighthistory" => {
                    if let Some(i) = iv {
                        cfg.spotlight_history = i.clamp(0, 1) == 1
                    }
                }
                "batteryhub" => {
                    if let Some(i) = iv {
                        cfg.battery_hub = i.clamp(0, 1) == 1
                    }
                }
                "perifericosdock" => cfg.perifericos_dock = is1,
                "perifericosisla" => cfg.perifericos_isla = is1,
                "perifericoscentro" => cfg.perifericos_centro = is1,
                "perifericoslado" => {
                    if let Some(i) = iv {
                        cfg.perifericos_lado = i.clamp(0, 1)
                    }
                }
                "perifericoscolor" => {
                    if let Some(i) = iv {
                        cfg.perifericos_color = i.clamp(0, 8)
                    }
                }
                "perifericosforma" => {
                    if let Some(i) = iv {
                        cfg.perifericos_forma = i.clamp(0, 1)
                    }
                }
                "perifericosporcentaje" => cfg.perifericos_porcentaje = is1,
                "batteryhubdevice" => cfg.read_battery_name(v),
                "finderhidden" => {
                    if let Some(i) = iv {
                        cfg.finder_hidden = i.clamp(0, 1) == 1
                    }
                }
                "finderdefaultview" => {
                    if let Some(i) = iv {
                        cfg.finder_default_view = i.clamp(0, 3)
                    }
                }
                "quicklookexplorer" => cfg.quick_look_explorer = is1,
                "desktopmenu" => cfg.desktop_menu = is1,
                "lightfrom" => {
                    if let Some(t) = parse_hhmm(v) {
                        cfg.light_from = t
                    }
                }
                "darkfrom" => {
                    if let Some(t) = parse_hhmm(v) {
                        cfg.dark_from = t
                    }
                }
                _ => {}
            }
        }
        // Migración: AnimApertura (legacy) -> AnimVentanas si no había clave nueva.
        if !have_master && cfg.anim_apertura {
            cfg.anim_ventanas = true;
        }
        cfg
    }

    /// Texto de `Config.Save()` byte a byte (CRLF, orden y formato incluidos).
    pub fn to_ini_text(&self) -> String {
        fn b(v: bool) -> i32 {
            if v {
                1
            } else {
                0
            }
        }
        fn hhmm(t: (i32, i32)) -> String {
            format!("{:02}:{:02}", t.0, t.1)
        }
        let mut s = String::from(
            "# Configuracion del dock. Cambia un valor, guarda y reinicia el dock.\r\n",
        );
        let mut line = |key: &str, val: String| {
            s.push_str(key);
            s.push('=');
            s.push_str(&val);
            s.push_str("\r\n");
        };
        line("IconSize", self.icon_size.to_string());
        line("Magnification", format!("{}", self.magnification));
        line("Magnify", b(self.magnify).to_string());
        line("MagnifierQuality", self.magnifier_quality.to_string());
        line("ModoJuego", self.game_mode.mode.index().to_string());
        line(
            "ModoJuegoVidrioEstatico",
            b(self.game_mode.static_glass).to_string(),
        );
        line(
            "ModoJuegoPausarLecturas",
            b(self.game_mode.pause_updates).to_string(),
        );
        line(
            "ModoJuegoOcultarPantallaCompleta",
            b(self.game_mode.hide_fullscreen).to_string(),
        );
        line(
            "ModoJuegoSinEnganches",
            b(self.game_mode.remove_hooks).to_string(),
        );
        line(
            "ModoJuegoPrioridadBaja",
            b(self.game_mode.lower_priority).to_string(),
        );
        line("JuegosManuales", self.game_mode.games.join(";"));
        line("JuegosIgnorar", self.game_mode.ignore.join(";"));
        line("AutoHide", b(self.auto_hide).to_string());
        line("AutoRefresh", b(self.auto_refresh).to_string());
        line("AppNap", b(self.app_nap).to_string());
        line("HotCorners", b(self.hot_corners).to_string());
        line("MenuBar", b(self.menu_bar).to_string());
        line("MenuBarAutoHide", b(self.menu_bar_auto_hide).to_string());
        line(
            "MostrarIconosOcultos",
            b(self.mostrar_iconos_ocultos).to_string(),
        );
        line("IdiomaTeclado", b(self.idioma_teclado).to_string());
        line("BarraMinima", b(self.barra_minima).to_string());
        line(
            "MenuSistemaCompacto",
            b(self.menu_sistema_compacto).to_string(),
        );
        line("AutoTheme", b(self.auto_theme).to_string());
        line("LightFrom", hhmm(self.light_from));
        line("DarkFrom", hhmm(self.dark_from));
        line("UseFinder", b(self.use_finder).to_string());
        line("Spotlight", b(self.spotlight_key).to_string());
        line("SpotlightHistory", b(self.spotlight_history).to_string());
        line("BatteryHub", b(self.battery_hub).to_string());
        line("PerifericosDock", b(self.perifericos_dock).to_string());
        line("PerifericosIsla", b(self.perifericos_isla).to_string());
        line("PerifericosCentro", b(self.perifericos_centro).to_string());
        line("PerifericosLado", self.perifericos_lado.to_string());
        line("PerifericosColor", self.perifericos_color.to_string());
        line("PerifericosForma", self.perifericos_forma.to_string());
        line(
            "PerifericosPorcentaje",
            b(self.perifericos_porcentaje).to_string(),
        );
        line("FinderHidden", b(self.finder_hidden).to_string());
        line("FinderDefaultView", self.finder_default_view.to_string());
        line("QuickLookExplorer", b(self.quick_look_explorer).to_string());
        line("DesktopMenu", b(self.desktop_menu).to_string());
        line("ReserveSpace", b(self.reserve_space).to_string());
        line("HideTaskbar", b(self.hide_taskbar).to_string());
        line("Clock12h", b(self.clock12h).to_string());
        line("AnimVentanas", b(self.anim_ventanas).to_string());
        line("AnimAbrirScale", b(self.anim_abrir_scale).to_string());
        line("AnimMinGenie", b(self.anim_min_genie).to_string());
        line("AnimLaunchBounce", b(self.anim_launch_bounce).to_string());
        if self.anim_genie_vel >= 0 {
            line("AnimGenieVel", self.anim_genie_vel.to_string());
        }
        line("VistaPrevia", b(self.vista_previa).to_string());
        line(
            "MostrarAplicacionesAbiertas",
            b(self.mostrar_aplicaciones_abiertas).to_string(),
        );
        line("AnimCerrarScale", b(self.anim_cerrar_scale).to_string());
        line("Diagnostico", b(self.diagnostico).to_string());
        line("VolumeHud", b(self.volume_hud).to_string());
        line("VolumeHudStyle", self.volume_hud_style.to_string());
        line("VolumeHudPosition", self.volume_hud_position.to_string());
        line(
            "VolumeHudDurationMs",
            self.volume_hud_duration_ms.to_string(),
        );
        line("Isla", b(self.isla).to_string());
        line("IslaMedia", b(self.isla_media).to_string());
        for surface in crate::glass::Surface::ALL {
            let optics = self.glass_surfaces[surface as usize];
            if optics != crate::glass::Optics::default() {
                line(&format!("Vidrio.{}", surface.key()), optics.ini_value());
            }
        }
        line("MusicaCentro", b(self.musica_centro).to_string());
        line("MusicaVentana", b(self.musica_ventana).to_string());
        line("MusicaTamano", self.musica_tamano.to_string());
        let player = self.player_look;
        line("MusicaDisco", b(player.disc).to_string());
        line("MusicaLetras", b(player.lyrics).to_string());
        line("MusicaArtista", b(player.artist).to_string());
        line("MusicaProgreso", b(player.progress).to_string());
        line("MusicaControles", b(player.controls).to_string());
        line("MusicaEtiquetaMezcla", b(player.mix_label).to_string());
        line("MusicaEstiloDisco", player.disc_style.to_string());
        line("MusicaAcento", player.accent.to_string());
        line("MusicaOpacidad", player.opacity.to_string());
        line("MusicaRadio", player.radius.to_string());
        line(
            "MusicaVisualizador",
            b(self.musica_visualizador).to_string(),
        );
        line("VolumenAppDock", b(self.volumen_app_dock).to_string());
        line("VolumenAppMenu", b(self.volumen_app_menu).to_string());
        line("VolumenAppCentro", b(self.volumen_app_centro).to_string());
        line("VolumenAppPaso", self.volumen_app_paso.to_string());
        line("VolumenAppOSD", b(self.volumen_app_osd).to_string());
        line(
            "VolumenAppOSDSeg",
            format!("{:.1}", self.volumen_app_osd_seg),
        );
        line("VolumenAppAgrupar", self.volumen_app_agrupar.to_string());
        for widget in crate::widgets::Widget::ALL {
            line(
                &format!("Widget{}", widget.key()),
                self.widgets[widget.index()].ini_value(),
            );
        }
        line(
            "WidgetRelojAnalogico",
            u8::from(self.widget_clock.analog).to_string(),
        );
        line(
            "WidgetReloj12h",
            u8::from(self.widget_clock.twelve_hour).to_string(),
        );
        line(
            "WidgetRelojSegundos",
            u8::from(self.widget_clock.seconds).to_string(),
        );
        line(
            "WidgetRelojFecha",
            u8::from(self.widget_clock.date).to_string(),
        );
        line("WidgetsUbicacion", u8::from(self.widgets_above).to_string());
        line("VolumenAppSistema", b(self.volumen_app_sistema).to_string());
        line("VolumenAppOcultas", self.volumen_app_ocultas.join("|"));
        line(
            "MusicaLetrasEnLinea",
            b(self.musica_letras_en_linea).to_string(),
        );
        line("IslaBateria", b(self.isla_bateria).to_string());
        line("IslaLetras", b(self.isla_letras).to_string());
        line("IslaPrioridad", self.isla_prioridad.to_string());
        line("IslaTamano", self.isla_tamano.to_string());
        line("IslaOjos", self.isla_ojos.to_string());
        line("IslaParpadeo", b(self.isla_parpadeo).to_string());
        line("IslaReposo", self.isla_reposo.to_string());
        line("IslaBrillo", b(self.isla_brillo).to_string());
        line("IslaVidrio", b(self.isla_vidrio).to_string());
        line(
            "IslaBrilloCaratula",
            b(self.isla_brillo_caratula).to_string(),
        );
        line("IslaRecordarPanel", b(self.isla_recordar_panel).to_string());
        line("IslaUltimoPanel", self.isla_ultimo_panel.to_string());
        line("IslaModo", self.isla_modo.to_string());
        line("IslaPosicion", self.isla_posicion.to_string());
        line("IslaSeparacion", self.isla_separacion.to_string());
        line("IslaMovible", b(self.isla_movible).to_string());
        line("IslaPanelHoy", b(self.isla_panel_hoy).to_string());
        line("IslaPanelSistema", b(self.isla_panel_sistema).to_string());
        line("IslaDX", self.isla_dx.to_string());
        line("IslaDY", self.isla_dy.to_string());
        line("IslaAnimaciones", self.isla_animaciones.to_string());
        line("LanzadorEnDock", b(self.lanzador_en_dock).to_string());
        line("InicioEnDock", b(self.inicio_en_dock).to_string());
        line("LanzadorEnBarra", b(self.lanzador_en_barra).to_string());
        line("LanzadorTeclaWin", b(self.lanzador_tecla_win).to_string());
        line("LanzadorAtajo", self.lanzador_atajo.to_string());
        line(
            "LanzadorBuscadorWeb",
            self.lanzador_buscador_web.to_string(),
        );
        line(
            "LanzadorCategorias",
            b(self.lanzador_categorias).to_string(),
        );
        line(
            "LanzadorHerramientas",
            b(self.lanzador_herramientas).to_string(),
        );
        line(
            "LanzadorAncladosIniciales",
            b(self.lanzador_anclados_iniciales).to_string(),
        );
        line("LanzadorVidrio", b(self.lanzador_vidrio).to_string());
        if let Some(mode) = self.lanzador_perfil_vidrio {
            line("LanzadorPerfilVidrio", (mode as i32).to_string());
        }
        line(
            "LanzadorVidrioIntensidad",
            self.lanzador_vidrio_intensidad.to_string(),
        );
        line(
            "LanzadorVidrioDesenfoque",
            self.lanzador_vidrio_desenfoque.to_string(),
        );
        line("LanzadorEsquina", self.lanzador_esquina.to_string());
        line("IslaAutoContraer", b(self.isla_auto_contraer).to_string());
        line(
            "IslaAutoContraerSeg",
            self.isla_auto_contraer_seg.to_string(),
        );
        line("IslaExpandirHover", b(self.isla_expandir_hover).to_string());
        line(
            "IslaExpandirHoverMs",
            self.isla_expandir_hover_ms.to_string(),
        );
        line(
            "IslaExpandirEventos",
            b(self.isla_expandir_eventos).to_string(),
        );
        line("CentroEstilo", self.centro_estilo.to_string());
        line("CentroVidrio", b(self.centro_vidrio).to_string());
        if let Some(mode) = self.centro_perfil_vidrio {
            line("CentroPerfilVidrio", (mode as i32).to_string());
        }
        line(
            "CentroVidrioIntensidad",
            self.centro_vidrio_intensidad.to_string(),
        );
        line(
            "CentroVidrioDesenfoque",
            self.centro_vidrio_desenfoque.to_string(),
        );
        line("CentroPiezas", self.centro_piezas.to_string());
        line("CentroOrden", self.centro_orden.clone());
        line("CentroTamanos", self.centro_tamanos.clone());
        line("IslaAncho", self.isla_ancho.to_string());
        line("IslaEscala", self.isla_escala.to_string());
        line("IslaTema", self.isla_tema.to_string());
        line("IslaUmbralBateria", self.isla_umbral_bateria.to_string());
        line("IslaAvisoSeg", self.isla_aviso_seg.to_string());
        line("IslaClima", b(self.isla_clima).to_string());
        line("IslaCiudad", self.isla_ciudad.clone());
        for (id, name) in &self.battery_names {
            line(
                "BatteryHubDevice",
                format!("{}|{}", percent_encode(id), percent_encode(name)),
            );
        }
        s
    }

    /// Claves presentes en el texto (para diff de paridad).
    pub fn keys(&self) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        for raw in self.to_ini_text().lines() {
            if let Some((k, v)) = raw.split_once('=') {
                map.insert(k.to_string(), v.to_string());
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_mode_options_roundtrip() {
        let old = Config::parse("");
        assert_eq!(old.game_mode, crate::game_mode::Options::default());
        let edited = Config::parse(concat!(
            "ModoJuego=2\nModoJuegoVidrioEstatico=0\nModoJuegoPausarLecturas=0\n",
            "ModoJuegoOcultarPantallaCompleta=0\nModoJuegoSinEnganches=0\nModoJuegoPrioridadBaja=0\n",
            "JuegosManuales=Game.exe;GAME.EXE\nJuegosIgnorar=Video.EXE\n",
        ));
        assert_eq!(edited.game_mode.mode, crate::game_mode::Mode::Always);
        assert_eq!(edited.game_mode.games, ["Game.exe"]);
        assert_eq!(edited.game_mode.ignore, ["Video.EXE"]);
        assert_eq!(
            Config::parse(&edited.to_ini_text()).game_mode,
            edited.game_mode
        );
    }

    #[test]
    fn motion_quality_roundtrips_and_respects_dpi() {
        let scales = [1.0, 1.25, 1.499, 1.5, 2.0];
        for (value, expected) in [
            (0, [false; 5]),
            (1, [true; 5]),
            (2, [false, false, false, true, true]),
        ] {
            let cfg = Config::parse(&format!("MagnifierQuality={value}"));
            let persisted = Config::parse(&cfg.to_ini_text());
            assert_eq!(persisted.magnifier_quality, value);
            assert_eq!(
                scales.map(|scale| persisted.fast_motion_magnifier(scale)),
                expected
            );
        }
        assert_eq!(Config::parse("MagnifierQuality=99").magnifier_quality, 2);
        assert_eq!(Config::parse("").magnifier_quality, 2);
    }

    #[test]
    fn defaults_roundtrip() {
        let cfg = Config::default();
        let text = cfg.to_ini_text();
        assert!(text.starts_with("# Configuracion del dock."));
        assert!(text.contains("IconSize=48\r\n"));
        assert!(text.contains("Magnification=1.8\r\n"));
        assert!(text.contains("LightFrom=07:00\r\n"));
        assert!(text.contains("DarkFrom=18:30\r\n"));
        assert!(
            !text.contains("AnimGenieVel="),
            "vel -1 se omite al guardar"
        );
        let back = Config::parse(&text);
        assert_eq!(back.icon_size, 48);
        assert_eq!(back.magnification, 1.8);
        assert_eq!(back.centro_orden, "0213456789");
        assert_eq!(back.to_ini_text(), text);
    }

    #[test]
    fn per_app_volume_hidden_list_roundtrips_without_system() {
        let cfg = Config::parse(
            "VolumenAppOcultas=Juego.exe|C:\\Apps\\Notas.exe\nVolumenAppSistema=1\nVolumenAppPaso=99\nVolumenAppOSDSeg=99",
        );
        assert_eq!(cfg.volumen_app_paso, 10);
        assert_eq!(cfg.volumen_app_osd_seg, 5.0);
        assert!(cfg.volumen_app_sistema);
        assert_eq!(cfg.volumen_app_ocultas.len(), 2);
        let saved = Config::parse(&cfg.to_ini_text());
        assert_eq!(saved.volumen_app_ocultas, cfg.volumen_app_ocultas);
        assert!(!Config::default().volumen_app_sistema);
        assert!(Config::default().volumen_app_ocultas.is_empty());
    }

    #[test]
    fn lyrics_lookup_requires_opt_in() {
        assert!(!Config::parse("IslaMedia=1").musica_letras_en_linea);
        let enabled = Config::parse("IslaMedia=1\nMusicaLetrasEnLinea=1");
        assert!(enabled.musica_letras_en_linea);
        assert!(Config::parse(&enabled.to_ini_text()).musica_letras_en_linea);
    }

    #[test]
    fn glass_profiles_override_legacy_without_rewriting_it() {
        use crate::glass::GlassMode;

        let cfg = Config::parse(
            "CentroVidrio=1\nCentroPerfilVidrio=1\nLanzadorVidrio=0\nLanzadorPerfilVidrio=2",
        );
        let saved = Config::parse(&cfg.to_ini_text());
        assert!(saved.centro_vidrio);
        assert!(!saved.lanzador_vidrio);
        assert_eq!(saved.centro_perfil_vidrio, Some(GlassMode::Static));
        assert_eq!(saved.lanzador_perfil_vidrio, Some(GlassMode::Frosted));
        assert_eq!(GlassMode::effective(None, true), GlassMode::Live);
        assert_eq!(GlassMode::effective(None, false), GlassMode::Static);
        assert_eq!(
            Config::parse("CentroPerfilVidrio=99").centro_perfil_vidrio,
            None
        );
    }

    #[test]
    fn clamps_and_aliases() {
        let cfg = Config::parse(
            "IconSize=999\nMagnification=9\nIconSize=24\nAnimApertura=1\nAnimCerrarScale=0\n\
             IslaEscala=137\nIslaExpandirHoverMs=333\nIslaUmbralBateria=99\nVolumeHudDurationMs=1800\n\
             CentroOrden=0123456789\nCentroTamanos=0000000000\nIslaCiudad=  Madrid  \n",
        );
        assert_eq!(cfg.icon_size, 24);
        assert_eq!(cfg.magnification, 2.5);
        assert!(cfg.anim_ventanas, "migración AnimApertura");
        assert!(!cfg.anim_cerrar_scale);
        assert_eq!(cfg.isla_escala, 130);
        assert_eq!(cfg.isla_expandir_hover_ms, 300);
        assert_eq!(cfg.isla_umbral_bateria, 50);
        assert_eq!(cfg.volume_hud_duration_ms, 2500);
        assert_eq!(cfg.centro_orden, "0123456789");
        assert_eq!(
            cfg.centro_tamanos, "0000000011",
            "sizes inválidos -> defecto"
        );
        assert_eq!(cfg.isla_ciudad, "Madrid");
    }

    #[test]
    fn invalid_magnification_keeps_the_last_valid_value() {
        let defaults = Config::default();
        assert_eq!(
            Config::parse("Magnification=NaN\n").magnification,
            defaults.magnification
        );
        assert_eq!(
            Config::parse("Magnification=2.2\nMagnification=NaN\n").magnification,
            2.2
        );
        assert_eq!(Config::parse("Magnification=inf").magnification, 2.5);
        assert_eq!(Config::parse("Magnification=-inf").magnification, 1.0);
    }

    #[test]
    fn serialized_ini_keys_accept_boundary_inputs_without_unbounded_geometry() {
        let mut defaults = Config::default();
        defaults.set_battery_name("dispositivo-prueba", "Batería");
        let ini = defaults.to_ini_text();
        let keys: Vec<_> = ini
            .lines()
            .filter_map(|line| line.split_once('='))
            .collect();
        let values = [
            "",
            "NaN",
            "inf",
            "-inf",
            "-0",
            "1e-45",
            "1e999",
            "-1",
            "0x20",
            "4,5",
            "255",
            "256",
            "2147483647",
            "-2147483648",
            "2147483648",
            "999999999999999999999999",
        ];
        assert!(keys.len() > 100);
        for (key, _) in &keys {
            for value in values {
                let parsed = Config::parse(&format!("{key}={value}\n"));
                assert!((24..=96).contains(&parsed.icon_size), "{key}={value}");
                assert!((1.0..=2.5).contains(&parsed.magnification), "{key}={value}");
                assert!((80..=130).contains(&parsed.isla_escala), "{key}={value}");
                assert!(
                    (0.5..=5.0).contains(&parsed.volumen_app_osd_seg),
                    "{key}={value}"
                );
            }
        }
        println!(
            "INI límites: {} claves × {} valores",
            keys.len(),
            values.len()
        );
    }

    #[test]
    fn master_animation_wins_over_legacy() {
        for text in [
            "AnimApertura=1\nAnimVentanas=0\n",
            "AnimVentanas=0\nAnimApertura=1\n",
        ] {
            assert!(!Config::parse(text).anim_ventanas, "{text}");
        }
        for (text, expected) in [
            ("AnimCerrarScale=1\nAnimCerraScale=0\n", false),
            ("AnimCerraScale=0\nAnimCerrarScale=1\n", true),
        ] {
            let cfg = Config::parse(text);
            assert_eq!(cfg.anim_cerrar_scale, expected, "{text}");
            assert_eq!(
                Config::parse(&cfg.to_ini_text()).anim_cerrar_scale,
                expected
            );
        }
    }

    #[test]
    fn utf8_bom_does_not_hide_the_first_ini_key() {
        let cfg = Config::parse("\u{feff}IconSize=56\r\nMagnification=1.5\r\nMagnification=2.2\n");
        assert_eq!(cfg.icon_size, 56);
        assert_eq!(cfg.magnification, 2.2);
    }

    #[test]
    fn battery_devices_escape_and_hidden() {
        let mut cfg = Config::default();
        cfg.set_battery_name("id con espacio", "Mi ratón");
        cfg.set_battery_name("oculto", "");
        let text = cfg.to_ini_text();
        assert!(text.contains("BatteryHubDevice=id%20con%20espacio|Mi%20rat%C3%B3n"));
        let back = Config::parse(&text);
        assert_eq!(back.battery_name("ID CON ESPACIO"), Some("Mi ratón"));
        assert!(back.battery_hidden("oculto"));
        assert!(back.has_hidden_peripherals());
        back.clone().unhide_peripherals();
        let mut b2 = back.clone();
        b2.unhide_peripherals();
        assert!(!b2.battery_hidden("oculto"));
    }

    #[test]
    fn clean_city_rules() {
        assert_eq!(clean_city("  "), "");
        assert_eq!(clean_city("a|b"), "");
        assert_eq!(clean_city("cut\u{1}"), "");
        assert_eq!(clean_city(&"x".repeat(70)).chars().count(), 64);
    }

    #[test]
    fn dryrun_config_cases() {
        // Aserciones de tools/DryRun.cs (L5 y «entradas»): valor ausente
        // usa el defecto; intensidad de cristal se limita a 0..100.
        let fresh = Config::parse("LanzadorAtajo=1\n");
        assert!(fresh.lanzador_en_dock);
        assert_eq!(fresh.lanzador_esquina, 0);
        assert!(!fresh.quick_look_explorer);
        assert!(!fresh.desktop_menu);
        assert!(!fresh.lanzador_herramientas);
        assert!(!fresh.lanzador_vidrio, "L5 apagado sin clave");
        assert!(fresh.to_ini_text().contains("LanzadorHerramientas=0\r\n"));

        let saved = Config::parse(
            "LanzadorEnDock=0\nLanzadorAtajo=3\nLanzadorEsquina=4\nQuickLookExplorer=1\n\
             DesktopMenu=1\nLanzadorVidrio=1\nLanzadorVidrioIntensidad=160\nLanzadorVidrioDesenfoque=-1\n",
        );
        assert!(!saved.lanzador_en_dock);
        assert_eq!(saved.lanzador_atajo, 3);
        assert_eq!(saved.lanzador_esquina, 4);
        assert!(saved.quick_look_explorer && saved.desktop_menu);
        assert!(saved.lanzador_vidrio);
        assert_eq!(saved.lanzador_vidrio_intensidad, 100);
        assert_eq!(saved.lanzador_vidrio_desenfoque, 0);
    }

    #[test]
    fn unknown_keys_ignored() {
        let cfg = Config::parse("macbuttons=1\nFoo=bar\nsin-igual\n");
        assert_eq!(cfg, Config::default());
    }
}
