//! Ventana de Ajustes (Ola G, mínimo): 13 secciones del juez con
//! interruptores, deslizadores y elecciones enlazados a `Config`
//! (persistencia inmediata en `config.ini`), almacenamiento en
//! solo lectura, energía con confirmación y Windows en solo
//! lectura. Los efectos vivos completos del juez (recarga del
//! Dock en caliente) llegan con la integración final: aquí se
//! persiste y el Dock relee la configuración al cerrar Ajustes.

use crate::settings_icons::SidebarIcons;
use crate::settings_windows::{self, WindowsHit, WindowsUi};
use macdock_core::config::Config;
use macdock_core::power::{confirm_text, confirm_title, needs_confirm, PowerKind};
use macdock_core::widgets::Widget;
use macdock_installer::windows_tuning::OPTIONS;
use macdock_native::gdiplus::RectF;
use macdock_native::window::{activate_window, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const WM_CLOSE: u32 = 0x0010;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSE_CAPTURE_CHANGED: u32 = 0x0215;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;

#[derive(Clone, PartialEq)]
enum Row {
    Toggle(&'static str, &'static str),
    ToggleOwned(String, String),
    Slider(&'static str, &'static str, f32, f32),
    Choice(&'static str, &'static str, &'static [&'static str]),
    Text(String, String),
    Button(&'static str, Act),
    Info(String),
    PlayerPreview,
    GlassPreview(macdock_core::glass::Surface),
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    OpenDataDir,
    SetStartup(bool),
    OpenWindowsSettings,
    OpenAppVolume,
    OpenPeripherals,
    Power(u8),
    #[cfg(feature = "herramientas-elevadas")]
    AdminRestart,
    #[cfg(feature = "herramientas-elevadas")]
    RestoreShellIcons,
    ResetGlass,
    ResetAudio,
    HideCurrentApps,
    ShowAllHiddenApps,
    ResetWidgets,
    ResetSection(usize),
    ToggleDockAdvanced,
}

fn widget_field(field: &str) -> Option<(usize, &str)> {
    let (key, property) = field.strip_prefix("widget.")?.split_once('.')?;
    let kind = Widget::ALL.into_iter().find(|kind| kind.key() == key)?;
    Some((kind.index(), property))
}

fn glass_field(field: &str) -> Option<(macdock_core::glass::Surface, &str)> {
    use macdock_core::glass::Surface;
    match field {
        "centro_perfil_vidrio" => return Some((Surface::Center, "modo")),
        "lanzador_perfil_vidrio" => return Some((Surface::Launcher, "modo")),
        _ => {}
    }
    let (key, property) = field.strip_prefix("vidrio.")?.split_once('.')?;
    Surface::ALL
        .into_iter()
        .find(|surface| surface.key() == key)
        .map(|surface| (surface, property))
}

fn cfg_bool(cfg: &Config, field: &str) -> bool {
    if let Some((idx, property)) = widget_field(field) {
        let opts = cfg.widgets[idx];
        return match property {
            "enabled" => opts.enabled,
            "corners" => opts.corners,
            "shadow" => opts.shadow,
            "accent" => opts.accent,
            "12h" => cfg.widget_clock.twelve_hour,
            "seconds" => cfg.widget_clock.seconds,
            "date" => cfg.widget_clock.date,
            _ => false,
        };
    }
    if let Some(key) = field.strip_prefix("hidden:") {
        return cfg
            .volumen_app_ocultas
            .iter()
            .any(|item| item.eq_ignore_ascii_case(key));
    }
    if let Some(id) = field.strip_prefix("battery_hidden:") {
        return cfg.battery_hidden(id);
    }
    match field {
        "menu_bar" => cfg.menu_bar,
        "isla" => cfg.isla,
        "auto_theme" => cfg.auto_theme,
        "app_nap" => cfg.app_nap,
        "desktop_menu" => cfg.desktop_menu,
        "auto_refresh" => cfg.auto_refresh,
        "reserve_space" => cfg.reserve_space,
        "auto_hide" => cfg.auto_hide,
        "magnify" => cfg.magnify,
        "juego_vidrio" => cfg.game_mode.static_glass,
        "juego_pausa" => cfg.game_mode.pause_updates,
        "juego_ocultar" => cfg.game_mode.hide_fullscreen,
        "juego_ganchos" => cfg.game_mode.remove_hooks,
        "juego_prioridad" => cfg.game_mode.lower_priority,
        "lanzador_en_dock" => cfg.lanzador_en_dock,
        "inicio_en_dock" => cfg.inicio_en_dock,
        "menu_bar_auto_hide" => cfg.menu_bar_auto_hide,
        "mostrar_iconos_ocultos" => cfg.mostrar_iconos_ocultos,
        "idioma_teclado" => cfg.idioma_teclado,
        "barra_minima" => cfg.barra_minima,
        "isla_media" => cfg.isla_media,
        "musica_letras_en_linea" => cfg.musica_letras_en_linea,
        "musica_centro" => cfg.musica_centro,
        "musica_ventana" => cfg.musica_ventana,
        "musica_visualizador" => cfg.musica_visualizador,
        "musica_disco" => cfg.player_look.disc,
        "musica_letras" => cfg.player_look.lyrics,
        "musica_artista" => cfg.player_look.artist,
        "musica_progreso" => cfg.player_look.progress,
        "musica_controles" => cfg.player_look.controls,
        "musica_etiqueta_mezcla" => cfg.player_look.mix_label,
        "isla_bateria" => cfg.isla_bateria,
        "isla_letras" => cfg.isla_letras,
        "isla_brillo" => cfg.isla_brillo,
        "isla_vidrio" => cfg.isla_vidrio,
        "isla_brillo_caratula" => cfg.isla_brillo_caratula,
        "isla_panel_sistema" => cfg.isla_panel_sistema,
        "isla_movible" => cfg.isla_movible,
        "isla_auto_contraer" => cfg.isla_auto_contraer,
        "isla_expandir_hover" => cfg.isla_expandir_hover,
        "isla_expandir_eventos" => cfg.isla_expandir_eventos,
        "isla_clima" => cfg.isla_clima,
        "isla_parpadeo" => cfg.isla_parpadeo,
        "isla_recordar_panel" => cfg.isla_recordar_panel,
        "isla_panel_hoy" => cfg.isla_panel_hoy,
        "anim_ventanas" => cfg.anim_ventanas,
        "anim_abrir_scale" => cfg.anim_abrir_scale,
        "anim_min_genie" => cfg.anim_min_genie,
        "anim_cerrar_scale" => cfg.anim_cerrar_scale,
        "anim_launch_bounce" => cfg.anim_launch_bounce,
        "vista_previa" => cfg.vista_previa,
        "mostrar_aplicaciones_abiertas" => cfg.mostrar_aplicaciones_abiertas,
        "use_finder" => cfg.use_finder,
        "spotlight_key" => cfg.spotlight_key,
        "spotlight_history" => cfg.spotlight_history,
        "finder_hidden" => cfg.finder_hidden,
        "quick_look_explorer" => cfg.quick_look_explorer,
        "diagnostico" => cfg.diagnostico,
        "hide_taskbar" => cfg.hide_taskbar,
        "perifericos_centro" => cfg.perifericos_centro,
        "perifericos_dock" => cfg.perifericos_dock,
        "perifericos_isla" => cfg.perifericos_isla,
        "perifericos_porcentaje" => cfg.perifericos_porcentaje,
        "volume_hud" => cfg.volume_hud,
        "volumen_app_dock" => cfg.volumen_app_dock,
        "volumen_app_menu" => cfg.volumen_app_menu,
        "volumen_app_centro" => cfg.volumen_app_centro,
        "volumen_app_osd" => cfg.volumen_app_osd,
        "volumen_app_sistema" => cfg.volumen_app_sistema,
        "lanzador_en_barra" => cfg.lanzador_en_barra,
        "lanzador_categorias" => cfg.lanzador_categorias,
        "lanzador_herramientas" => cfg.lanzador_herramientas,
        _ => false,
    }
}

fn cfg_text(cfg: &Config, field: &str) -> String {
    if field == "juegos_manuales" {
        return cfg.game_mode.games.join("; ");
    }
    if field == "juegos_ignorar" {
        return cfg.game_mode.ignore.join("; ");
    }
    if field == "isla_ciudad" {
        return cfg.isla_ciudad.clone();
    }
    if let Some(id) = field.strip_prefix("battery_alias:") {
        return cfg.battery_name(id).unwrap_or_default().to_string();
    }
    String::new()
}

fn set_cfg_text(cfg: &mut Config, field: &str, value: &str) {
    if field == "isla_ciudad" {
        cfg.isla_ciudad = macdock_core::config::clean_city(value);
    } else if field == "juegos_manuales" {
        cfg.game_mode.games = macdock_core::game_mode::executable_names(value);
    } else if field == "juegos_ignorar" {
        cfg.game_mode.ignore = macdock_core::game_mode::executable_names(value);
    } else if let Some(id) = field.strip_prefix("battery_alias:") {
        cfg.set_battery_name(id, value.trim());
    }
}

fn set_hidden_app(cfg: &mut Config, key: &str, hidden: bool) {
    if hidden {
        if !cfg
            .volumen_app_ocultas
            .iter()
            .any(|item| item.eq_ignore_ascii_case(key))
        {
            cfg.volumen_app_ocultas.push(key.to_string());
        }
    } else {
        cfg.volumen_app_ocultas
            .retain(|item| !item.eq_ignore_ascii_case(key));
    }
}

fn set_cfg_bool(cfg: &mut Config, field: &str, v: bool) {
    if let Some((idx, property)) = widget_field(field) {
        let opts = &mut cfg.widgets[idx];
        match property {
            "enabled" => opts.enabled = v,
            "corners" => opts.corners = v,
            "shadow" => opts.shadow = v,
            "accent" => opts.accent = v,
            "12h" => cfg.widget_clock.twelve_hour = v,
            "seconds" => cfg.widget_clock.seconds = v,
            "date" => cfg.widget_clock.date = v,
            _ => {}
        }
        return;
    }
    if let Some(id) = field.strip_prefix("battery_hidden:") {
        if v {
            cfg.set_battery_name(id, "");
        } else {
            cfg.battery_names
                .retain(|(stored, _)| !stored.eq_ignore_ascii_case(id));
        }
        return;
    }
    match field {
        "menu_bar" => cfg.menu_bar = v,
        "isla" => cfg.isla = v,
        "auto_theme" => cfg.auto_theme = v,
        "app_nap" => cfg.app_nap = v,
        "desktop_menu" => cfg.desktop_menu = v,
        "auto_refresh" => cfg.auto_refresh = v,
        "reserve_space" => cfg.reserve_space = v,
        "auto_hide" => cfg.auto_hide = v,
        "magnify" => cfg.magnify = v,
        "juego_vidrio" => cfg.game_mode.static_glass = v,
        "juego_pausa" => cfg.game_mode.pause_updates = v,
        "juego_ocultar" => cfg.game_mode.hide_fullscreen = v,
        "juego_ganchos" => cfg.game_mode.remove_hooks = v,
        "juego_prioridad" => cfg.game_mode.lower_priority = v,
        "lanzador_en_dock" => cfg.lanzador_en_dock = v,
        "inicio_en_dock" => cfg.inicio_en_dock = v,
        "menu_bar_auto_hide" => cfg.menu_bar_auto_hide = v,
        "mostrar_iconos_ocultos" => cfg.mostrar_iconos_ocultos = v,
        "idioma_teclado" => cfg.idioma_teclado = v,
        "barra_minima" => cfg.barra_minima = v,
        "isla_media" => cfg.isla_media = v,
        "musica_letras_en_linea" => cfg.musica_letras_en_linea = v,
        "musica_centro" => cfg.musica_centro = v,
        "musica_ventana" => cfg.musica_ventana = v,
        "musica_visualizador" => cfg.musica_visualizador = v,
        "musica_disco" => cfg.player_look.disc = v,
        "musica_letras" => cfg.player_look.lyrics = v,
        "musica_artista" => cfg.player_look.artist = v,
        "musica_progreso" => cfg.player_look.progress = v,
        "musica_controles" => cfg.player_look.controls = v,
        "musica_etiqueta_mezcla" => cfg.player_look.mix_label = v,
        "isla_bateria" => cfg.isla_bateria = v,
        "isla_letras" => cfg.isla_letras = v,
        "isla_brillo" => cfg.isla_brillo = v,
        "isla_vidrio" => cfg.isla_vidrio = v,
        "isla_brillo_caratula" => cfg.isla_brillo_caratula = v,
        "isla_panel_sistema" => cfg.isla_panel_sistema = v,
        "isla_movible" => cfg.isla_movible = v,
        "isla_auto_contraer" => cfg.isla_auto_contraer = v,
        "isla_expandir_hover" => cfg.isla_expandir_hover = v,
        "isla_expandir_eventos" => cfg.isla_expandir_eventos = v,
        "isla_clima" => cfg.isla_clima = v,
        "isla_parpadeo" => cfg.isla_parpadeo = v,
        "isla_recordar_panel" => {
            cfg.isla_recordar_panel = v;
            if !v {
                cfg.isla_ultimo_panel = 0;
            }
        }
        "isla_panel_hoy" => cfg.isla_panel_hoy = v,
        "anim_ventanas" => cfg.anim_ventanas = v,
        "anim_abrir_scale" => cfg.anim_abrir_scale = v,
        "anim_min_genie" => cfg.anim_min_genie = v,
        "anim_cerrar_scale" => cfg.anim_cerrar_scale = v,
        "anim_launch_bounce" => cfg.anim_launch_bounce = v,
        "vista_previa" => cfg.vista_previa = v,
        "mostrar_aplicaciones_abiertas" => cfg.mostrar_aplicaciones_abiertas = v,
        "use_finder" => cfg.use_finder = v,
        "spotlight_key" => cfg.spotlight_key = v,
        "spotlight_history" => cfg.spotlight_history = v,
        "finder_hidden" => cfg.finder_hidden = v,
        "quick_look_explorer" => cfg.quick_look_explorer = v,
        "diagnostico" => cfg.diagnostico = v,
        "hide_taskbar" => cfg.hide_taskbar = v,
        "perifericos_centro" => cfg.perifericos_centro = v,
        "perifericos_dock" => cfg.perifericos_dock = v,
        "perifericos_isla" => cfg.perifericos_isla = v,
        "perifericos_porcentaje" => cfg.perifericos_porcentaje = v,
        "volume_hud" => cfg.volume_hud = v,
        "volumen_app_dock" => cfg.volumen_app_dock = v,
        "volumen_app_menu" => cfg.volumen_app_menu = v,
        "volumen_app_centro" => cfg.volumen_app_centro = v,
        "volumen_app_osd" => cfg.volumen_app_osd = v,
        "volumen_app_sistema" => cfg.volumen_app_sistema = v,
        "lanzador_en_barra" => cfg.lanzador_en_barra = v,
        "lanzador_categorias" => cfg.lanzador_categorias = v,
        "lanzador_herramientas" => cfg.lanzador_herramientas = v,
        _ => {}
    }
}

fn cfg_f32(cfg: &Config, field: &str) -> f32 {
    match field {
        "musica_opacidad" => return cfg.player_look.opacity as f32,
        "musica_radio" => return cfg.player_look.radius as f32,
        _ => {}
    }
    if let Some((surface, property)) = glass_field(field) {
        let optics = cfg.glass_surfaces[surface as usize];
        return f32::from(match property {
            "intensidad" => optics.intensity,
            "contraste" => optics.contrast,
            "reflejo" => optics.reflection,
            _ => 0,
        });
    }
    if let Some((idx, "opacity")) = widget_field(field) {
        return f32::from(cfg.widgets[idx].opacity);
    }
    match field {
        "icon_size" => cfg.icon_size as f32,
        "magnification" => cfg.magnification * 100.0,
        "light_from_h" => cfg.light_from.0 as f32,
        "dark_from_h" => cfg.dark_from.0 as f32,
        "isla_aviso_seg" => cfg.isla_aviso_seg as f32,
        "isla_separacion" => cfg.isla_separacion as f32,
        "isla_auto_contraer_seg" => cfg.isla_auto_contraer_seg as f32,
        "isla_expandir_hover_ms" => cfg.isla_expandir_hover_ms as f32,
        "isla_dx" => cfg.isla_dx as f32,
        "isla_dy" => cfg.isla_dy as f32,
        "volumen_app_paso" => cfg.volumen_app_paso as f32,
        "volumen_app_osd_seg" => cfg.volumen_app_osd_seg,
        _ => 0.0,
    }
}

fn set_cfg_f32(cfg: &mut Config, field: &str, v: f32) {
    match field {
        "musica_opacidad" => {
            cfg.player_look.opacity = (v.round() as i32).clamp(80, 100);
            return;
        }
        "musica_radio" => {
            cfg.player_look.radius = (v.round() as i32).clamp(0, 40);
            return;
        }
        _ => {}
    }
    if let Some((surface, property)) = glass_field(field) {
        let optics = &mut cfg.glass_surfaces[surface as usize];
        let value = v.round().clamp(0.0, 100.0) as u8;
        match property {
            "intensidad" => optics.intensity = value,
            "contraste" => optics.contrast = value,
            "reflejo" => optics.reflection = value,
            _ => {}
        }
        return;
    }
    if let Some((idx, "opacity")) = widget_field(field) {
        cfg.widgets[idx].opacity = v.round().clamp(80.0, 100.0) as u8;
        return;
    }
    match field {
        "icon_size" => cfg.icon_size = v.round() as i32,
        "magnification" => cfg.magnification = v / 100.0,
        "light_from_h" => cfg.light_from.0 = v.round() as i32,
        "dark_from_h" => cfg.dark_from.0 = v.round() as i32,
        "isla_aviso_seg" => cfg.isla_aviso_seg = v.round().clamp(2.0, 10.0) as i32,
        "isla_separacion" => cfg.isla_separacion = v.round().clamp(4.0, 16.0) as i32,
        "isla_auto_contraer_seg" => cfg.isla_auto_contraer_seg = v.round().clamp(1.0, 30.0) as i32,
        "isla_expandir_hover_ms" => {
            cfg.isla_expandir_hover_ms =
                macdock_core::config::normalize_isla_hover_ms(v.round() as i32)
        }
        "isla_dx" => cfg.isla_dx = macdock_core::config::bound_offset(v.round() as i32),
        "isla_dy" => cfg.isla_dy = macdock_core::config::bound_offset(v.round() as i32),
        "volumen_app_paso" => cfg.volumen_app_paso = (v.round() as i32).clamp(1, 10),
        "volumen_app_osd_seg" => cfg.volumen_app_osd_seg = v.clamp(0.5, 5.0),
        _ => {}
    }
}

fn cfg_int(cfg: &Config, field: &str) -> i32 {
    if let Some((surface, "modo")) = glass_field(field) {
        use macdock_core::glass::Surface;
        let fallback = match surface {
            Surface::Center => cfg.centro_perfil_vidrio,
            Surface::Launcher => cfg.lanzador_perfil_vidrio,
            _ => None,
        };
        return cfg.glass_surfaces[surface as usize]
            .mode
            .or(fallback)
            .map_or(0, |mode| mode as i32);
    }
    if let Some((idx, property)) = widget_field(field) {
        return match property {
            "glass" => cfg.widgets[idx].glass as i32 - 1,
            "theme" => i32::from(cfg.widgets[idx].theme),
            "face" => i32::from(cfg.widget_clock.analog),
            _ => 0,
        };
    }
    match field {
        "widgets_above" => i32::from(cfg.widgets_above),
        "magnifier_quality" => cfg.magnifier_quality,
        "modo_juego" => cfg.game_mode.mode.index(),
        "musica_tamano" => cfg.musica_tamano,
        "musica_estilo_disco" => cfg.player_look.disc_style,
        "musica_acento" => cfg.player_look.accent,
        "finder_default_view" => cfg.finder_default_view,
        "perifericos_lado" => cfg.perifericos_lado,
        "perifericos_color" => cfg.perifericos_color,
        "perifericos_forma" => cfg.perifericos_forma,
        "lanzador_atajo" => cfg.lanzador_atajo,
        "volume_hud_style" => cfg.volume_hud_style,
        "volume_hud_position" => cfg.volume_hud_position,
        "volume_hud_duration_ms" => match cfg.volume_hud_duration_ms {
            1000 => 0,
            2500 => 2,
            _ => 1,
        },
        "anim_genie_vel" => cfg.anim_genie_vel + 1,
        "lanzador_buscador_web" => cfg.lanzador_buscador_web,
        "isla_tema" => cfg.isla_tema,
        "isla_tamano" => cfg.isla_tamano,
        "isla_ojos" => cfg.isla_ojos,
        "isla_reposo" => cfg.isla_reposo,
        "isla_modo" => cfg.isla_modo,
        "isla_ancho" => cfg.isla_ancho,
        "isla_posicion" => cfg.isla_posicion,
        "isla_animaciones" => cfg.isla_animaciones,
        "isla_prioridad" => cfg.isla_prioridad,
        "isla_aviso_seg" => cfg.isla_aviso_seg,
        "isla_separacion" => cfg.isla_separacion,
        "isla_auto_contraer_seg" => cfg.isla_auto_contraer_seg,
        "isla_expandir_hover_ms" => cfg.isla_expandir_hover_ms,
        "isla_dx" => cfg.isla_dx,
        "isla_dy" => cfg.isla_dy,
        "isla_escala" => (cfg.isla_escala - 80) / 10,
        "isla_umbral_bateria" => (cfg.isla_umbral_bateria - 5) / 5,
        "centro_estilo" => cfg.centro_estilo,
        "volumen_app_agrupar" => cfg.volumen_app_agrupar,
        _ => 0,
    }
}

fn set_cfg_int(cfg: &mut Config, field: &str, v: i32) {
    if let Some((surface, "modo")) = glass_field(field) {
        cfg.glass_surfaces[surface as usize].mode = macdock_core::glass::GlassMode::from_setting(v);
        use macdock_core::glass::Surface;
        match surface {
            Surface::Center => cfg.centro_perfil_vidrio = None,
            Surface::Launcher => cfg.lanzador_perfil_vidrio = None,
            _ => {}
        }
        return;
    }
    if let Some((idx, property)) = widget_field(field) {
        match property {
            "glass" => {
                if let Some(mode) = macdock_core::glass::GlassMode::from_setting(v + 1) {
                    cfg.widgets[idx].glass = mode;
                }
            }
            "theme" => cfg.widgets[idx].theme = v.clamp(0, 2) as u8,
            "face" => cfg.widget_clock.analog = v == 1,
            _ => {}
        }
        return;
    }
    match field {
        "widgets_above" => cfg.widgets_above = v == 1,
        "magnifier_quality" => cfg.magnifier_quality = v.clamp(0, 2),
        "modo_juego" => {
            if let Some(mode) = macdock_core::game_mode::Mode::from_index(v) {
                cfg.game_mode.mode = mode;
            }
        }
        "musica_tamano" => cfg.musica_tamano = v.clamp(0, 2),
        "musica_estilo_disco" => cfg.player_look.disc_style = v.clamp(0, 2),
        "musica_acento" => cfg.player_look.accent = v.clamp(0, 4),
        "finder_default_view" => cfg.finder_default_view = v,
        "perifericos_lado" => cfg.perifericos_lado = v.clamp(0, 1),
        "perifericos_color" => cfg.perifericos_color = v.clamp(0, 8),
        "perifericos_forma" => cfg.perifericos_forma = v.clamp(0, 1),
        "lanzador_atajo" => cfg.lanzador_atajo = v,
        "volume_hud_style" => cfg.volume_hud_style = v.clamp(0, 1),
        "volume_hud_position" => cfg.volume_hud_position = v.clamp(0, 1),
        "volume_hud_duration_ms" => {
            cfg.volume_hud_duration_ms = match v {
                0 => 1000,
                2 => 2500,
                _ => 1500,
            }
        }
        "anim_genie_vel" => cfg.anim_genie_vel = v.clamp(0, 3) - 1,
        "lanzador_buscador_web" => cfg.lanzador_buscador_web = v,
        "isla_tema" => cfg.isla_tema = v.clamp(0, 2),
        "isla_tamano" => cfg.isla_tamano = v.clamp(0, 2),
        "isla_ojos" => cfg.isla_ojos = v.clamp(0, 3),
        "isla_reposo" => cfg.isla_reposo = v.clamp(0, 1),
        "isla_modo" => cfg.isla_modo = v.clamp(0, 2),
        "isla_ancho" => cfg.isla_ancho = v.clamp(0, 2),
        "isla_posicion" => cfg.isla_posicion = v.clamp(0, 1),
        "isla_animaciones" => cfg.isla_animaciones = v.clamp(0, 2),
        "isla_prioridad" => cfg.isla_prioridad = v.clamp(0, 1),
        "isla_aviso_seg" => cfg.isla_aviso_seg = v.clamp(2, 10),
        "isla_separacion" => cfg.isla_separacion = v.clamp(4, 16),
        "isla_auto_contraer_seg" => cfg.isla_auto_contraer_seg = v.clamp(1, 30),
        "isla_expandir_hover_ms" => {
            cfg.isla_expandir_hover_ms = macdock_core::config::normalize_isla_hover_ms(v)
        }
        "isla_dx" => cfg.isla_dx = macdock_core::config::bound_offset(v),
        "isla_dy" => cfg.isla_dy = macdock_core::config::bound_offset(v),
        "isla_escala" => cfg.isla_escala = 80 + v.clamp(0, 5) * 10,
        "isla_umbral_bateria" => cfg.isla_umbral_bateria = 5 + v.clamp(0, 9) * 5,
        "centro_estilo" => cfg.centro_estilo = v.clamp(0, 1),
        "volumen_app_agrupar" => cfg.volumen_app_agrupar = v.clamp(0, 1),
        _ => {}
    }
}

fn power_kind(code: u8) -> PowerKind {
    match code {
        0 => PowerKind::Lock,
        1 => PowerKind::Suspend,
        2 => PowerKind::Restart,
        3 => PowerKind::Shutdown,
        _ => PowerKind::Logoff,
    }
}

fn data_size_text(data_dir: &str) -> String {
    fn walk(dir: &Path, total: &mut u64) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            if e.file_type().map(|f| f.is_dir()).unwrap_or(false) {
                walk(&e.path(), total);
            } else if let Ok(m) = e.metadata() {
                *total += m.len();
            }
        }
    }
    let mut total = 0u64;
    walk(Path::new(data_dir), &mut total);
    if total >= 1024 * 1024 {
        format!("Datos de EDRIONYX: {:.1} MB", total as f64 / 1048576.0)
    } else {
        format!("Datos de EDRIONYX: {} KB", total.div_ceil(1024))
    }
}

fn startup_context(
    data_dir: &str,
) -> Option<(macdock_installer::setup::Windows, std::path::PathBuf)> {
    let real = crate::real_data_dir();
    if !Path::new(&real).is_absolute() || !data_dir.eq_ignore_ascii_case(&real) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    if !exe
        .to_string_lossy()
        .eq_ignore_ascii_case(&macdock_installer::setup_plan::exe_path(&real))
    {
        return None;
    }
    Some((
        macdock_installer::setup::Windows::for_user(real.into()).ok()?,
        exe,
    ))
}

fn sections(data_dir: &str) -> Vec<(String, Vec<Row>)> {
    use Row::*;
    macro_rules! glass_rows {
        ($($surface:ident => $key:literal => $label:literal),+ $(,)?) => { vec![
            Button("Restablecer cristal", Act::ResetGlass),
            $(
                Choice(concat!("Perfil de ", $label), concat!("vidrio.", $key, ".modo"), &["Predeterminado", "Static", "Frosted", "Live"]),
                Slider(concat!("Intensidad de ", $label), concat!("vidrio.", $key, ".intensidad"), 0.0, 100.0),
                Slider(concat!("Contraste de ", $label), concat!("vidrio.", $key, ".contraste"), 0.0, 100.0),
                Slider(concat!("Reflejo de ", $label), concat!("vidrio.", $key, ".reflejo"), 0.0, 100.0),
                GlassPreview(macdock_core::glass::Surface::$surface),
            )+
        ] };
    }
    #[cfg(feature = "herramientas-elevadas")]
    let admin = macdock_native::sys::is_elevated();
    #[cfg(feature = "herramientas-elevadas")]
    let admin_same = macdock_native::sys::same_user();
    #[cfg(feature = "herramientas-elevadas")]
    let shell_icons_available = {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_string_lossy().into_owned()))
            .unwrap_or_default();
        macdock_installer::shell_icon_recovery::user_registration(&exe_dir, &crate::real_data_dir())
            && Path::new(data_dir)
                .join(macdock_installer::shell_icon_recovery::BACKUP_NAME)
                .exists()
    };
    let mut sections = vec![
        (
            "General".into(),
            vec![
                Toggle("Modo eficiencia con batería (App Nap)", "app_nap"),
                Toggle("Pantalla a 60 Hz con batería", "auto_refresh"),
                Info("Acerca de EDRIONYX / About EDRIONYX".into()),
                Info("A modern desktop experience for Windows.".into()),
            ],
        ),
        (
            "Dock".into(),
            vec![
                Slider("Tamaño de iconos", "icon_size", 32.0, 96.0),
                Toggle("Magnificar iconos", "magnify"),
                Slider("Magnificación (%)", "magnification", 100.0, 250.0),
                Choice(
                    "Calidad de la lupa en movimiento",
                    "magnifier_quality",
                    &["Exacta", "Rápida", "Automática"],
                ),
                Info("Automática usa Exacta por debajo del 150 % y Rápida a partir del 150 %. En reposo las tres opciones dibujan igual.".into()),
                Toggle("Ocultar automáticamente", "auto_hide"),
                Info("Apariencia del Dock: cambia su perfil en Liquid Glass.".into()),
                Info("Elementos del Dock".into()),
                Toggle("Lanzador en el Dock", "lanzador_en_dock"),
                Toggle("Botón de Inicio en el Dock", "inicio_en_dock"),
                Toggle("Periféricos en el Dock", "perifericos_dock"),
                Choice(
                    "Lado del Dock",
                    "perifericos_lado",
                    &["Izquierda", "Derecha"],
                ),
                Button("Mostrar avanzado del Dock", Act::ToggleDockAdvanced),
                Toggle("Reservar espacio", "reserve_space"),
                Info("Reduce el área de trabajo disponible para las demás ventanas.".into()),
                Toggle("Diagnóstico (banco de fotogramas)", "diagnostico"),
            ],
        ),
        (
            "Barra superior".into(),
            vec![
                Toggle("Mostrar barra superior", "menu_bar"),
                Toggle("Ocultar automáticamente", "menu_bar_auto_hide"),
                Toggle("Barra mínima", "barra_minima"),
                Info("Con la barra superior desactivada, el Dock muestra estas utilidades:".into()),
                Toggle("Mostrar iconos ocultos (^)", "mostrar_iconos_ocultos"),
                Toggle("Idioma del teclado", "idioma_teclado"),
            ],
        ),
        (
            "Isla dinámica".into(),
            vec![
                Toggle("Mostrar Isla dinámica", "isla"),
                Choice(
                    "Tema de la isla",
                    "isla_tema",
                    &["Claro", "Oscuro", "Automático"],
                ),
                Choice(
                    "Tamaño de la Isla",
                    "isla_tamano",
                    &["Pequeña", "Mediana", "Grande"],
                ),
                Choice(
                    "Color de los ojos",
                    "isla_ojos",
                    &["Blanco", "Verde", "Azul", "Ámbar"],
                ),
                Choice("Contenido en reposo", "isla_reposo", &["Ojos", "Reloj"]),
                Choice(
                    "Modo de visibilidad",
                    "isla_modo",
                    &["Fija", "Asomar", "Inteligente"],
                ),
                Choice(
                    "Ancho en reposo",
                    "isla_ancho",
                    &["Compacto", "Normal", "Ancho"],
                ),
                Choice(
                    "Posición de la Isla",
                    "isla_posicion",
                    &["Integrada en la barra", "Flotante debajo"],
                ),
                Slider("Separación de la barra", "isla_separacion", 4.0, 16.0),
                Slider("Desplazamiento X", "isla_dx", -300.0, 300.0),
                Slider("Desplazamiento Y", "isla_dy", -300.0, 300.0),
                Choice(
                    "Escala",
                    "isla_escala",
                    &["80 %", "90 %", "100 %", "110 %", "120 %", "130 %"],
                ),
                Toggle("Brillo", "isla_brillo"),
                Toggle("Cristal", "isla_vidrio"),
                Toggle("Brillo de carátula", "isla_brillo_caratula"),
                Info("«Música en la Isla» está en Reproductor.".into()),
                Toggle("Letras", "isla_letras"),
                Toggle("Batería", "isla_bateria"),
                Choice(
                    "Umbral de batería baja",
                    "isla_umbral_bateria",
                    &[
                        "5 %", "10 %", "15 %", "20 %", "25 %", "30 %", "35 %", "40 %", "45 %",
                        "50 %",
                    ],
                ),
                Toggle("Panel Hoy", "isla_panel_hoy"),
                Toggle("Panel Sistema", "isla_panel_sistema"),
                Toggle("Clima", "isla_clima"),
                Text("Ciudad del clima".into(), "isla_ciudad".into()),
                Toggle("Parpadeo", "isla_parpadeo"),
                Choice(
                    "Animaciones de la Isla",
                    "isla_animaciones",
                    &["Apagadas", "Suaves", "Completas"],
                ),
                Choice(
                    "Prioridad",
                    "isla_prioridad",
                    &["Hoy primero", "Música primero"],
                ),
                Toggle("Permitir arrastrar", "isla_movible"),
                Toggle("Auto-contraer", "isla_auto_contraer"),
                Slider(
                    "Segundos para auto-contraer",
                    "isla_auto_contraer_seg",
                    1.0,
                    30.0,
                ),
                Toggle("Expandir al pasar el ratón", "isla_expandir_hover"),
                Slider(
                    "Retardo de expansión (ms)",
                    "isla_expandir_hover_ms",
                    150.0,
                    1500.0,
                ),
                Toggle("Expandir con eventos", "isla_expandir_eventos"),
                Slider("Duración del aviso (s)", "isla_aviso_seg", 2.0, 10.0),
                Toggle("Recordar panel", "isla_recordar_panel"),
            ],
        ),
        (
            "Animaciones".into(),
            vec![
                Toggle("Animar ventanas / Animate windows", "anim_ventanas"),
                Info("Efectos apagados por defecto; actívalos aquí. / Off by default; turn them on here.".into()),
                Info("Requiere «Efectos de animación» de Windows.".into()),
                Info("Requires Windows Animation effects.".into()),
                Toggle("Abrir y restaurar / Open and restore", "anim_abrir_scale"),
                Toggle("Minimizar con Genie / Genie minimize", "anim_min_genie"),
                Toggle("Cerrar con escala / Scale on close", "anim_cerrar_scale"),
                Toggle("Rebote al lanzar / Bounce on launch", "anim_launch_bounce"),
                Toggle("Vista previa de ventanas", "vista_previa"),
                Toggle("Mostrar aplicaciones abiertas", "mostrar_aplicaciones_abiertas"),
                Choice(
                    "Velocidad de Genie / Genie speed",
                    "anim_genie_vel",
                    &["Original (290 ms)", "Normal (500 ms)", "Rápida (350 ms)", "Muy rápida (250 ms)"],
                ),
            ],
        ),
        (
            "Apariencia".into(),
            vec![
                Toggle("Tema automático", "auto_theme"),
                Slider("Tema claro desde (hora)", "light_from_h", 0.0, 23.0),
                Slider("Tema oscuro desde (hora)", "dark_from_h", 0.0, 23.0),
            ],
        ),
        (
            "Spotlight y Finder".into(),
            vec![
                Toggle("Usar el Finder de EDRIONYX", "use_finder"),
                Toggle("Mostrar archivos ocultos", "finder_hidden"),
                Choice(
                    "Vista del Finder por defecto",
                    "finder_default_view",
                    &["Iconos", "Lista", "Columnas", "Galería"],
                ),
                Toggle("Quick Look en el Explorador", "quick_look_explorer"),
                Toggle("Atajo de teclado de Spotlight", "spotlight_key"),
                Toggle("Historial de Spotlight", "spotlight_history"),
            ],
        ),
        (
            "Almacenamiento".into(),
            vec![
                Info(data_size_text(data_dir)),
                Button("Abrir carpeta de datos", Act::OpenDataDir),
            ],
        ),
        (
            "Windows y energía".into(),
            vec![Button("Abrir ajustes de Windows", Act::OpenWindowsSettings)],
        ),
        (
            "Avanzado".into(),
            vec![
                Choice("Modo juego", "modo_juego", &["Desactivado", "Automático", "Siempre"]),
                Toggle("Usar vidrio estático al jugar", "juego_vidrio"),
                Toggle("Pausar las lecturas y el visualizador al jugar", "juego_pausa"),
                Toggle("Ocultar Dock y barra en pantalla completa exclusiva", "juego_ocultar"),
                Toggle("Desactivar ganchos globales al jugar", "juego_ganchos"),
                Toggle("Reducir la prioridad de EDRIONYX al jugar", "juego_prioridad"),
                Text("Juegos manuales".into(), "juegos_manuales".into()),
                Text("Ignorar estos programas".into(), "juegos_ignorar".into()),
                Info("Separa los nombres de archivo .exe con punto y coma.".into()),
                Toggle(
                    "Menú de Mac al hacer clic derecho en el escritorio",
                    "desktop_menu",
                ),
                Toggle("Ocultar la barra de tareas de Windows", "hide_taskbar"),
                #[cfg(not(feature = "herramientas-elevadas"))]
                Info("El reinicio con permisos de administrador solo está disponible en la edición con herramientas elevadas.".into()),
                #[cfg(feature = "herramientas-elevadas")]
                Info(macdock_installer::admin_restart::status_title(admin).to_string()),
                #[cfg(feature = "herramientas-elevadas")]
                Info(macdock_installer::admin_restart::status_note(admin).to_string()),
                #[cfg(feature = "herramientas-elevadas")]
                Button(
                    macdock_installer::admin_restart::restart_title(admin),
                    Act::AdminRestart,
                ),
                #[cfg(feature = "herramientas-elevadas")]
                Info(macdock_installer::admin_restart::restart_note(admin, admin_same).to_string()),
            ],
        ),
        (
            "Centro de Control".into(),
            vec![
                Choice("Estilo", "centro_estilo", &["Clásico", "Cápsulas"]),
                Toggle("Periféricos en el Centro", "perifericos_centro"),
                Toggle("Aviso flotante de volumen (HUD)", "volume_hud"),
                Choice(
                    "Estilo del indicador de volumen",
                    "volume_hud_style",
                    &["Segmentos", "Continua"],
                ),
                Choice(
                    "Posición del indicador de volumen",
                    "volume_hud_position",
                    &["Sobre el dock", "Centro de la pantalla"],
                ),
                Choice(
                    "Duración del indicador de volumen",
                    "volume_hud_duration_ms",
                    &["1000 ms", "1500 ms", "2500 ms"],
                ),
            ],
        ),
        ("Sistema".into(), {
            let rows = vec![
                Button("Bloquear pantalla", Act::Power(0)),
                Button("Suspender equipo", Act::Power(1)),
                Button("Reiniciar equipo…", Act::Power(2)),
                Button("Apagar equipo…", Act::Power(3)),
                Button("Cerrar sesión…", Act::Power(4)),
            ];
            #[cfg(feature = "herramientas-elevadas")]
            let rows = if shell_icons_available {
                let mut rows = rows;
                rows.push(Button(
                    "Restaurar iconos antiguos de Explorer",
                    Act::RestoreShellIcons,
                ));
                rows
            } else {
                rows
            };
            rows
        }),
        (
            "Lanzador".into(),
            vec![
                Toggle("Lanzador en la barra superior", "lanzador_en_barra"),
                Toggle("Categorías", "lanzador_categorias"),
                Toggle("Herramientas del sistema", "lanzador_herramientas"),
                Choice(
                    "Buscador web",
                    "lanzador_buscador_web",
                    &["Bing", "Google", "DuckDuckGo", "Ninguno"],
                ),
                Choice(
                    "Atajo del Lanzador",
                    "lanzador_atajo",
                    &[
                        "Ninguno",
                        "Ctrl+Mayús+F12",
                        "Ctrl+Mayús+F11",
                        "Ctrl+Alt+Espacio",
                    ],
                ),
            ],
        ),
        (
            "Volumen por aplicación".into(),
            vec![
                Toggle("Rueda en el Dock", "volumen_app_dock"),
                Toggle("Rueda en la barra superior", "volumen_app_menu"),
                Toggle("Mezclador en el Centro", "volumen_app_centro"),
                Button("Abrir volumen por aplicación", Act::OpenAppVolume),
                Slider("Paso de la rueda (%)", "volumen_app_paso", 1.0, 10.0),
                Toggle("Aviso flotante", "volumen_app_osd"),
                Slider("Duración del aviso (s)", "volumen_app_osd_seg", 0.5, 5.0),
                Choice(
                    "Agrupar sesiones",
                    "volumen_app_agrupar",
                    &["Unidas", "Por sesión"],
                ),
                Toggle("Incluir sonidos del sistema", "volumen_app_sistema"),
                Button("Ocultar apps con sonido ahora", Act::HideCurrentApps),
                Button("Mostrar todas las apps ocultas", Act::ShowAllHiddenApps),
                Button("Restablecer", Act::ResetAudio),
            ],
        ),
        (
            "Liquid Glass".into(),
            glass_rows!(Dock => "dock" => "Dock", Bar => "barra" => "barra",
                Island => "isla" => "Isla", Center => "centro" => "Centro",
                Launcher => "lanzador" => "Lanzador", Player => "reproductor" => "reproductor"),
        ),
        (
            "Reproductor".into(),
            vec![
                Toggle("Reproductor flotante", "musica_ventana"),
                Choice(
                    "Tamaño del reproductor",
                    "musica_tamano",
                    &["Pequeño", "Mediano", "Grande"],
                ),
                Toggle("Visualizador de música", "musica_visualizador"),
                Toggle("Etiqueta «Mezcla del sistema»", "musica_etiqueta_mezcla"),
                Toggle("Mostrar disco", "musica_disco"),
                Choice(
                    "Estilo de disco",
                    "musica_estilo_disco",
                    &["Vinilo", "Anillo", "Carátula"],
                ),
                Choice(
                    "Acento del reproductor",
                    "musica_acento",
                    &["De la carátula", "Rojo", "Azul", "Verde", "Morado"],
                ),
                Toggle("Mostrar artista", "musica_artista"),
                Toggle("Mostrar letras", "musica_letras"),
                Toggle("Mostrar progreso", "musica_progreso"),
                Toggle("Mostrar controles", "musica_controles"),
                Slider("Opacidad de la tarjeta (%)", "musica_opacidad", 80.0, 100.0),
                Slider("Radio de esquina", "musica_radio", 0.0, 40.0),
                Info("Arrastra el borde superior para mover y la esquina inferior derecha para redimensionar.".into()),
                Choice(
                    "Perfil de reproductor",
                    "vidrio.reproductor.modo",
                    &["Predeterminado", "Static", "Frosted", "Live"],
                ),
                Toggle("Música en la Isla", "isla_media"),
                Toggle("Música en el Centro", "musica_centro"),
                Toggle("Buscar letras en línea", "musica_letras_en_linea"),
                Info("Al buscar letras se envían el título y el artista a LRCLIB.".into()),
                PlayerPreview,
            ],
        ),
        (
            "Widgets".into(),
            vec![
                Button("Restablecer widgets", Act::ResetWidgets),
                Choice(
                    "Ubicación",
                    "widgets_above",
                    &[
                        "Escritorio (debajo de las ventanas)",
                        "Encima de las ventanas",
                    ],
                ),
                Info("Arrastra para mover. Clic derecho para cambiar el tamaño.".into()),
                Toggle("Mostrar reloj", "widget.reloj.enabled"),
                Choice(
                    "Esfera del reloj",
                    "widget.reloj.face",
                    &["Digital", "Analógica"],
                ),
                Toggle("Reloj de 12 horas", "widget.reloj.12h"),
                Toggle("Segundos del reloj", "widget.reloj.seconds"),
                Toggle("Fecha del reloj", "widget.reloj.date"),
                Toggle("Acento del reloj", "widget.reloj.accent"),
                Choice(
                    "Tema del reloj",
                    "widget.reloj.theme",
                    &["Sistema", "Claro", "Oscuro"],
                ),
                Choice(
                    "Cristal del reloj",
                    "widget.reloj.glass",
                    &["Static", "Frosted", "Live"],
                ),
                Toggle("Esquinas redondeadas del reloj", "widget.reloj.corners"),
                Toggle("Sombra del reloj", "widget.reloj.shadow"),
                Slider(
                    "Opacidad del reloj (%)",
                    "widget.reloj.opacity",
                    80.0,
                    100.0,
                ),
                Toggle("Mostrar calendario", "widget.calendario.enabled"),
                Choice(
                    "Tema del calendario",
                    "widget.calendario.theme",
                    &["Sistema", "Claro", "Oscuro"],
                ),
                Choice(
                    "Cristal del calendario",
                    "widget.calendario.glass",
                    &["Static", "Frosted", "Live"],
                ),
                Toggle(
                    "Esquinas redondeadas del calendario",
                    "widget.calendario.corners",
                ),
                Toggle("Sombra del calendario", "widget.calendario.shadow"),
                Slider(
                    "Opacidad del calendario (%)",
                    "widget.calendario.opacity",
                    80.0,
                    100.0,
                ),
                Toggle("Mostrar batería de periféricos", "widget.bateria.enabled"),
                Choice(
                    "Tema de batería",
                    "widget.bateria.theme",
                    &["Sistema", "Claro", "Oscuro"],
                ),
                Choice(
                    "Cristal de batería",
                    "widget.bateria.glass",
                    &["Static", "Frosted", "Live"],
                ),
                Toggle("Esquinas redondeadas de batería", "widget.bateria.corners"),
                Toggle("Sombra de batería", "widget.bateria.shadow"),
                Slider(
                    "Opacidad de batería (%)",
                    "widget.bateria.opacity",
                    80.0,
                    100.0,
                ),
            ],
        ),
    ];
    for (index, (name, rows)) in sections.iter_mut().enumerate() {
        if name == "General" {
            if let Some((backend, exe)) = startup_context(data_dir) {
                use macdock_installer::setup_plan::AutoStartState::*;
                match macdock_installer::setup::startup_status(&backend, &exe) {
                    Ok(Disabled) => rows.push(Button(
                        "Iniciar EDRIONYX con Windows",
                        Act::SetStartup(true),
                    )),
                    Ok(Enabled) => rows.push(Button(
                        "Dejar de iniciar EDRIONYX con Windows",
                        Act::SetStartup(false),
                    )),
                    Ok(Stale) => {
                        rows.push(Info("Inicio con Windows: ruta distinta".into()));
                        rows.push(Button("Reparar acceso de inicio", Act::SetStartup(true)));
                        rows.push(Button("Quitar acceso de inicio", Act::SetStartup(false)));
                    }
                    Err(err) => rows.push(Info(format!("Inicio con Windows: {err}"))),
                }
            }
        }
        if name == "Liquid Glass" {
            rows.retain(|row| !matches!(row, Choice(_, "vidrio.reproductor.modo", _)));
        }
        let editable = rows
            .iter()
            .any(|row| matches!(row, Toggle(..) | Slider(..) | Choice(..) | Text(..)));
        let resets = rows.iter().any(|row| {
            matches!(
                row,
                Button(_, Act::ResetWidgets | Act::ResetAudio | Act::ResetGlass)
            )
        });
        if editable && !resets {
            rows.insert(0, Button("Restablecer", Act::ResetSection(index)));
        }
    }
    let cfg = crate::load_or_create_config(data_dir);
    let mut apps: Vec<(String, String)> = cfg
        .volumen_app_ocultas
        .iter()
        .map(|key| {
            (
                key.clone(),
                key.rsplit(['\\', '/'])
                    .next()
                    .unwrap_or(key)
                    .trim_end_matches(".exe")
                    .to_string(),
            )
        })
        .collect();
    let (_, snapshot) = macdock_native::audio_service::snapshot();
    for session in snapshot {
        if session.pid == 0 {
            continue;
        }
        let key = if session.exe_path.is_empty() {
            session.name.clone()
        } else {
            session.exe_path.clone()
        };
        if !apps
            .iter()
            .any(|(existing, _)| existing.eq_ignore_ascii_case(&key))
        {
            apps.push((key, session.name));
        }
    }
    if let Some((_, rows)) = sections
        .iter_mut()
        .find(|(name, _)| name == "Volumen por aplicación")
    {
        for (key, display) in apps {
            rows.push(Row::ToggleOwned(
                format!("Ocultar {display}"),
                format!("hidden:{key}"),
            ));
        }
    }
    let mut peripheral_rows = vec![
        Button("Restablecer", Act::ResetSection(sections.len())),
        Button("Abrir Periféricos", Act::OpenPeripherals),
        Toggle("Periféricos en la Isla", "perifericos_isla"),
        Toggle("Porcentaje de periféricos", "perifericos_porcentaje"),
        Choice("Forma del anillo", "perifericos_forma", &["270°", "360°"]),
        Choice(
            "Color de la batería",
            "perifericos_color",
            &[
                "Automático",
                "Verde",
                "Turquesa",
                "Azul",
                "Índigo",
                "Violeta",
                "Rosa",
                "Naranja",
                "Ocre",
            ],
        ),
        Info("Nombres guardados de periféricos. Escribe un nombre para editar el alias.".into()),
    ];
    for (id, _) in &cfg.battery_names {
        peripheral_rows.push(Row::Text(
            format!("Nombre de {id}"),
            format!("battery_alias:{id}"),
        ));
        peripheral_rows.push(Row::ToggleOwned(
            format!("Ocultar {id}"),
            format!("battery_hidden:{id}"),
        ));
    }
    sections.push(("Periféricos".into(), peripheral_rows));
    sections
}

/// `Matches` del juez: búsqueda sin mayúsculas ni espacios
/// combinantes (acentos), como `CompareOptions.IgnoreCase |
/// IgnoreNonSpace`.
fn fold_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'ō' | 'ŏ' | 'ő' => 'o',
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
            'ý' | 'ÿ' => 'y',
            'ñ' => 'n',
            'ç' | 'ć' | 'č' => 'c',
            _ => c,
        })
        .collect()
}

fn settings_matches(text: &str, query: &str) -> bool {
    let q = fold_text(query.trim());
    q.is_empty() || fold_text(text).contains(&q)
}

fn row_label_of(row: &Row) -> &str {
    match row {
        Row::Toggle(l, _) | Row::Slider(l, _, _, _) | Row::Choice(l, _, _) | Row::Button(l, _) => l,
        Row::Text(l, _) | Row::ToggleOwned(l, _) => l,
        Row::Info(_) | Row::PlayerPreview | Row::GlassPreview(_) => "",
    }
}

fn toggle_field(row: &Row) -> Option<&str> {
    match row {
        Row::Toggle(_, field) => Some(field),
        Row::ToggleOwned(_, field) => Some(field),
        _ => None,
    }
}

struct SettingsState {
    cfg: Config,
    sections: Vec<(String, Vec<Row>)>,
    sidebar_icons: SidebarIcons,
    section: usize,
    dock_advanced: bool,
    scroll: f32,
    drag_start: f32,
    drag_offset: f32,
    dragging_scroll: bool,
    light: bool,
    data_dir: String,
    closed: bool,
    dirty: bool,
    confirm: Option<PowerKind>,
    pending_power: Option<PowerKind>,
    pending_panel: Option<Act>,
    query: String,
    search_focus: bool,
    #[cfg(feature = "herramientas-elevadas")]
    admin_elevated: bool,
    #[cfg(feature = "herramientas-elevadas")]
    admin_same: bool,
    confirm_admin: Option<bool>,
    confirm_shell_icons: bool,
    admin_notice: Option<String>,
    exit_code: i32,
    windows: WindowsUi,
    hidden_rx: Option<std::sync::mpsc::Receiver<Vec<String>>>,
    reset_widget_layout: bool,
    widget_focus: Option<usize>,
    text_field: Option<String>,
    text_buf: String,
}

impl SettingsState {
    fn save(&self) {
        let _ = std::fs::create_dir_all(&self.data_dir);
        let path = Path::new(&self.data_dir).join("config.ini");
        let mut cfg = self.cfg.clone();
        if let Ok(text) = std::fs::read_to_string(&path) {
            let saved = Config::parse(&text);
            cfg.isla_dx = saved.isla_dx;
            cfg.isla_dy = saved.isla_dy;
            cfg.isla_ultimo_panel = if cfg.isla_recordar_panel {
                saved.isla_ultimo_panel
            } else {
                0
            };
        }
        let _ = std::fs::write(path, cfg.to_ini_text());
    }

    fn reset_widgets(&mut self) {
        self.cfg.widgets = Default::default();
        self.cfg.widget_clock = Default::default();
        self.cfg.widgets_above = false;
        self.reset_widget_layout = true;
        self.save();
    }

    fn reset_section(&mut self, index: usize) {
        let defaults = Config::default();
        if self.sections[index].0 == "Reproductor" && !self.data_dir.is_empty() {
            let _ =
                std::fs::remove_file(Path::new(&self.data_dir).join("reproductor-posicion.txt"));
        }
        for row in &self.sections[index].1 {
            match row {
                Row::Toggle(..) | Row::ToggleOwned(..) => {
                    let field = toggle_field(row).unwrap();
                    set_cfg_bool(&mut self.cfg, field, cfg_bool(&defaults, field))
                }
                Row::Slider(_, field, ..) => {
                    set_cfg_f32(&mut self.cfg, field, cfg_f32(&defaults, field))
                }
                Row::Choice(_, field, _) => {
                    set_cfg_int(&mut self.cfg, field, cfg_int(&defaults, field))
                }
                Row::Text(_, field) => set_cfg_text(&mut self.cfg, field, ""),
                _ => {}
            }
        }
    }

    fn toggle_dock_advanced(&mut self, height: i32, scale: f32) {
        self.dock_advanced = !self.dock_advanced;
        self.scroll = self.scroll.min(self.row_max_scroll(height, scale));
        self.dirty = true;
    }

    fn row_max_scroll(&self, height: i32, s: f32) -> f32 {
        if !self.filtering() && self.section == settings_windows::SECTION_INDEX {
            0.0
        } else {
            max_scroll_for(&self.display_rows(), height, s)
        }
    }

    fn ensure_row_visible(&mut self, index: usize, height: i32, s: f32) {
        let display = self.display_rows();
        let max = max_scroll_for(&display, height, s);
        if index >= display.len() {
            return;
        }
        let offset: f32 = display[..index]
            .iter()
            .map(|(_, row)| row_height(row, s))
            .sum();
        let h = row_height(&display[index].1, s);
        let top = TOP * s;
        let bottom = height as f32 - 16.0 * s;
        let y = top + offset - self.scroll;
        if y < top {
            self.scroll = offset.min(max);
        } else if y + h > bottom {
            self.scroll = (offset + h - (bottom - top)).clamp(0.0, max);
        }
        self.scroll = self.scroll.clamp(0.0, max);
    }

    fn scroll_wheel(&mut self, delta: i32, width: i32, height: i32, s: f32) {
        let step = delta as f32 * ROW_H * s / 120.0;
        if !self.filtering() && self.section == settings_windows::SECTION_INDEX {
            let cw = width as f32 - SIDE_W * s;
            let max = settings_windows::max_scroll(&self.windows, cw, height, s);
            self.windows.scroll = (self.windows.scroll - step).clamp(0.0, max);
            self.dirty = true;
            return;
        }
        let max = self.row_max_scroll(height, s);
        self.scroll = (self.scroll - step).clamp(0.0, max);
        self.dirty = true;
    }

    fn scroll_key(&mut self, key: usize, height: i32, s: f32) -> bool {
        if !self.filtering() && self.section == settings_windows::SECTION_INDEX {
            return false;
        }
        let max = self.row_max_scroll(height, s);
        let view = (height as f32 - (TOP + 16.0) * s).max(1.0);
        let next = match key {
            0x26 => self.scroll - ROW_H * s,
            0x28 => self.scroll + ROW_H * s,
            0x21 => self.scroll - view,
            0x22 => self.scroll + view,
            0x24 => 0.0,
            0x23 => max,
            _ => return false,
        }
        .clamp(0.0, max);
        if (next - self.scroll).abs() > 0.01 {
            self.scroll = next;
            self.dirty = true;
        }
        true
    }

    /// Pulsación en la banda de la barra (9·s a la derecha). Devuelve
    /// Some(true) si inicia arrastre del pulgar.
    fn scroll_mouse_down(
        &mut self,
        px: f32,
        py: f32,
        width: i32,
        height: i32,
        s: f32,
    ) -> Option<bool> {
        if self.filtering() || self.section == settings_windows::SECTION_INDEX {
            return None;
        }
        let max = self.row_max_scroll(height, s);
        if max <= 0.0 || px < width as f32 - 9.0 * s || py < TOP * s {
            return None;
        }
        let (_, ty, _, th) = scroll_thumb(self.scroll, max, width, height, s)?;
        let view = (height as f32 - TOP * s).max(1.0);
        if py < ty {
            self.scroll = (self.scroll - view).clamp(0.0, max);
        } else if py >= ty + th {
            self.scroll = (self.scroll + view).clamp(0.0, max);
        } else {
            self.drag_start = py;
            self.drag_offset = self.scroll;
            self.dragging_scroll = true;
            return Some(true);
        }
        self.dirty = true;
        Some(false)
    }

    fn scroll_mouse_move(&mut self, py: f32, width: i32, height: i32, s: f32) {
        if !self.dragging_scroll {
            return;
        }
        let max = self.row_max_scroll(height, s);
        let Some((_, _, _, th)) = scroll_thumb(self.scroll, max, width, height, s) else {
            return;
        };
        let view = (height as f32 - TOP * s).max(1.0);
        let denom = (view - th).max(1.0);
        self.scroll = (self.drag_offset + (py - self.drag_start) * max / denom).clamp(0.0, max);
        self.dirty = true;
    }

    fn set_startup(&mut self, enabled: bool) {
        let Some((backend, exe)) = startup_context(&self.data_dir) else {
            return;
        };
        match macdock_installer::setup::set_startup(&backend, &exe, enabled) {
            Ok(()) => self.sections = sections(&self.data_dir),
            Err(error) => self.admin_notice = Some(error.to_string()),
        }
        self.widget_focus = None;
        self.dirty = true;
    }

    fn widget_key(&mut self, key: usize, backwards: bool, height: i32, scale: f32) -> bool {
        if key == 0x1B && self.widget_focus.take().is_some() {
            return true;
        }
        if key != 9 && self.widget_focus.is_none() {
            return false;
        }
        let display = self.display_rows();
        if key == 9 {
            let rows: Vec<_> = display
                .iter()
                .enumerate()
                .filter_map(|(index, (section, row))| {
                    let name = self.sections[*section].0.as_str();
                    ((name == "Widgets" && !matches!(row, Row::Info(_)))
                        || (name == "Dock" && !matches!(row, Row::Info(_)))
                        || (name == "Reproductor"
                            && !matches!(row, Row::Info(_) | Row::PlayerPreview))
                        || matches!(
                            row,
                            Row::Slider(_, "isla_expandir_hover_ms" | "isla_aviso_seg", _, _)
                                | Row::Toggle(_, "anim_abrir_scale" | "anim_launch_bounce")
                                | Row::Choice(_, "anim_genie_vel" | "volume_hud_duration_ms", _)
                                | Row::Button(
                                    _,
                                    Act::SetStartup(_) | Act::OpenAppVolume | Act::OpenPeripherals
                                )
                        )
                        || (name == "Periféricos"
                            && matches!(
                                row,
                                Row::Toggle(..)
                                    | Row::ToggleOwned(..)
                                    | Row::Choice(..)
                                    | Row::Button(_, Act::ResetSection(_))
                            )))
                    .then_some(index)
                })
                .collect();
            if rows.is_empty() {
                return false;
            }
            let current = self
                .widget_focus
                .and_then(|index| rows.iter().position(|r| *r == index));
            let next = match (current, backwards) {
                (Some(i), true) => (i + rows.len() - 1) % rows.len(),
                (Some(i), false) => (i + 1) % rows.len(),
                (None, true) => rows.len() - 1,
                (None, false) => 0,
            };
            let index = rows[next];
            self.widget_focus = Some(index);
            self.search_focus = false;
            self.ensure_row_visible(index, height, scale);
            return true;
        }
        let Some((_, row)) = self.widget_focus.and_then(|index| display.get(index)) else {
            return false;
        };
        match row {
            Row::Toggle(..) | Row::ToggleOwned(..) if matches!(key, 13 | 32) => {
                let field = toggle_field(row).unwrap();
                let next = !cfg_bool(&self.cfg, field);
                if let Some(name) = field.strip_prefix("hidden:") {
                    set_hidden_app(&mut self.cfg, name, next);
                } else {
                    set_cfg_bool(&mut self.cfg, field, next);
                }
            }
            Row::Button(_, action @ (Act::OpenAppVolume | Act::OpenPeripherals))
                if matches!(key, 13 | 32) =>
            {
                self.pending_panel = Some(*action);
                return true;
            }
            Row::Choice(_, field, options) if matches!(key, 13 | 32 | 0x25 | 0x27) => {
                let step = if key == 0x25 { -1 } else { 1 };
                let next = (cfg_int(&self.cfg, field) + step).rem_euclid(options.len() as i32);
                set_cfg_int(&mut self.cfg, field, next);
            }
            Row::Slider(_, field, min, max) if matches!(key, 0x25 | 0x27) => {
                let step = if *field == "isla_expandir_hover_ms" {
                    macdock_core::config::ISLA_HOVER_STEP_MS as f32
                } else {
                    1.0
                };
                let delta = if key == 0x25 { -step } else { step };
                let next = (cfg_f32(&self.cfg, field) + delta).clamp(*min, *max);
                set_cfg_f32(&mut self.cfg, field, next);
            }
            Row::Button(_, Act::ResetWidgets) if matches!(key, 13 | 32) => {
                self.reset_widgets();
                return true;
            }
            Row::Button(_, Act::SetStartup(enabled)) if matches!(key, 13 | 32) => {
                self.set_startup(*enabled);
                return true;
            }
            Row::Button(_, Act::ResetSection(section)) if matches!(key, 13 | 32) => {
                self.reset_section(*section);
            }
            Row::Button(_, Act::ToggleDockAdvanced) if matches!(key, 13 | 32) => {
                self.toggle_dock_advanced(height, scale);
                return true;
            }
            _ => return false,
        }
        self.save();
        true
    }

    fn filtering(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// Secciones visibles en la barra lateral (`FilterSections`):
    /// coinciden por nombre o porque alguna opción suya coincide.
    fn visible_sections(&self) -> Vec<usize> {
        if !self.filtering() {
            return (0..self.sections.len()).collect();
        }
        let q = self.query.trim();
        self.sections
            .iter()
            .enumerate()
            .filter(|(_, (name, rows))| {
                settings_matches(name, q)
                    || rows.iter().any(|r| settings_matches(row_label_of(r), q))
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Filas a mostrar: las de la sección activa o, filtrando,
    /// las opciones de todas las secciones cuyo título o sección
    /// coincide (vista "Resultados" del juez). Cada fila lleva
    /// el índice de su sección para etiquetarla.
    fn display_rows(&self) -> Vec<(usize, Row)> {
        if !self.filtering() {
            let (name, rows) = &self.sections[self.section];
            let mut display = Vec::with_capacity(rows.len());
            for row in rows {
                if name == "Dock"
                    && matches!(row, Row::Slider(_, "magnification", ..))
                    && !self.cfg.magnify
                {
                    continue;
                }
                if matches!(row, Row::Button(_, Act::ToggleDockAdvanced)) {
                    if !self.dock_advanced {
                        display.push((self.section, row.clone()));
                        break;
                    }
                    display.push((
                        self.section,
                        Row::Button("Ocultar avanzado del Dock", Act::ToggleDockAdvanced),
                    ));
                } else {
                    display.push((self.section, row.clone()));
                }
            }
            return display;
        }
        let q = self.query.trim();
        let mut out = Vec::new();
        for (si, (name, rows)) in self.sections.iter().enumerate() {
            for row in rows {
                if matches!(
                    row,
                    Row::Info(_)
                        | Row::PlayerPreview
                        | Row::GlassPreview(_)
                        | Row::Button(_, Act::ToggleDockAdvanced)
                ) {
                    continue;
                }
                if settings_matches(row_label_of(row), q) || settings_matches(name, q) {
                    out.push((si, row.clone()));
                }
            }
        }
        out
    }
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

const SIDE_W: f32 = 210.0;
const SIDE_TOP: f32 = 72.0;
const SIDE_ROW_H: f32 = 32.0;
const ROW_H: f32 = 38.0;
const TOP: f32 = 56.0;
const BATTERY_SWATCH_STEP: f32 = 22.0;
const BATTERY_SWATCH_WIDTH: f32 = BATTERY_SWATCH_STEP * 9.0;

const RADIO_ITEM_H: f32 = 26.0;

/// Altura de fila: las elecciones de 2–4 opciones se pintan como
/// radios verticales (10 + 26·n)·s, como `SettingsRadios` del juez.
fn row_height(row: &Row, s: f32) -> f32 {
    let base = ROW_H * s;
    match row {
        Row::PlayerPreview => 226.0 * s,
        Row::GlassPreview(_) => 64.0 * s,
        Row::Choice(_, "isla_tema", _) => base.max(116.0 * s),
        Row::Choice(_, _, options) if (2..=4).contains(&options.len()) => {
            base.max((10.0 + RADIO_ITEM_H * options.len() as f32) * s)
        }
        _ => base,
    }
}

/// Índice de la baldosa de tema visible para el valor de config
/// (`ThemeTile` del juez: 0 Oscuro → 1, 1 Claro → 0, 2 Auto → 2).
fn theme_tile_index(cfg_value: i32) -> usize {
    match cfg_value {
        1 => 0,
        2 => 2,
        _ => 1,
    }
}

fn theme_tile_value(index: usize) -> i32 {
    match index {
        0 => 1,
        1 => 0,
        _ => 2,
    }
}

/// Baldosa de tema (0..3) bajo `x`; las tres ocupan el ancho del
/// contenido con 14·s de margen a cada lado y 4·s por celda.
fn theme_tile_at(x: f32, cx: f32, cw: f32, s: f32) -> Option<usize> {
    let left = cx + 18.0 * s;
    let total = cw - 36.0 * s;
    if total <= 0.0 || x < left || x > left + total {
        return None;
    }
    let cell = total / 3.0;
    Some((((x - left) / cell).floor() as usize).min(2))
}

fn paint_theme_scheme(canvas: &Canvas, x: f32, y: f32, w: f32, h: f32, light: bool) {
    let window = if light {
        argb(255, 247, 247, 249)
    } else {
        argb(255, 40, 40, 43)
    };
    let sidebar = if light {
        argb(255, 220, 222, 228)
    } else {
        argb(255, 28, 28, 30)
    };
    let tile = if light {
        argb(255, 255, 255, 255)
    } else {
        argb(255, 75, 75, 81)
    };
    let accent = argb(255, 0, 103, 209);
    canvas.fill_rect_f(window, x, y, w, h);
    let side = w / 4.0;
    let line = (h / 6.0).max(1.0);
    canvas.fill_rect_f(sidebar, x, y, side, h);
    canvas.fill_rect_f(
        accent,
        x + line / 2.0,
        y + line * 2.0,
        (side - line).max(1.0),
        (line / 2.0).max(1.0),
    );
    let tx = x + side + line;
    let tw = (x + w - tx - line).max(1.0);
    for i in 0..2 {
        let ty = y + line * (i as f32 * 2.0 + 1.0);
        let card = RectF {
            x: tx,
            y: ty,
            width: tw,
            height: line * 1.5,
        };
        let rad = (line / 3.0).max(1.0);
        canvas.fill_rounded_rect(tile, card, rad);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_theme_tiles(
    canvas: &Canvas,
    cx: f32,
    cw: f32,
    ry: f32,
    rh: f32,
    s: f32,
    st: &SettingsState,
    label: &str,
    field: &str,
    options: &[&str],
    fg: u32,
    border: u32,
) {
    let light_theme = st.light;
    let choice_fill = if light_theme {
        argb(255, 239, 239, 244)
    } else {
        argb(255, 58, 58, 63)
    };
    let accent = argb(255, 10, 132, 255);
    canvas.draw_text(
        label,
        FontKind::Regular,
        13.0 * s,
        RectF {
            x: cx + 14.0 * s,
            y: ry + 4.0 * s,
            width: cw - 28.0 * s,
            height: 26.0 * s,
        },
        fg,
        false,
    );
    let idx = theme_tile_index(cfg_int(&st.cfg, field));
    let n = options.len().max(1);
    let left = cx + 18.0 * s;
    let total = cw - 36.0 * s;
    let cell = total / n as f32;
    let ty = ry + 29.0 * s;
    let th = (rh - 31.0 * s).max(1.0);
    for (i, opt) in options.iter().enumerate() {
        let tx = left + i as f32 * cell;
        let tw = (cell - 8.0 * s).max(1.0);
        let selected = i == idx;
        let frame = RectF {
            x: tx,
            y: ty,
            width: tw,
            height: th,
        };
        canvas.fill_rounded_rect(choice_fill, frame, 7.0 * s);
        let preview_h = th - 25.0 * s;
        let rad = 7.0 * s;
        if let Some(path) = canvas.rounded_rect_path(
            RectF {
                x: tx + 2.0 * s,
                y: ty + 2.0 * s,
                width: (tw - 4.0 * s).max(1.0),
                height: (preview_h - 4.0 * s).max(1.0),
            },
            rad,
        ) {
            let state = canvas.save();
            canvas.clip_path_intersect(&path);
            let area_x = tx + 2.0 * s;
            let area_y = ty + 2.0 * s;
            let area_w = (tw - 4.0 * s).max(1.0);
            let area_h = (preview_h - 4.0 * s).max(1.0);
            // "Claro" solo claro; "Oscuro" solo oscuro; "Automático"
            // mitad izquierda clara y derecha oscura (PaintPreview).
            if *opt != "Oscuro" {
                paint_theme_scheme(canvas, area_x, area_y, area_w, area_h, true);
            }
            if *opt != "Claro" {
                let half = area_w / 2.0;
                let ox = if *opt == "Automático" {
                    area_x + half
                } else {
                    area_x
                };
                let ow = if *opt == "Automático" { half } else { area_w };
                paint_theme_scheme(canvas, ox, area_y, ow, area_h, false);
            }
            canvas.restore(state);
        }
        canvas.stroke_rounded_rect(
            if selected { accent } else { border },
            if selected { 1.5 } else { 1.0 },
            frame,
            7.0 * s,
        );
        canvas.draw_text(
            opt,
            if selected {
                FontKind::SemiBold
            } else {
                FontKind::Regular
            },
            12.5 * s,
            RectF {
                x: tx,
                y: ty + preview_h,
                width: tw,
                height: 25.0 * s,
            },
            fg,
            true,
        );
    }
}

fn sidebar_step(count: usize, height: i32, s: f32) -> f32 {
    let available = (height as f32 - SIDE_TOP * s - 6.0 * s).max(1.0);
    (available / count.max(1) as f32).min(SIDE_ROW_H * s)
}

/// Máximo desplazamiento en píxeles (como `SettingsViewport.Maximum`).
fn max_scroll_for(display: &[(usize, Row)], height: i32, s: f32) -> f32 {
    if display.is_empty() {
        return 0.0;
    }
    let content: f32 = display.iter().map(|(_, row)| row_height(row, s)).sum();
    let view = (height as f32 - (TOP + 16.0) * s).max(1.0);
    (content - view).max(0.0)
}

/// Filas visibles desde `scroll` (píxeles): (índice en `display`, fila, y, alto).
fn layout_rows(
    display: &[(usize, Row)],
    scroll: f32,
    height: i32,
    s: f32,
) -> Vec<(usize, Row, f32, f32)> {
    let mut out = Vec::new();
    let top = TOP * s;
    let bottom = height as f32 - 16.0 * s;
    let mut y = top - scroll;
    for (i, (_, row)) in display.iter().enumerate() {
        if y >= bottom {
            break;
        }
        let h = row_height(row, s);
        if y + h > top {
            out.push((i, row.clone(), y, h));
        }
        y += h;
    }
    out
}

/// Geometría de la barra (x, y, ancho, alto) como `SettingsViewport.Thumb`.
fn scroll_thumb(
    scroll: f32,
    max: f32,
    width: i32,
    height: i32,
    s: f32,
) -> Option<(f32, f32, f32, f32)> {
    let view_h = height as f32 - TOP * s;
    if view_h <= 0.0 || max <= 0.0 {
        return None;
    }
    let content_h = view_h + max;
    let grip = view_h.min((28.0 * s).max(view_h * view_h / content_h.max(1.0)));
    let x = width as f32 - 5.0 * s;
    let y = TOP * s + (view_h - grip) * (scroll / max).clamp(0.0, 1.0);
    Some((x, y, 4.0 * s, grip))
}

/// Opción de radio bajo `py` en una fila de altura `rh` (None fuera).
fn radio_hit(ry: f32, rh: f32, n: usize, s: f32, py: f32) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let item_h = RADIO_ITEM_H * s;
    let top = ry + (rh - item_h * n as f32) / 2.0;
    let idx = ((py - top) / item_h).floor() as i32;
    if idx >= 0 && (idx as usize) < n {
        Some(idx as usize)
    } else {
        None
    }
}

/// Diálogo de confirmación (energía o restaurar ajuste de Windows):
/// caja 400×190·s centrada, título, texto envuelto y Cancelar/Sí.
fn draw_confirm_dialog(
    canvas: &Canvas,
    width: i32,
    height: i32,
    s: f32,
    light: bool,
    heading: &str,
    body: &str,
) {
    let fg = if light {
        argb(255, 28, 28, 30)
    } else {
        argb(255, 236, 236, 240)
    };
    let box_bg = if light {
        argb(255, 226, 226, 232)
    } else {
        argb(255, 56, 56, 62)
    };
    let border = if light {
        argb(255, 216, 216, 222)
    } else {
        argb(255, 70, 70, 78)
    };
    let accent = argb(255, 10, 132, 255);
    let pw = 400.0 * s;
    let ph = 190.0 * s;
    let px0 = (width as f32 - pw) / 2.0;
    let py0 = (height as f32 - ph) / 2.0;
    canvas.fill_rounded_rect(
        if light {
            argb(255, 255, 255, 255)
        } else {
            argb(255, 56, 56, 62)
        },
        RectF {
            x: px0,
            y: py0,
            width: pw,
            height: ph,
        },
        12.0 * s,
    );
    canvas.stroke_rounded_rect(
        border,
        1.0,
        RectF {
            x: px0,
            y: py0,
            width: pw,
            height: ph,
        },
        12.0 * s,
    );
    canvas.draw_text(
        heading,
        FontKind::SemiBold,
        15.0 * s,
        RectF {
            x: px0 + 20.0 * s,
            y: py0 + 16.0 * s,
            width: pw - 40.0 * s,
            height: 24.0 * s,
        },
        fg,
        true,
    );
    // Texto con ajuste manual de línea (sin medir -> ~52 car./línea).
    let mut wrapped: Vec<String> = Vec::new();
    for para in body.lines() {
        if para.is_empty() {
            wrapped.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if cur.len() + word.len() + 1 > 52 && !cur.is_empty() {
                wrapped.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            wrapped.push(cur);
        }
    }
    for (i, line) in wrapped.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        canvas.draw_text(
            line,
            FontKind::Regular,
            12.0 * s,
            RectF {
                x: px0 + 20.0 * s,
                y: py0 + 52.0 * s + i as f32 * 18.0 * s,
                width: pw - 40.0 * s,
                height: 18.0 * s,
            },
            fg,
            true,
        );
    }
    for (label, bx) in [("Cancelar", px0 + 30.0 * s), ("Sí", px0 + pw - 130.0 * s)] {
        canvas.fill_rounded_rect(
            if label == "Sí" { accent } else { box_bg },
            RectF {
                x: bx,
                y: py0 + ph - 48.0 * s,
                width: 100.0 * s,
                height: 32.0 * s,
            },
            8.0 * s,
        );
        canvas.draw_text(
            label,
            FontKind::SemiBold,
            13.0 * s,
            RectF {
                x: bx,
                y: py0 + ph - 42.0 * s,
                width: 100.0 * s,
                height: 20.0 * s,
            },
            if label == "Sí" {
                argb(255, 255, 255, 255)
            } else {
                fg
            },
            true,
        );
    }
}

/// Botón pulsado en el diálogo de confirmación: `Some(true)` = Sí,
/// `Some(false)` = Cancelar, `None` = fuera de los botones.
fn confirm_button_hit(px: f32, py: f32, width: i32, height: i32, s: f32) -> Option<bool> {
    let pw = 400.0 * s;
    let ph = 190.0 * s;
    let px0 = (width as f32 - pw) / 2.0;
    let py0 = (height as f32 - ph) / 2.0;
    let by = py0 + ph - 48.0 * s;
    let in_btn = |bx: f32| px >= bx && px < bx + 100.0 * s && py >= by && py < by + 32.0 * s;
    if in_btn(px0 + 30.0 * s) {
        Some(false)
    } else if in_btn(px0 + pw - 130.0 * s) {
        Some(true)
    } else {
        None
    }
}

fn draw_settings(canvas: &Canvas, st: &SettingsState, width: i32, height: i32, s: f32) {
    let (bg, fg, sub, side_bg, box_bg, border) = if st.light {
        (
            argb(255, 246, 246, 248),
            argb(255, 28, 28, 30),
            argb(255, 120, 120, 128),
            argb(255, 236, 236, 240),
            argb(255, 226, 226, 232),
            argb(255, 216, 216, 222),
        )
    } else {
        (
            argb(255, 40, 40, 44),
            argb(255, 236, 236, 240),
            argb(255, 150, 150, 160),
            argb(255, 32, 32, 36),
            argb(255, 56, 56, 62),
            argb(255, 70, 70, 78),
        )
    };
    let accent = argb(255, 10, 132, 255);
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        12.0 * s,
    );
    let sw = SIDE_W * s;
    canvas.fill_rect(side_bg, 0, 0, sw as i32, height);
    // Semáforos (el rojo cierra, como en el Finder).
    for (i, c) in [
        argb(255, 237, 106, 90),
        argb(255, 244, 191, 79),
        argb(255, 98, 197, 84),
    ]
    .iter()
    .enumerate()
    {
        canvas.fill_ellipse(
            *c,
            (14.0 * s + i as f32 * 20.0 * s) as i32,
            (12.0 * s) as i32,
            (12.0 * s) as i32,
            (12.0 * s) as i32,
        );
    }
    // Buscador (searchBox del juez): caja redondeada sobre la
    // lista; marcador "Buscar" en gris si está vacía.
    {
        let (bx, by, bw, bh) = (10.0 * s, 36.0 * s, sw - 20.0 * s, 28.0 * s);
        canvas.fill_rounded_rect(
            box_bg,
            RectF {
                x: bx,
                y: by,
                width: bw,
                height: bh,
            },
            8.0 * s,
        );
        if st.search_focus {
            canvas.stroke_rounded_rect(
                accent,
                1.5,
                RectF {
                    x: bx,
                    y: by,
                    width: bw,
                    height: bh,
                },
                8.0 * s,
            );
        }
        let (text, color) = if st.query.is_empty() {
            ("Buscar", sub)
        } else {
            (st.query.as_str(), fg)
        };
        canvas.draw_text(
            text,
            FontKind::Regular,
            12.5 * s,
            RectF {
                x: bx + 10.0 * s,
                y: by + 6.0 * s,
                width: bw - 20.0 * s,
                height: 17.0 * s,
            },
            color,
            false,
        );
    }
    // Lista de secciones (filtrada si hay búsqueda); se ajusta a la altura
    // para que la última siga siendo clicable.
    let visible_secs = st.visible_sections();
    let step = sidebar_step(visible_secs.len(), height, s);
    let pill_h = (step - 4.0 * s).max(18.0 * s);
    let mut sy = SIDE_TOP * s;
    for &i in &visible_secs {
        let name = &st.sections[i].0;
        if i == st.section {
            canvas.fill_rounded_rect(
                accent,
                RectF {
                    x: 10.0 * s,
                    y: sy + (step - pill_h) / 2.0,
                    width: sw - 20.0 * s,
                    height: pill_h,
                },
                8.0 * s,
            );
        }
        let icon_size = (18.0 * s).round();
        st.sidebar_icons.draw(
            canvas,
            name,
            RectF {
                x: (20.0 * s).round(),
                y: (sy + (step - icon_size) / 2.0).round(),
                width: icon_size,
                height: icon_size,
            },
        );
        canvas.draw_text(
            name,
            FontKind::Regular,
            13.0 * s,
            RectF {
                x: 46.0 * s,
                y: sy + (step - 20.0 * s) / 2.0,
                width: sw - 58.0 * s,
                height: 20.0 * s,
            },
            if i == st.section {
                argb(255, 255, 255, 255)
            } else {
                fg
            },
            false,
        );
        sy += step;
    }
    // Título de la sección ("Resultados" si se está filtrando).
    let cx = sw;
    let cw = width as f32 - sw;
    let title = if st.filtering() {
        "Resultados".to_string()
    } else {
        st.sections[st.section].0.clone()
    };
    canvas.draw_text(
        &title,
        FontKind::SemiBold,
        17.0 * s,
        RectF {
            x: cx + 20.0 * s,
            y: 14.0 * s,
            width: cw - 40.0 * s,
            height: 26.0 * s,
        },
        fg,
        false,
    );
    canvas.fill_rect(border, cx as i32, (44.0 * s) as i32, cw as i32, 1);
    // Filas visibles (de la sección o de Resultados).
    let display = if !st.filtering() && st.section == settings_windows::SECTION_INDEX {
        settings_windows::draw(canvas, &st.windows, cx, cw, height, s, st.light);
        Vec::new()
    } else {
        st.display_rows()
    };
    let ctrl_x = width as f32 - 24.0 * s;
    let visible = layout_rows(&display, st.scroll, height, s);
    let max_scroll = if !st.filtering() && st.section == settings_windows::SECTION_INDEX {
        0.0
    } else {
        max_scroll_for(&display, height, s)
    };
    let clip_state = canvas.save();
    canvas.graphics().set_clip_rect(
        cx as i32,
        (TOP * s) as i32,
        cw.max(1.0) as i32,
        (height as f32 - TOP * s).max(1.0) as i32,
        true,
    );
    for (ri, row, ry, rh) in visible {
        if st.widget_focus == Some(ri) {
            canvas.stroke_rounded_rect(
                fg,
                s.max(1.0),
                RectF {
                    x: cx + 5.0 * s,
                    y: ry + 2.0 * s,
                    width: cw - 11.0 * s,
                    height: rh - 4.0 * s,
                },
                6.0 * s,
            );
        }
        let label = match row {
            Row::Toggle(l, _) => l,
            Row::Slider(l, _, _, _) => l,
            Row::Choice(l, _, _) => l,
            Row::Text(ref l, _) | Row::ToggleOwned(ref l, _) => l.as_str(),
            Row::Button(l, _) => l,
            Row::PlayerPreview => {
                crate::player_window::draw_preview(
                    canvas,
                    RectF {
                        x: cx + 12.0 * s,
                        y: ry + 8.0 * s,
                        width: cw - 24.0 * s,
                        height: rh - 16.0 * s,
                    },
                    &st.cfg,
                    st.light,
                );
                continue;
            }
            Row::GlassPreview(surface) => {
                crate::glass_engine::draw_preview(
                    canvas,
                    RectF {
                        x: cx + 20.0 * s,
                        y: ry + 8.0 * s,
                        width: cw - 40.0 * s,
                        height: rh - 16.0 * s,
                    },
                    12.0 * s,
                    &st.cfg,
                    surface,
                    st.light,
                );
                continue;
            }
            Row::Info(t) => {
                canvas.draw_text(
                    &t,
                    FontKind::Regular,
                    12.5 * s,
                    RectF {
                        x: cx + 20.0 * s,
                        y: ry + 4.0 * s,
                        width: cw - 40.0 * s,
                        height: 30.0 * s,
                    },
                    sub,
                    false,
                );
                continue;
            }
        };
        // El tema de la isla ocupa la tarjeta con tres baldosas.
        if let Row::Choice(_, field, options) = &row {
            if *field == "isla_tema" {
                draw_theme_tiles(
                    canvas, cx, cw, ry, rh, s, st, label, field, options, fg, border,
                );
                if ri + 1 < display.len() && ry + rh < height as f32 - 16.0 * s {
                    canvas.fill_rect(border, cx as i32, (ry + rh) as i32, cw as i32, 1);
                }
                continue;
            }
        }
        // Al filtrar, la etiqueta lleva su sección detrás
        // (el juez la antepone como nota de la fila).
        let label_text = if st.filtering() {
            format!("{} · {}", label, st.sections[display[ri].0].0)
        } else {
            label.to_string()
        };
        let label_y = if matches!(row, Row::Choice(_, _, o) if (2..=4).contains(&o.len())) {
            ry + (rh - 20.0 * s) / 2.0
        } else {
            ry + 9.0 * s
        };
        canvas.draw_text(
            &label_text,
            FontKind::Regular,
            13.0 * s,
            RectF {
                x: cx + 20.0 * s,
                y: label_y,
                width: cw - 220.0 * s,
                height: 20.0 * s,
            },
            fg,
            false,
        );
        match row {
            Row::Toggle(..) | Row::ToggleOwned(..) => {
                let field = toggle_field(&row).unwrap();
                let on = cfg_bool(&st.cfg, field);
                let (tw, th) = (44.0 * s, 24.0 * s);
                let tx = ctrl_x - tw;
                let ty = ry + (ROW_H * s - th) / 2.0;
                canvas.fill_rounded_rect(
                    if on { accent } else { box_bg },
                    RectF {
                        x: tx,
                        y: ty,
                        width: tw,
                        height: th,
                    },
                    th / 2.0,
                );
                let kx = if on {
                    tx + tw - th + 2.0 * s
                } else {
                    tx + 2.0 * s
                };
                canvas.fill_ellipse(
                    argb(255, 255, 255, 255),
                    kx as i32,
                    (ty + 2.0 * s) as i32,
                    (th - 4.0 * s) as i32,
                    (th - 4.0 * s) as i32,
                );
            }
            Row::Slider(_, field, min, max) => {
                let tw = 170.0 * s;
                let tx = ctrl_x - tw - 56.0 * s;
                let ty = ry + ROW_H * s / 2.0;
                let v = cfg_f32(&st.cfg, field);
                let frac = ((v - min) / (max - min).max(1.0)).clamp(0.0, 1.0);
                canvas.fill_rounded_rect(
                    box_bg,
                    RectF {
                        x: tx,
                        y: ty - 3.0 * s,
                        width: tw,
                        height: 6.0 * s,
                    },
                    3.0 * s,
                );
                canvas.fill_rounded_rect(
                    accent,
                    RectF {
                        x: tx,
                        y: ty - 3.0 * s,
                        width: tw * frac,
                        height: 6.0 * s,
                    },
                    3.0 * s,
                );
                canvas.fill_ellipse(
                    argb(255, 255, 255, 255),
                    (tx + tw * frac - 8.0 * s) as i32,
                    (ty - 8.0 * s) as i32,
                    (16.0 * s) as i32,
                    (16.0 * s) as i32,
                );
                let text = if field == "magnification" {
                    format!("{}%", v.round() as i32)
                } else if field == "icon_size" {
                    format!("{} px", v.round() as i32)
                } else {
                    format!("{}", v.round() as i32)
                };
                canvas.draw_text(
                    &text,
                    FontKind::Regular,
                    12.0 * s,
                    RectF {
                        x: ctrl_x - 52.0 * s,
                        y: ry + 9.0 * s,
                        width: 52.0 * s,
                        height: 20.0 * s,
                    },
                    sub,
                    true,
                );
            }
            Row::Choice(_, field, options) => {
                let n = options.len();
                if field == "perifericos_color" {
                    let selected = cfg_int(&st.cfg, field) as usize;
                    let x = ctrl_x - BATTERY_SWATCH_WIDTH * s;
                    let y = ry + (rh - 18.0 * s) / 2.0;
                    let size = 18.0 * s;
                    for (i, label) in options.iter().enumerate() {
                        let swatch = RectF {
                            x: x + (i as f32 * BATTERY_SWATCH_STEP + 2.0) * s,
                            y,
                            width: size,
                            height: size,
                        };
                        if let Some(&macdock_battery::Rgb(a, r, g, b)) = i
                            .checked_sub(1)
                            .and_then(|j| macdock_battery::PALETTE.get(j))
                        {
                            canvas.fill_rounded_rect(argb(a, r, g, b), swatch, 4.0 * s);
                        } else {
                            canvas.draw_text("A", FontKind::SemiBold, 12.0 * s, swatch, fg, true);
                        }
                        canvas.stroke_rounded_rect(
                            if i == selected { fg } else { border },
                            if i == selected { 2.0 * s } else { s },
                            swatch,
                            4.0 * s,
                        );
                        if i == selected {
                            canvas.draw_text(
                                label,
                                FontKind::Regular,
                                10.0 * s,
                                RectF {
                                    x,
                                    y: y + size,
                                    width: BATTERY_SWATCH_WIDTH * s,
                                    height: 14.0 * s,
                                },
                                fg,
                                true,
                            );
                        }
                    }
                } else if (2..=4).contains(&n) {
                    let idx = cfg_int(&st.cfg, field).clamp(0, n as i32 - 1) as usize;
                    let d = 14.0 * s;
                    let item_h = RADIO_ITEM_H * s;
                    let rx = cx + cw * 0.64 + 4.0 * s;
                    let top = ry + (rh - item_h * n as f32) / 2.0;
                    let right = cx + cw - 14.0 * s - (rx + 24.0 * s);
                    for (i, opt) in options.iter().enumerate() {
                        let iy = top + i as f32 * item_h;
                        let cy = iy + (item_h - d) / 2.0;
                        if i == idx {
                            canvas.stroke_ellipse(
                                accent,
                                1.5 * s,
                                rx as i32,
                                cy as i32,
                                d as i32,
                                d as i32,
                            );
                            canvas.fill_ellipse(
                                accent,
                                (rx + d / 4.0) as i32,
                                (cy + d / 4.0) as i32,
                                (d / 2.0) as i32,
                                (d / 2.0) as i32,
                            );
                        } else {
                            canvas.stroke_ellipse(
                                sub,
                                1.0 * s,
                                rx as i32,
                                cy as i32,
                                d as i32,
                                d as i32,
                            );
                        }
                        canvas.draw_text(
                            opt,
                            FontKind::Regular,
                            13.0 * s,
                            RectF {
                                x: rx + 24.0 * s,
                                y: iy + (item_h - 20.0 * s) / 2.0,
                                width: right.max(1.0),
                                height: 20.0 * s,
                            },
                            fg,
                            false,
                        );
                    }
                } else {
                    let idx = cfg_int(&st.cfg, field).clamp(0, n as i32 - 1) as usize;
                    let bw = 190.0 * s;
                    let bh = 28.0 * s;
                    let bx = ctrl_x - bw;
                    let by = ry + (rh - bh) / 2.0;
                    canvas.fill_rounded_rect(
                        box_bg,
                        RectF {
                            x: bx,
                            y: by,
                            width: bw,
                            height: bh,
                        },
                        8.0 * s,
                    );
                    canvas.draw_text(
                        &format!("‹ {} ›", options[idx]),
                        FontKind::Regular,
                        12.5 * s,
                        RectF {
                            x: bx,
                            y: by + 5.0 * s,
                            width: bw,
                            height: 18.0 * s,
                        },
                        fg,
                        true,
                    );
                }
            }
            Row::Text(_, field) => {
                let bw = 190.0 * s;
                let bh = 28.0 * s;
                let bx = ctrl_x - bw;
                let by = ry + (rh - bh) / 2.0;
                canvas.fill_rounded_rect(
                    box_bg,
                    RectF {
                        x: bx,
                        y: by,
                        width: bw,
                        height: bh,
                    },
                    8.0 * s,
                );
                if st.text_field.as_deref() == Some(field.as_str()) {
                    canvas.stroke_rounded_rect(
                        accent,
                        1.0 * s,
                        RectF {
                            x: bx + 1.0 * s,
                            y: by + 1.0 * s,
                            width: bw - 2.0 * s,
                            height: bh - 2.0 * s,
                        },
                        7.0 * s,
                    );
                }
                let value = if st.text_field.as_deref() == Some(field.as_str()) {
                    format!("{}|", st.text_buf)
                } else {
                    let v = cfg_text(&st.cfg, field.as_str());
                    if v.is_empty() {
                        "—".into()
                    } else {
                        v
                    }
                };
                canvas.draw_text(
                    &value,
                    FontKind::Regular,
                    12.5 * s,
                    RectF {
                        x: bx + 8.0 * s,
                        y: by + 5.0 * s,
                        width: bw - 16.0 * s,
                        height: 18.0 * s,
                    },
                    fg,
                    false,
                );
            }
            Row::Button(_, _) => {
                let bw = 190.0 * s;
                let bh = 28.0 * s;
                let bx = ctrl_x - bw;
                let by = ry + (rh - bh) / 2.0;
                canvas.fill_rounded_rect(
                    box_bg,
                    RectF {
                        x: bx,
                        y: by,
                        width: bw,
                        height: bh,
                    },
                    8.0 * s,
                );
                canvas.draw_text(
                    label,
                    FontKind::Regular,
                    12.5 * s,
                    RectF {
                        x: bx,
                        y: by + 5.0 * s,
                        width: bw,
                        height: 18.0 * s,
                    },
                    fg,
                    true,
                );
            }
            Row::Info(_) | Row::PlayerPreview | Row::GlassPreview(_) => unreachable!(),
        }
        if ri + 1 < display.len() && ry + rh < height as f32 - 16.0 * s {
            canvas.fill_rect(border, cx as i32, (ry + rh) as i32, cw as i32, 1);
        }
    }
    canvas.restore(clip_state);
    if let Some((tx, ty, tw, th)) = scroll_thumb(st.scroll, max_scroll, width, height, s) {
        let thumb_color = if st.light {
            argb(140, 120, 120, 132)
        } else {
            argb(140, 150, 150, 165)
        };
        canvas.fill_rect(
            thumb_color,
            tx as i32,
            ty as i32,
            tw.ceil().max(1.0) as i32,
            th.ceil().max(1.0) as i32,
        );
    }
    // Confirmaciones (overlay): energía o restaurar ajuste de Windows.
    if let Some(kind) = st.confirm {
        draw_confirm_dialog(
            canvas,
            width,
            height,
            s,
            st.light,
            confirm_title(kind),
            confirm_text(kind),
        );
    }
    if let Some(id) = st.windows.confirm_restore {
        let title = OPTIONS.get(id).map(|o| o.title).unwrap_or("");
        draw_confirm_dialog(
            canvas,
            width,
            height,
            s,
            st.light,
            "EDRIONYX",
            &format!("¿Restaurar el valor original de «{title}»?"),
        );
    }
    if let Some(to_admin) = st.confirm_admin {
        draw_confirm_dialog(
            canvas,
            width,
            height,
            s,
            st.light,
            "EDRIONYX",
            macdock_installer::admin_restart::confirm_text(to_admin),
        );
    }
    if let Some(notice) = &st.admin_notice {
        draw_confirm_dialog(canvas, width, height, s, st.light, "EDRIONYX", notice);
    }
    if st.confirm_shell_icons {
        draw_confirm_dialog(
            canvas,
            width,
            height,
            s,
            st.light,
            "EDRIONYX",
            macdock_installer::shell_icon_recovery::MSG_CONFIRM,
        );
    }
}

/// `AdminRestart.RequestRestart`: valida la ruta, lanza la instancia
/// nueva (elevada con UAC, o estándar vía el Explorador) y espera a
/// que arranque; el error lleva el texto del juez.
#[cfg(feature = "herramientas-elevadas")]
fn request_admin_restart(to_admin: bool, data_dir: &str) -> Result<(), String> {
    use macdock_installer::admin_restart as ar;
    let exe = std::env::current_exe().map_err(|e| ar::launch_error(None, &e.to_string()))?;
    let exe_s = exe.to_string_lossy().into_owned();
    if !ar::valid_path(&exe_s, |p| Path::new(p).exists()) {
        return Err(ar::ERR_INVALID_PATH.to_string());
    }
    let args = ar::arguments(std::process::id(), data_dir, &crate::real_data_dir());
    if to_admin {
        match macdock_native::sys::launch_elevated(&exe_s, &args) {
            Ok(handle) => {
                if handle == 0 || macdock_native::sys::wait_process_exit(handle, 1500) {
                    Err(ar::ERR_CHILD_EXITED.to_string())
                } else {
                    Ok(())
                }
            }
            Err(code) => Err(ar::launch_error(
                Some(code),
                &macdock_native::sys::win32_error_text(code as u32),
            )),
        }
    } else {
        macdock_native::sys::launch_via_explorer(&exe_s, &args);
        let start = std::time::Instant::now();
        loop {
            if macdock_native::sys::other_instance_running() {
                return Ok(());
            }
            if start.elapsed().as_millis() >= 2500 {
                return Err(ar::ERR_SHELL_NO_START.to_string());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}

/// Prechequeo de `RestoreFromSettings` sin interfaz: Ok(true) si hay
/// recuperación pendiente, Ok(false) si no hay nada que restaurar.
#[cfg(feature = "herramientas-elevadas")]
fn shell_icons_precheck(data_dir: &str) -> Result<bool, String> {
    use macdock_installer::shell_icon_recovery as sir;
    let (win, sysd) = crate::shell_windows_dirs();
    let Some(backup) = sir::read_backup(data_dir, &win, &sysd)? else {
        return Ok(false);
    };
    let installed = crate::installed_shell_icon()?;
    sir::needs_recovery(&backup, &crate::read_shell_icon, &installed)
}

/// `ShellIconRecovery.Request`: escribe la solicitud y lanza la
/// copia elevada (`--restore-shell-icons`), esperando su salida.
#[cfg(feature = "herramientas-elevadas")]
fn request_shell_icons(data_dir: &str) -> Result<(), String> {
    use macdock_installer::shell_icon_recovery as sir;
    let (win, sysd) = crate::shell_windows_dirs();
    let Some(backup) = sir::read_backup(data_dir, &win, &sysd)? else {
        return Ok(());
    };
    let installed = crate::installed_shell_icon()?;
    if !sir::needs_recovery(&backup, &crate::read_shell_icon, &installed)? {
        return Ok(());
    }
    let exe = std::env::current_exe()
        .map_err(|e| macdock_installer::admin_restart::launch_error(None, &e.to_string()))?;
    let request_path = Path::new(data_dir).join(sir::REQUEST_NAME);
    macdock_native::write_marker_file(
        &request_path,
        Some(&sir::request_text(std::process::id(), &backup.digest)),
    );
    let result = (|| -> Result<(), String> {
        let handle = macdock_native::sys::launch_elevated(&exe.to_string_lossy(), sir::ARGUMENT)
            .map_err(|code| {
                macdock_installer::admin_restart::launch_error(
                    Some(code),
                    &macdock_native::sys::win32_error_text(code as u32),
                )
            })?;
        if handle == 0 {
            return Err(sir::ERR_NOT_CONFIRMED.to_string());
        }
        if macdock_native::sys::wait_process_exit_code(handle, 120_000) != Some(0) {
            return Err(sir::ERR_NOT_CONFIRMED.to_string());
        }
        if sir::needs_recovery(&backup, &crate::read_shell_icon, &installed)? {
            return Err(sir::ERR_NOT_CONFIRMED.to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(&request_path);
    result
}

/// Ventana de Ajustes del runtime (Ola G).
pub(crate) fn focus_existing() -> bool {
    let Some(hwnd) = macdock_native::find_window(Some("MacDockSettings"), None) else {
        return false;
    };
    if macdock_native::win32::window_process_id(hwnd) != std::process::id() {
        return false;
    }
    macdock_native::window::activate_window(hwnd);
    true
}

pub(crate) const SHORTCUT_GLYPH: &str = "\u{E713}";

pub(crate) fn draw_shortcut_hint(
    canvas: &Canvas,
    anchor: RectF,
    width: i32,
    scale: f32,
    light: bool,
) {
    let pal = crate::mixer::palette(light);
    let width = width as f32;
    let w = (152.0 * scale).min(width);
    let r = RectF {
        x: (anchor.x + (anchor.width - w) / 2.0).clamp(0.0, width - w),
        y: (anchor.y - 31.0 * scale).max(0.0),
        width: w,
        height: 26.0 * scale,
    };
    canvas.fill_rounded_rect(pal.bg, r, 6.0 * scale);
    canvas.stroke_rounded_rect(pal.border, scale.max(1.0), r, 6.0 * scale);
    canvas.draw_text_named_styled(
        "Ajustes de EDRIONYX",
        "Inter",
        11.5 * scale,
        0,
        r,
        pal.ink,
        true,
        true,
    );
}

pub fn run_settings_window(
    data_dir: &str,
    other_open: &dyn Fn() -> bool,
    apply_config: &dyn Fn(&Config),
) -> i32 {
    #[cfg(feature = "test-harness")]
    const PROBE_REENTRY: u32 = 0x8000 + 0x729;
    let _ = std::fs::create_dir_all(data_dir);
    let cfg = crate::load_or_create_config(data_dir);
    let mut applied = cfg.clone();
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let width = (880.0 * scale).min(ww as f32) as i32;
    let height = (600.0 * scale).min(wh as f32) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let state = Rc::new(RefCell::new(SettingsState {
        cfg,
        sections: sections(data_dir),
        sidebar_icons: SidebarIcons::default(),
        section: 0,
        dock_advanced: false,
        scroll: 0.0,
        drag_start: 0.0,
        drag_offset: 0.0,
        dragging_scroll: false,
        light: macdock_native::registry::system_uses_light_theme(),
        data_dir: data_dir.to_string(),
        closed: false,
        dirty: true,
        confirm: None,
        pending_power: None,
        pending_panel: None,
        query: String::new(),
        search_focus: false,
        #[cfg(feature = "herramientas-elevadas")]
        admin_elevated: macdock_native::sys::is_elevated(),
        #[cfg(feature = "herramientas-elevadas")]
        admin_same: macdock_native::sys::same_user(),
        confirm_admin: None,
        confirm_shell_icons: false,
        admin_notice: None,
        exit_code: 0,
        windows: WindowsUi::new(data_dir),
        hidden_rx: None,
        reset_widget_layout: false,
        widget_focus: None,
        text_field: None,
        text_buf: String::new(),
    }));
    let state_handler = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockSettings",
        "Ajustes de EDRIONYX",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            if msg == WM_LBUTTONDOWN {
                activate_window(hwnd);
            }
            // Win32 puede enviar mensajes síncronos al mismo HWND.
            let Ok(mut st) = state_handler.try_borrow_mut() else {
                #[cfg(feature = "test-harness")]
                if msg == PROBE_REENTRY {
                    return Some(1);
                }
                return None;
            };
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
                    st.scroll_mouse_move(py, width, height, scale);
                    Some(0)
                }
                WM_LBUTTONUP => {
                    if st.dragging_scroll {
                        st.dragging_scroll = false;
                        st.dirty = true;
                        drop(st);
                        macdock_native::win32::release_capture();
                    }
                    Some(0)
                }
                WM_MOUSE_CAPTURE_CHANGED => {
                    if st.dragging_scroll {
                        st.dragging_scroll = false;
                        st.dirty = true;
                    }
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    st.widget_focus = None;
                    st.text_field = None;
                    st.text_buf.clear();
                    st.dirty = true;
                    // Confirmación abierta: solo Sí/No.
                    if let Some(kind) = st.confirm {
                        match confirm_button_hit(px, py, width, height, scale) {
                            Some(false) => st.confirm = None,
                            Some(true) => {
                                st.confirm = None;
                                st.pending_power = Some(kind);
                            }
                            None => {}
                        }
                        return Some(0);
                    }
                    if st.windows.confirm_restore.is_some() {
                        if let Some(yes) = confirm_button_hit(px, py, width, height, scale) {
                            if yes {
                                st.windows.confirm_restore_pending(true);
                            } else {
                                st.windows.confirm_restore = None;
                            }
                        }
                        return Some(0);
                    }
                    if st.admin_notice.is_some() {
                        if confirm_button_hit(px, py, width, height, scale).is_some() {
                            st.admin_notice = None;
                        }
                        return Some(0);
                    }
                    #[cfg(feature = "herramientas-elevadas")]
                    if let Some(to_admin) = st.confirm_admin {
                        match confirm_button_hit(px, py, width, height, scale) {
                            Some(true) => {
                                st.confirm_admin = None;
                                match request_admin_restart(to_admin, &st.data_dir) {
                                    Ok(()) => {
                                        // 77: reinicio lanzado; el Dock se cierra al volver.
                                        st.exit_code = 77;
                                        st.closed = true;
                                    }
                                    Err(e) => st.admin_notice = Some(e),
                                }
                            }
                            Some(false) => st.confirm_admin = None,
                            None => {}
                        }
                        return Some(0);
                    }
                    #[cfg(feature = "herramientas-elevadas")]
                    if st.confirm_shell_icons {
                        match confirm_button_hit(px, py, width, height, scale) {
                            Some(true) => {
                                st.confirm_shell_icons = false;
                                match request_shell_icons(&st.data_dir) {
                                    Ok(()) => {
                                        st.admin_notice = Some(
                                            macdock_installer::shell_icon_recovery::MSG_DONE
                                                .to_string(),
                                        )
                                    }
                                    Err(e) => st.admin_notice = Some(e),
                                }
                            }
                            Some(false) => st.confirm_shell_icons = false,
                            None => {}
                        }
                        return Some(0);
                    }
                    // Semáforo rojo.
                    if px >= 14.0 * scale
                        && px < 26.0 * scale
                        && py >= 12.0 * scale
                        && py < 24.0 * scale
                    {
                        st.closed = true;
                        return Some(0);
                    }
                    let sw = SIDE_W * scale;
                    if px < sw {
                        // Caja de búsqueda: solo enfoca.
                        if px >= 10.0 * scale
                            && px < sw - 10.0 * scale
                            && py >= 36.0 * scale
                            && py < 64.0 * scale
                        {
                            st.search_focus = true;
                            return Some(0);
                        }
                        st.search_focus = false;
                        let visible = st.visible_sections();
                        let step = sidebar_step(visible.len(), height, scale);
                        let idx = ((py - SIDE_TOP * scale) / step) as i32;
                        if idx >= 0 && (idx as usize) < visible.len() {
                            // Como el juez: clicar una sección
                            // con búsqueda activa la limpia.
                            let was_filtering = st.filtering();
                            st.section = visible[idx as usize];
                            st.scroll = 0.0;
                            st.dragging_scroll = false;
                            st.windows.scroll = 0.0;
                            if st.section == settings_windows::SECTION_INDEX {
                                st.windows.refresh();
                            }
                            if was_filtering {
                                st.query.clear();
                            }
                        }
                        return Some(0);
                    }
                    st.search_focus = false;
                    if let Some(dragging) = st.scroll_mouse_down(px, py, width, height, scale) {
                        if dragging {
                            drop(st);
                            macdock_native::win32::set_capture(hwnd);
                        }
                        return Some(0);
                    }
                    let display = st.display_rows();
                    if py < TOP * scale {
                        return Some(0);
                    }
                    if !st.filtering() && st.section == settings_windows::SECTION_INDEX {
                        if let Some(hit) = settings_windows::hit_test(
                            &st.windows,
                            px,
                            py,
                            sw,
                            width as f32 - sw,
                            height,
                            scale,
                        ) {
                            if let WindowsHit::Link(idx) = hit {
                                let mut launch =
                                    |uri: &str| macdock_native::shell_execute_open(Path::new(uri));
                                st.windows.click_link(idx, &mut launch);
                            } else {
                                st.windows.click(hit);
                            }
                        } else {
                            st.windows.commit_edit();
                        }
                        return Some(0);
                    }
                    let layout = layout_rows(&display, st.scroll, height, scale);
                    let Some((_, row, ry, rh)) = layout
                        .into_iter()
                        .find(|(_, _, y, h)| py >= *y && py < *y + *h)
                    else {
                        return Some(0);
                    };
                    match row {
                        Row::Toggle(..) | Row::ToggleOwned(..) => {
                            let field = toggle_field(&row).unwrap();
                            let v = !cfg_bool(&st.cfg, field);
                            if let Some(key) = field.strip_prefix("hidden:") {
                                set_hidden_app(&mut st.cfg, key, v);
                            } else {
                                set_cfg_bool(&mut st.cfg, field, v);
                            }
                            st.save();
                        }
                        Row::Slider(_, field, min, max) => {
                            let tw = 170.0 * scale;
                            let tx = width as f32 - 24.0 * scale - tw - 56.0 * scale;
                            let frac = ((px - tx) / tw).clamp(0.0, 1.0);
                            let v = min + frac * (max - min);
                            set_cfg_f32(&mut st.cfg, field, v);
                            st.save();
                        }
                        Row::Choice(_, field, options) => {
                            let n = options.len();
                            let cx = sw;
                            let cw = width as f32 - sw;
                            if field == "perifericos_color" {
                                let right = width as f32 - 24.0 * scale;
                                let left = right - BATTERY_SWATCH_WIDTH * scale;
                                if (left..right).contains(&px) {
                                    let index =
                                        ((px - left) / (BATTERY_SWATCH_STEP * scale)) as i32;
                                    set_cfg_int(&mut st.cfg, field, index);
                                    st.save();
                                }
                            } else if field == "isla_tema" {
                                if let Some(idx) = theme_tile_at(px, cx, cw, scale) {
                                    set_cfg_int(&mut st.cfg, field, theme_tile_value(idx));
                                    st.save();
                                }
                            } else if (2..=4).contains(&n)
                                && px >= cx + cw * 0.64
                                && px <= width as f32 - 14.0 * scale
                            {
                                if let Some(idx) = radio_hit(ry, rh, n, scale, py) {
                                    set_cfg_int(&mut st.cfg, field, idx as i32);
                                    st.save();
                                }
                            } else if !(2..=4).contains(&n) {
                                let cur = cfg_int(&st.cfg, field);
                                let next = if cur + 1 >= n as i32 { 0 } else { cur + 1 };
                                set_cfg_int(&mut st.cfg, field, next);
                                st.save();
                            }
                        }
                        Row::Text(_, field) => {
                            st.text_field = Some(field.clone());
                            st.text_buf = cfg_text(&st.cfg, field.as_str());
                            st.search_focus = false;
                            st.widget_focus = None;
                            st.dirty = true;
                        }
                        Row::Button(_, Act::OpenDataDir) => {
                            let d = st.data_dir.clone();
                            macdock_native::shell_execute_open(Path::new(&d));
                        }
                        Row::Button(_, Act::SetStartup(enabled)) => st.set_startup(enabled),
                        Row::Button(_, Act::OpenWindowsSettings) => {
                            macdock_native::shell_execute_open(Path::new("ms-settings:"));
                        }
                        Row::Button(_, action @ (Act::OpenAppVolume | Act::OpenPeripherals)) => {
                            st.pending_panel = Some(action);
                        }
                        Row::Button(_, Act::Power(code)) => {
                            let kind = power_kind(code);
                            if needs_confirm(kind) {
                                st.confirm = Some(kind);
                            } else {
                                st.pending_power = Some(kind);
                            }
                        }
                        #[cfg(feature = "herramientas-elevadas")]
                        Row::Button(_, Act::AdminRestart) => {
                            if st.admin_same {
                                st.confirm_admin = Some(!st.admin_elevated);
                            } else {
                                st.admin_notice = Some(
                                    macdock_installer::admin_restart::restart_note(
                                        st.admin_elevated,
                                        false,
                                    )
                                    .to_string(),
                                );
                            }
                        }
                        #[cfg(feature = "herramientas-elevadas")]
                        Row::Button(_, Act::RestoreShellIcons) => {
                            match shell_icons_precheck(&st.data_dir) {
                                Ok(true) => st.confirm_shell_icons = true,
                                Ok(false) => {
                                    st.admin_notice = Some(
                                        macdock_installer::shell_icon_recovery::MSG_NO_PENDING
                                            .to_string(),
                                    )
                                }
                                Err(e) => st.admin_notice = Some(e),
                            }
                        }
                        Row::Button(_, Act::HideCurrentApps) => {
                            st.hidden_rx = Some(crate::ui_worker::submit(|| {
                                macdock_native::audio_service::query_sessions()
                                    .into_iter()
                                    .filter(|s| s.pid != 0)
                                    .map(|s| {
                                        if s.exe_path.is_empty() {
                                            s.name
                                        } else {
                                            s.exe_path
                                        }
                                    })
                                    .collect()
                            }));
                        }
                        Row::Button(_, Act::ShowAllHiddenApps) => {
                            st.cfg.volumen_app_ocultas.clear();
                            st.save();
                            st.dirty = true;
                        }
                        Row::Button(_, Act::ResetAudio) => {
                            let defaults = Config::default();
                            st.cfg.volumen_app_dock = defaults.volumen_app_dock;
                            st.cfg.volumen_app_menu = defaults.volumen_app_menu;
                            st.cfg.volumen_app_centro = defaults.volumen_app_centro;
                            st.cfg.volumen_app_paso = defaults.volumen_app_paso;
                            st.cfg.volumen_app_osd = defaults.volumen_app_osd;
                            st.cfg.volumen_app_osd_seg = defaults.volumen_app_osd_seg;
                            st.cfg.volumen_app_agrupar = defaults.volumen_app_agrupar;
                            st.cfg.volumen_app_sistema = defaults.volumen_app_sistema;
                            st.cfg.volumen_app_ocultas = defaults.volumen_app_ocultas;
                            st.save();
                        }
                        Row::Button(_, Act::ResetGlass) => {
                            st.cfg.glass_surfaces = Default::default();
                            st.cfg.centro_perfil_vidrio = None;
                            st.cfg.lanzador_perfil_vidrio = None;
                            st.save();
                        }
                        Row::Button(_, Act::ResetWidgets) => st.reset_widgets(),
                        Row::Button(_, Act::ResetSection(index)) => {
                            st.reset_section(index);
                            st.save();
                        }
                        Row::Button(_, Act::ToggleDockAdvanced) => {
                            st.widget_focus = None;
                            st.toggle_dock_advanced(height, scale);
                        }
                        Row::Info(_) | Row::PlayerPreview | Row::GlassPreview(_) => {}
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                    st.scroll_wheel(d, width, height, scale);
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    // Escape cancela el diálogo de restaurar Windows.
                    if w == 0x1B && st.windows.confirm_restore.is_some() {
                        st.windows.confirm_restore = None;
                        return Some(0);
                    }
                    if w == 0x1B && st.admin_notice.is_some() {
                        st.admin_notice = None;
                        return Some(0);
                    }
                    if w == 0x1B && st.confirm_admin.is_some() {
                        st.confirm_admin = None;
                        return Some(0);
                    }
                    if w == 0x1B && st.confirm_shell_icons {
                        st.confirm_shell_icons = false;
                        return Some(0);
                    }
                    if let Some(field) = st.text_field.clone() {
                        match w {
                            0x08 => {
                                st.text_buf.pop();
                                st.dirty = true;
                            }
                            0x0D => {
                                let value = st.text_buf.clone();
                                set_cfg_text(&mut st.cfg, &field, &value);
                                st.text_field = None;
                                st.text_buf.clear();
                                st.save();
                            }
                            0x1B => {
                                st.text_field = None;
                                st.text_buf.clear();
                            }
                            _ => {}
                        }
                        return Some(0);
                    }
                    // Edición numérica de Windows y energía.
                    if !st.filtering()
                        && st.section == settings_windows::SECTION_INDEX
                        && st.windows.focus.is_some()
                    {
                        match w {
                            0x08 => st.windows.backspace(),
                            0x0D => st.windows.commit_edit(),
                            0x26 => st.windows.step_focused(1),
                            0x28 => st.windows.step_focused(-1),
                            0x1B => {
                                st.windows.focus = None;
                                st.windows.edit_text.clear();
                            }
                            _ => {}
                        }
                        return Some(0);
                    }
                    // Ctrl+F enfoca el buscador (Ajustes.cs:1898).
                    if w == 0x46 && macdock_native::win32::key_down(0x11) {
                        st.widget_focus = None;
                        st.search_focus = true;
                        return Some(0);
                    }
                    if st.widget_key(w, macdock_native::win32::key_down(0x10), height, scale) {
                        return Some(0);
                    }
                    if st.widget_focus.is_none()
                        && !st.search_focus
                        && st.confirm.is_none()
                        && st.confirm_admin.is_none()
                        && !st.confirm_shell_icons
                        && st.admin_notice.is_none()
                        && st.windows.confirm_restore.is_none()
                        && st.scroll_key(w, height, scale)
                    {
                        return Some(0);
                    }
                    if st.search_focus && w == 0x08 {
                        // VK_BACK
                        st.query.pop();
                        st.scroll = 0.0;
                        return Some(0);
                    }
                    if w == 0x1B {
                        // VK_ESCAPE: cancela confirmación, limpia
                        // la búsqueda o cierra (en ese orden).
                        if st.confirm.is_some() {
                            st.confirm = None;
                        } else if st.search_focus && !st.query.is_empty() {
                            st.query.clear();
                            st.scroll = 0.0;
                        } else {
                            st.closed = true;
                        }
                    }
                    Some(0)
                }
                WM_CHAR => {
                    if st.text_field.is_some() {
                        if let Some(c) = char::from_u32(w as u32) {
                            if !c.is_control() {
                                st.text_buf.push(c);
                                st.dirty = true;
                            }
                        }
                    } else if !st.filtering()
                        && st.section == settings_windows::SECTION_INDEX
                        && st.windows.focus.is_some()
                    {
                        if let Some(c) = char::from_u32(w as u32) {
                            if !c.is_control() {
                                st.windows.type_char(c);
                                st.dirty = true;
                            }
                        }
                    } else if st.search_focus {
                        if let Some(c) = char::from_u32(w as u32) {
                            if !c.is_control() {
                                st.query.push(c);
                                st.scroll = 0.0;
                                st.dirty = true;
                            }
                        }
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    window.show_no_activate();
    window.activate();
    draw_settings(&canvas, &state.borrow(), width, height, scale);
    state.borrow_mut().dirty = false;
    window.present(x, y, 255);
    #[cfg(feature = "test-harness")]
    if std::env::var_os("MACDOCK_TEST_SETTINGS_TEXT").is_some() {
        let send = |msg, w, l| macdock_native::win32::send_message(window.hwnd(), msg, w, l);
        let click_row = |y: f32| {
            let x = (SIDE_W * scale + 30.0) as u32;
            let point = (((y as u32) << 16) | x) as isize;
            send(WM_LBUTTONDOWN, 1, point);
            send(WM_LBUTTONUP, 0, point);
        };
        let enter_text = |text: &str| {
            for c in text.chars() {
                send(WM_CHAR, c as usize, 1);
            }
            send(WM_KEYDOWN, 0x0D, 1);
        };
        let row_y = {
            let mut st = state.borrow_mut();
            st.query = "Ciudad del clima".into();
            let display = st.display_rows();
            layout_rows(&display, 0.0, height, scale)
                .into_iter()
                .find(|(_, row, _, _)| matches!(row, Row::Text(_, field) if field == "isla_ciudad"))
                .map(|(_, _, y, h)| y + h / 2.0)
        };
        let mut ok = false;
        if let Some(row_y) = row_y {
            click_row(row_y);
            enter_text("Madrid");
            let st = state.borrow();
            ok = st.cfg.isla_ciudad == "Madrid" && st.text_field.is_none();
        }
        let alias_y = {
            let mut st = state.borrow_mut();
            let Some(index) = st
                .sections
                .iter()
                .position(|(name, _)| name == "Periféricos")
            else {
                return 1;
            };
            st.section = index;
            st.scroll = 0.0;
            st.query.clear();
            let display = st.display_rows();
            layout_rows(&display, 0.0, height, scale)
                .into_iter()
                .find(|(_, row, _, _)| {
                    matches!(row, Row::Text(_, field) if field == "battery_alias:mouse-1")
                })
                .map(|(_, _, y, h)| y + h / 2.0)
        };
        if let Some(alias_y) = alias_y {
            click_row(alias_y);
            let old_len = state
                .borrow()
                .cfg
                .battery_name("mouse-1")
                .unwrap_or_default()
                .chars()
                .count();
            for _ in 0..old_len {
                send(WM_KEYDOWN, 0x08, 1);
            }
            enter_text("Nuevo");
            ok &= state.borrow().cfg.battery_name("mouse-1") == Some("Nuevo");
            let hide_y = {
                let st = state.borrow();
                let display = st.display_rows();
                layout_rows(&display, 0.0, height, scale)
                    .into_iter()
                    .find(|(_, row, _, _)| toggle_field(row) == Some("battery_hidden:mouse-1"))
                    .map(|(_, _, y, h)| y + h / 2.0)
            };
            if let Some(hide_y) = hide_y {
                click_row(hide_y);
                ok &= state.borrow().cfg.battery_hidden("mouse-1");
            } else {
                ok = false;
            }
        } else {
            ok = false;
        }
        let line = format!(
            "SETTINGS_TEXT ok={} ciudad={:?} alias={:?}",
            ok,
            state.borrow().cfg.isla_ciudad,
            state.borrow().cfg.battery_name("mouse-1")
        );
        let _ = std::fs::write(Path::new(data_dir).join("settings-text.txt"), &line);
        crate::out(&line);
        window.destroy();
        return i32::from(!ok);
    }
    #[cfg(feature = "test-harness")]
    let mut settings_probe = std::env::var_os("MACDOCK_TEST_SETTINGS_ISLAND")
        .is_some()
        .then_some(0_u32);
    #[cfg(feature = "test-harness")]
    let mut max_round = std::time::Duration::ZERO;
    loop {
        #[cfg(feature = "test-harness")]
        let probe_start = settings_probe.map(|_| std::time::Instant::now());
        #[cfg(feature = "test-harness")]
        if let Some(round) = settings_probe.as_mut() {
            if *round == 300 {
                let report = format!(
                    "rondas={round}\nreentradas_simuladas={round}\nlatencia_max_us={}\n",
                    max_round.as_micros()
                );
                let written =
                    std::fs::write(Path::new(data_dir).join("ajustes-isla.txt"), report).is_ok();
                window.destroy();
                return i32::from(!written || max_round > std::time::Duration::from_millis(200));
            }
            let mut st = state.borrow_mut();
            if macdock_native::win32::send_message(window.hwnd(), PROBE_REENTRY, 0, 0) != 1 {
                break;
            }
            let enabled = *round % 2 == 0;
            for field in [
                "isla_media",
                "musica_visualizador",
                "quick_look_explorer",
                "lanzador_tecla_win",
                "spotlight_key",
                "hide_taskbar",
                "volume_hud",
                "desktop_menu",
            ] {
                set_cfg_bool(&mut st.cfg, field, enabled);
            }
            set_cfg_bool(&mut st.cfg, "isla", *round % 3 != 2);
            set_cfg_int(&mut st.cfg, "isla_escala", if enabled { 3 } else { 2 });
            set_cfg_int(&mut st.cfg, "isla_ojos", if enabled { 2 } else { 1 });
            set_cfg_int(&mut st.cfg, "lanzador_atajo", i32::from(enabled));
            set_cfg_int(&mut st.cfg, "vidrio.dock.modo", if enabled { 3 } else { 1 });
            set_cfg_bool(&mut st.cfg, "widget.reloj.enabled", enabled);
            st.dirty = true;
            *round += 1;
        }
        let found = state
            .borrow()
            .hidden_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some(names) = found {
            let mut st = state.borrow_mut();
            st.hidden_rx = None;
            for name in names {
                if !st
                    .cfg
                    .volumen_app_ocultas
                    .iter()
                    .any(|hidden| hidden.eq_ignore_ascii_case(&name))
                {
                    st.cfg.volumen_app_ocultas.push(name);
                }
            }
            st.save();
            st.dirty = true;
        }
        let (changed, reset_layout) = {
            let mut st = state.borrow_mut();
            let changed = st.cfg != applied;
            if changed {
                applied = st.cfg.clone();
            }
            let reset = std::mem::take(&mut st.reset_widget_layout).then(|| st.data_dir.clone());
            (changed, reset)
        };
        if changed {
            apply_config(&applied);
        }
        if let Some(dir) = reset_layout {
            crate::widgets::reset_layout(&dir);
        }
        let panel = state.borrow_mut().pending_panel.take();
        if let Some(panel) = panel {
            let light = state.borrow().light;
            let cfg = state.borrow().cfg.clone();
            let anchor = macdock_native::Rect {
                left: x + width / 2,
                top: y + height / 2,
                right: x + width / 2 + 8,
                bottom: y + height / 2 + 8,
            };
            let owner_closed = || state.borrow().closed || other_open();
            let take_reopen = || {
                let mut st = state.borrow_mut();
                if st.pending_panel == Some(panel) {
                    st.pending_panel = None;
                    true
                } else {
                    false
                }
            };
            match panel {
                Act::OpenAppVolume => {
                    crate::volume_popup::run_volume_window(
                        anchor,
                        light,
                        &cfg,
                        &owner_closed,
                        &take_reopen,
                    );
                }
                Act::OpenPeripherals => {
                    crate::battery_popup::run_peripherals_window(
                        &[],
                        scale,
                        light,
                        (anchor.left, anchor.top),
                        &cfg,
                        &owner_closed,
                        &take_reopen,
                    );
                }
                _ => {}
            }
            if !owner_closed() {
                window.activate();
            }
        }
        let pending_power = state.borrow_mut().pending_power.take();
        if let Some(kind) = pending_power {
            let code = match kind {
                PowerKind::Lock => 0,
                PowerKind::Suspend => 1,
                PowerKind::Restart => 2,
                PowerKind::Shutdown => 3,
                PowerKind::Logoff => 4,
            };
            macdock_native::win32::power_perform(code);
            // Tras bloquear/suspender la ventana sigue ahí al volver.
        }
        {
            let need_load = {
                let st = state.borrow();
                !st.filtering()
                    && st.section == settings_windows::SECTION_INDEX
                    && !st.windows.loaded
            };
            if need_load {
                state.borrow_mut().windows.refresh();
                state.borrow_mut().dirty = true;
            }
        }
        // Otra ventana pidió paso (P4): cerrar Ajustes y ceder el
        // bucle al Dock, que abre la ventana esperada.
        if other_open() {
            break;
        }
        {
            let st = state.borrow();
            if st.closed {
                break;
            }
            if st.dirty {
                drop(st);
                state.borrow_mut().dirty = false;
                draw_settings(&canvas, &state.borrow(), width, height, scale);
                window.present(x, y, 255);
            }
        }
        #[cfg(feature = "test-harness")]
        if let Some(started) = probe_start {
            if !crate::modal_loop::pump(0) {
                break;
            }
            max_round = max_round.max(started.elapsed());
            if let Some(round) = settings_probe.filter(|round| round % 10 == 0) {
                let beat = format!(
                    "rondas={round}\nlatencia_max_us={}\n",
                    max_round.as_micros()
                );
                if std::fs::write(Path::new(data_dir).join("ajustes-isla-latido.txt"), beat)
                    .is_err()
                {
                    break;
                }
            }
            continue;
        }
        if !crate::modal_loop::pump(250) {
            break;
        }
    }
    window.destroy();
    #[cfg(feature = "test-harness")]
    if settings_probe.is_some() {
        return 1;
    }
    let code = state.borrow().exit_code;
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_animation_controls_round_trip_to_ini() {
        let effects = [
            "anim_abrir_scale",
            "anim_min_genie",
            "anim_cerrar_scale",
            "anim_launch_bounce",
        ];
        for mut cfg in [Config::default(), Config::parse("IconSize=48\n")] {
            assert!(!cfg.anim_apertura);
            assert!(!cfg_bool(&cfg, "anim_ventanas"));
            assert!(effects.iter().all(|field| !cfg_bool(&cfg, field)));

            set_cfg_bool(&mut cfg, "anim_ventanas", true);
            assert!(effects.iter().all(|field| !cfg_bool(&cfg, field)));
            for field in effects {
                set_cfg_bool(&mut cfg, field, true);
            }
            set_cfg_bool(&mut cfg, "anim_ventanas", false);
            assert!(effects.iter().all(|field| cfg_bool(&cfg, field)));
            assert!(effects
                .iter()
                .all(|field| cfg_bool(&Config::parse(&cfg.to_ini_text()), field)));
            for field in effects {
                set_cfg_bool(&mut cfg, field, false);
            }
            set_cfg_int(&mut cfg, "anim_genie_vel", 3);
            let saved = Config::parse(&cfg.to_ini_text());
            assert!(!cfg_bool(&saved, "anim_ventanas"));
            assert!(effects.iter().all(|field| !cfg_bool(&saved, field)));
            assert_eq!(cfg_int(&saved, "anim_genie_vel"), 3);
        }
    }

    #[test]
    fn both_profile_selectors_edit_the_same_setting() {
        use macdock_core::glass::{GlassMode, Surface};
        let mut cfg = Config::parse("CentroPerfilVidrio=2\nLanzadorPerfilVidrio=2\n");
        for (surface, legacy, current) in [
            (
                Surface::Center,
                "centro_perfil_vidrio",
                "vidrio.centro.modo",
            ),
            (
                Surface::Launcher,
                "lanzador_perfil_vidrio",
                "vidrio.lanzador.modo",
            ),
        ] {
            assert_eq!(cfg_int(&cfg, current), 2);
            set_cfg_int(&mut cfg, current, 3);
            assert_eq!(cfg_int(&cfg, legacy), 3);
            set_cfg_int(&mut cfg, legacy, 1);
            assert_eq!(cfg_int(&cfg, current), 1);
            let saved = Config::parse(&cfg.to_ini_text());
            assert_eq!(
                crate::glass_engine::mode(&saved, surface),
                GlassMode::Static
            );
            set_cfg_int(&mut cfg, legacy, 0);
            assert_eq!(cfg_int(&cfg, current), 0);
        }
    }

    fn test_state() -> SettingsState {
        SettingsState {
            hidden_rx: None,
            reset_widget_layout: false,
            widget_focus: None,
            text_field: None,
            text_buf: String::new(),
            cfg: Config::default(),
            sections: sections(&std::env::temp_dir().to_string_lossy()),
            sidebar_icons: SidebarIcons::default(),
            section: 0,
            dock_advanced: false,
            scroll: 0.0,
            drag_start: 0.0,
            drag_offset: 0.0,
            dragging_scroll: false,
            light: true,
            data_dir: String::new(),
            closed: false,
            dirty: false,
            confirm: None,
            pending_power: None,
            pending_panel: None,
            query: String::new(),
            search_focus: false,
            #[cfg(feature = "herramientas-elevadas")]
            admin_elevated: false,
            #[cfg(feature = "herramientas-elevadas")]
            admin_same: true,
            confirm_admin: None,
            confirm_shell_icons: false,
            admin_notice: None,
            exit_code: 0,
            windows: WindowsUi::new(&std::env::temp_dir().to_string_lossy()),
        }
    }

    #[test]
    fn sidebar_sections_have_embedded_badges_within_budget() {
        use crate::settings_icons::{badge_index, BADGES};

        let st = test_state();
        assert_eq!(st.sections.len(), BADGES.len() + 1);
        assert!(st.sections.iter().any(|(name, _)| name == "Sistema"));
        assert_eq!(badge_index("Sistema"), badge_index("Windows y energía"));
        for ((name, _), (label, pngs)) in st
            .sections
            .iter()
            .filter(|(name, _)| name != "Sistema")
            .zip(BADGES)
        {
            assert_eq!(name, label);
            for (png, size) in pngs.into_iter().zip([18_u32, 36]) {
                assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
                assert_eq!(&png[16..20], &size.to_be_bytes());
                assert_eq!(&png[20..24], &size.to_be_bytes());
            }
        }
        let bytes: usize = BADGES
            .iter()
            .flat_map(|(_, pngs)| pngs)
            .map(|png| png.len())
            .sum();
        assert!(bytes <= 32 * 1024, "{bytes} bytes");
    }

    #[test]
    fn matches_ignores_case_and_accents() {
        assert!(settings_matches("Tamaño de iconos", "tamano"));
        assert!(settings_matches("Configuración", "CONFIGURACION"));
        assert!(!settings_matches("Barra superior", "isla"));
        assert!(settings_matches("Isla dinámica", ""));
    }

    #[test]
    fn filtering_sections_and_results() {
        let mut st = test_state();
        st.query = "isla".into();
        let visible = st.visible_sections();
        assert!(visible.iter().any(|&i| st.sections[i].0 == "Isla dinámica"));
        assert!(!visible.iter().any(|&i| st.sections[i].0 == "General"));
        let rows = st.display_rows();
        assert!(rows
            .iter()
            .all(|(si, row)| settings_matches(&st.sections[*si].0, "isla")
                || settings_matches(row_label_of(row), "isla")));
        assert_eq!(
            rows.iter()
                .filter(|(_, r)| matches!(r, Row::Toggle(_, "isla")))
                .count(),
            1
        );
        assert!(rows
            .iter()
            .any(|(_, r)| row_label_of(r) == "Música en la Isla"));
        // Por sección: "animaciones" trae todas sus filas.
        st.query = "animaciones".into();
        let rows = st.display_rows();
        assert!(!rows.is_empty());
        assert!(rows.iter().any(|(si, _)| *si == 4));
        // Sin coincidencias: sin secciones ni filas.
        st.query = "zzzsincoincidencias".into();
        assert!(st.visible_sections().is_empty());
        assert!(st.display_rows().is_empty());
    }

    #[test]
    fn each_editable_key_has_one_location_and_a_searchable_label() {
        let mut st = test_state();
        let mut fields = std::collections::HashSet::new();
        for (section, (_, rows)) in st.sections.clone().into_iter().enumerate() {
            for row in rows {
                let field = match &row {
                    Row::Toggle(_, field)
                    | Row::Slider(_, field, ..)
                    | Row::Choice(_, field, _) => *field,
                    Row::Text(_, field) => field.as_str(),
                    _ => continue,
                };
                assert!(fields.insert(field.to_owned()), "clave repetida: {field}");
                st.query = row_label_of(&row).to_owned();
                assert!(
                    st.display_rows().contains(&(section, row.clone())),
                    "clave no localizable: {field}"
                );
            }
        }
    }

    #[test]
    fn text_fields_edit_city_and_peripheral_aliases() {
        let mut cfg = Config::default();
        set_cfg_text(&mut cfg, "isla_ciudad", "  Madrid  ");
        assert_eq!(cfg.isla_ciudad, "Madrid");
        assert_eq!(cfg_text(&cfg, "isla_ciudad"), "Madrid");
        set_cfg_text(&mut cfg, "battery_alias:mouse-1", "Ratón");
        assert_eq!(cfg.battery_name("MOUSE-1"), Some("Ratón"));
        assert_eq!(cfg_text(&cfg, "battery_alias:mouse-1"), "Ratón");
        set_cfg_bool(&mut cfg, "battery_hidden:mouse-1", true);
        assert!(cfg.battery_hidden("mouse-1"));
        set_cfg_bool(&mut cfg, "battery_hidden:mouse-1", false);
        assert!(!cfg.battery_hidden("mouse-1"));
        let sections = sections(&std::env::temp_dir().to_string_lossy());
        assert!(sections.iter().any(|(name, rows)| {
            name == "Isla dinámica"
                && rows.iter().any(|row| {
                    matches!(row, Row::Text(label, field) if label == "Ciudad del clima" && field == "isla_ciudad")
                })
        }));
    }

    #[test]
    fn widgets_are_searchable_and_keyboard_reachable() {
        let mut st = test_state();
        st.data_dir = std::env::temp_dir()
            .join("opencode")
            .join(format!("widgets-ajustes-{}", std::process::id()))
            .to_string_lossy()
            .into_owned();
        st.query = "cristal del reloj".into();
        st.search_focus = true;
        let rows = st.display_rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(row_label_of(&rows[0].1), "Cristal del reloj");
        assert!(st.widget_key(9, false, 600, 1.0));
        assert_eq!(st.widget_focus, Some(0));
        assert!(!st.search_focus);
        assert!(st.widget_key(0x1B, false, 600, 1.0));
        assert_eq!(st.widget_focus, None);
        set_cfg_int(&mut st.cfg, "widget.reloj.glass", 2);
        set_cfg_bool(&mut st.cfg, "widget.calendario.enabled", true);
        assert_eq!(cfg_int(&st.cfg, "widget.reloj.glass"), 2);
        assert!(cfg_bool(&st.cfg, "widget.calendario.enabled"));
        assert!(!cfg_bool(&st.cfg, "widget.reloj.enabled"));
        st.query = "ubicacion".into();
        assert!(st
            .display_rows()
            .iter()
            .any(|(_, row)| row_label_of(row) == "Ubicación"));
        assert!(st.widget_key(9, false, 600, 1.0));
        assert!(st.widget_key(0x27, false, 600, 1.0));
        assert!(Config::parse(&st.cfg.to_ini_text()).widgets_above);
        st.reset_widgets();
        assert!(!st.cfg.widgets_above);
    }

    #[test]
    fn resetting_dock_restores_its_options_without_changing_other_sections() {
        let mut st = test_state();
        st.cfg.icon_size = 90;
        st.cfg.magnify = false;
        st.cfg.isla = false;
        let dock = st
            .sections
            .iter()
            .position(|(name, _)| name == "Dock")
            .unwrap();
        st.reset_section(dock);
        assert_eq!(st.cfg.icon_size, Config::default().icon_size);
        assert_eq!(st.cfg.magnify, Config::default().magnify);
        assert!(!st.cfg.isla);
    }

    #[test]
    fn player_options_are_searchable_and_reset_with_the_player() {
        let mut st = test_state();
        st.data_dir = std::env::temp_dir()
            .join("opencode")
            .join(format!("reproductor-ajustes-{}", std::process::id()))
            .to_string_lossy()
            .into_owned();
        st.query = "tamano del reproductor".into();
        let rows = st.display_rows();
        assert_eq!(rows.len(), 1);
        let (section, row) = &rows[0];
        assert!(matches!(row, Row::Choice(_, "musica_tamano", _)));
        st.cfg.musica_ventana = true;
        st.cfg.musica_tamano = 2;
        st.cfg.musica_visualizador = false;
        st.reset_widgets();
        assert_eq!(st.cfg.musica_tamano, 2);
        assert!(st.cfg.musica_ventana);
        st.reset_section(*section);
        assert_eq!(st.cfg.musica_tamano, 1);
        assert!(!st.cfg.musica_ventana);
        assert!(st.cfg.musica_visualizador);
    }

    #[test]
    fn dock_advanced_is_collapsed_searchable_and_keyboard_operable() {
        let mut st = test_state();
        st.section = st
            .sections
            .iter()
            .position(|(name, _)| name == "Dock")
            .unwrap();
        st.cfg.magnify = false;
        let display = st.display_rows();
        assert!(!display.iter().any(|(_, row)| matches!(
            row,
            Row::Slider(_, "magnification", ..) | Row::Toggle(_, "reserve_space")
        )));
        st.query = "reservar espacio".into();
        assert!(st
            .display_rows()
            .iter()
            .any(|(_, row)| matches!(row, Row::Toggle(_, "reserve_space"))));
        st.query.clear();
        assert!(st.widget_key(9, true, 600, 1.0));
        assert!(matches!(
            st.display_rows()[st.widget_focus.unwrap()].1,
            Row::Button(_, Act::ToggleDockAdvanced)
        ));
        assert!(st.widget_key(13, false, 600, 1.0));
        assert!(st.dock_advanced);
        assert!(st.widget_key(9, false, 600, 1.0));
        assert!(matches!(
            st.display_rows()[st.widget_focus.unwrap()].1,
            Row::Toggle(_, "reserve_space")
        ));
        st.cfg.magnify = true;
        assert!(st
            .display_rows()
            .iter()
            .any(|(_, row)| matches!(row, Row::Slider(_, "magnification", ..))));
    }

    #[test]
    fn choice_rows_render_as_vertical_radios() {
        let c4 = Row::Choice(
            "Vista",
            "finder_default_view",
            &["Iconos", "Lista", "Columnas", "Galería"],
        );
        let c3 = Row::Choice("Atajo", "lanzador_atajo", &["A", "B", "C"]);
        let t = Row::Toggle("Barra", "menu_bar");
        assert_eq!(row_height(&t, 1.0), 38.0);
        assert_eq!(row_height(&c4, 1.0), 114.0);
        assert_eq!(row_height(&c3, 1.0), 88.0);
        assert_eq!(row_height(&c4, 1.25), 142.5);
        let display = vec![(0, t.clone()), (0, c4), (0, t)];
        assert_eq!(max_scroll_for(&display, 600, 1.0), 0.0);
        let layout = layout_rows(&display, 0.0, 600, 1.0);
        assert_eq!(layout.len(), 3);
        assert_eq!((layout[0].2, layout[0].3), (56.0, 38.0));
        assert_eq!((layout[1].2, layout[1].3), (94.0, 114.0));
        assert_eq!((layout[2].2, layout[2].3), (208.0, 38.0));
        // Radios de 26·s centradas en la fila de 114: 5 de margen.
        assert_eq!(radio_hit(94.0, 114.0, 4, 1.0, 99.0), Some(0));
        assert_eq!(radio_hit(94.0, 114.0, 4, 1.0, 124.9), Some(0));
        assert_eq!(radio_hit(94.0, 114.0, 4, 1.0, 125.0), Some(1));
        assert_eq!(radio_hit(94.0, 114.0, 4, 1.0, 202.9), Some(3));
        assert_eq!(radio_hit(94.0, 114.0, 4, 1.0, 203.0), None);
        assert_eq!(radio_hit(94.0, 114.0, 4, 1.0, 98.0), None);
        // 20 filas de 38 en 600: caben 13,88 y el tope es 232 px.
        let many: Vec<(usize, Row)> = (0..20)
            .map(|i| (0, Row::Toggle("x", if i == 0 { "a" } else { "b" })))
            .collect();
        assert_eq!(max_scroll_for(&many, 600, 1.0), 232.0);
        let scrolled = layout_rows(&many, 232.0, 600, 1.0);
        assert_eq!(scrolled.first().unwrap().0, 6);
        let last = scrolled.last().unwrap();
        assert!(last.2 + last.3 <= 600.0);
        // Tema de la isla: fila de 116·s con tres baldosas y el mapeo
        // del juez (0 Oscuro, 1 Claro, 2 Automático).
        let tema = Row::Choice(
            "Tema de la isla",
            "isla_tema",
            &["Claro", "Oscuro", "Automático"],
        );
        assert_eq!(row_height(&tema, 1.0), 116.0);
        assert_eq!(row_height(&tema, 1.25), 145.0);
        assert_eq!(theme_tile_index(0), 1);
        assert_eq!(theme_tile_index(1), 0);
        assert_eq!(theme_tile_index(2), 2);
        for v in 0..3 {
            assert_eq!(theme_tile_value(theme_tile_index(v)), v);
        }
        assert_eq!(theme_tile_at(228.0, 210.0, 670.0, 1.0), Some(0));
        assert_eq!(theme_tile_at(500.0, 210.0, 670.0, 1.0), Some(1));
        assert_eq!(theme_tile_at(700.0, 210.0, 670.0, 1.0), Some(2));
        assert_eq!(theme_tile_at(227.0, 210.0, 670.0, 1.0), None);
        assert_eq!(theme_tile_at(862.1, 210.0, 670.0, 1.0), None);
    }

    #[test]
    fn centro_estilo_option_reads_writes_clamps_and_resets() {
        let mut st = test_state();
        let idx = st
            .sections
            .iter()
            .position(|(name, _)| name == "Centro de Control")
            .unwrap();
        assert!(st.sections[idx].1.iter().any(|row| matches!(
            row,
            Row::Choice("Estilo", "centro_estilo", opts)
                if opts == &["Clásico", "Cápsulas"]
        )));
        assert_eq!(cfg_int(&st.cfg, "centro_estilo"), 0);
        set_cfg_int(&mut st.cfg, "centro_estilo", 7);
        assert_eq!(cfg_int(&st.cfg, "centro_estilo"), 1);
        set_cfg_int(&mut st.cfg, "centro_estilo", -3);
        assert_eq!(cfg_int(&st.cfg, "centro_estilo"), 0);
        set_cfg_int(&mut st.cfg, "centro_estilo", 1);
        st.cfg.icon_size = 90;
        st.reset_section(idx);
        assert_eq!(cfg_int(&st.cfg, "centro_estilo"), 0);
        assert_eq!(st.cfg.icon_size, 90);
    }

    #[test]
    fn every_section_scrolls_at_all_dpi_scales() {
        let mut st = test_state();
        for scale in [1.0f32, 1.25, 1.5] {
            let width = (880.0 * scale) as i32;
            let height = (600.0 * scale) as i32;
            for section in 0..st.sections.len() {
                st.section = section;
                st.query.clear();
                st.widget_focus = None;
                st.scroll = 0.0;
                st.dragging_scroll = false;
                let max = st.row_max_scroll(height, scale);
                st.scroll_wheel(120, width, height, scale);
                assert_eq!(st.scroll, 0.0, "rueda arriba {}", st.sections[section].0);
                let (_, ty, _, th) = match scroll_thumb(0.0, max, width, height, scale) {
                    Some(t) => t,
                    None => {
                        assert_eq!(max, 0.0);
                        st.scroll_wheel(-120, width, height, scale);
                        assert_eq!(st.scroll, 0.0);
                        assert_eq!(
                            st.scroll_mouse_down(
                                width as f32 - 2.0,
                                height as f32 - 2.0,
                                width,
                                height,
                                scale
                            ),
                            None
                        );
                        if section == settings_windows::SECTION_INDEX {
                            assert!(!st.scroll_key(0x28, height, scale));
                            assert_eq!(st.scroll, 0.0);
                            continue;
                        }
                        assert!(st.scroll_key(0x28, height, scale));
                        assert_eq!(st.scroll, 0.0);
                        continue;
                    }
                };
                st.scroll_wheel(-120, width, height, scale);
                assert!(st.scroll > 0.0, "rueda abajo {}", st.sections[section].0);
                assert!(st.scroll <= max);
                let before = st.scroll;
                st.scroll_wheel(120, width, height, scale);
                assert!(st.scroll < before);
                assert!(st.scroll >= 0.0);
                st.scroll = 0.0;
                st.drag_start = 0.0;
                st.drag_offset = 0.0;
                st.dragging_scroll = false;
                assert_eq!(
                    st.scroll_mouse_down(width as f32 - 2.0, ty + th / 2.0, width, height, scale),
                    Some(true)
                );
                st.scroll_mouse_move(ty + th / 2.0 + 20.0 * scale, width, height, scale);
                assert!(st.scroll > 0.0, "arrastre {}", st.sections[section].0);
                st.dragging_scroll = false;
                st.scroll = 0.0;
                assert_eq!(
                    st.scroll_mouse_down(width as f32 - 2.0, ty + th + 2.0, width, height, scale),
                    Some(false)
                );
                assert!(st.scroll > 0.0, "pista {}", st.sections[section].0);
                st.scroll = 0.0;
                assert!(st.scroll_key(0x28, height, scale));
                assert!(st.scroll > 0.0, "flecha {}", st.sections[section].0);
                assert!(st.scroll_key(0x22, height, scale));
                let paged = st.scroll;
                assert!(paged >= ROW_H * scale || paged == max);
                assert!(st.scroll_key(0x23, height, scale));
                assert_eq!(st.scroll, max);
                assert!(st.scroll_key(0x21, height, scale));
                assert!(st.scroll < max);
                assert!(st.scroll_key(0x24, height, scale));
                assert_eq!(st.scroll, 0.0);
            }
        }
    }

    #[test]
    fn battery_palette_is_searchable_and_resets_in_peripherals() {
        let mut st = test_state();
        let section = st
            .sections
            .iter()
            .position(|(name, _)| name == "Periféricos")
            .unwrap();
        assert!(!st.sections[0]
            .1
            .iter()
            .any(|row| row_label_of(row) == "Color de la batería"));
        st.query = "Color de la batería".into();
        let results = st.display_rows();
        assert!(results.iter().any(|(index, row)| {
            *index == section
                && matches!(row, Row::Choice(_, "perifericos_color", options)
                    if options.len() == 1 + macdock_battery::PALETTE.len())
        }));
        st.cfg.perifericos_color = 8;
        st.reset_section(section);
        assert_eq!(
            st.cfg.perifericos_color,
            Config::default().perifericos_color
        );
        st.section = 0;
        st.query.clear();
        for scale in [1.0, 1.25, 1.5] {
            let rows = layout_rows(&st.display_rows(), 0.0, (600.0 * scale) as i32, scale);
            let (_, row, y, h) = &rows[0];
            assert!(matches!(
                row,
                Row::Button("Restablecer", Act::ResetSection(0))
            ));
            assert!(y + (h - 28.0 * scale) / 2.0 >= TOP * scale);
        }
    }

    #[test]
    fn hidden_apps_are_listed_individually_even_without_sound() {
        let dir = std::env::temp_dir().join(format!("macdock-hidden-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("config.ini"), "VolumenAppOcultas=C:\\Vieja.exe\n").unwrap();
        let list = sections(&dir.to_string_lossy());
        let (_, rows) = list
            .iter()
            .find(|(name, _)| name == "Volumen por aplicación")
            .unwrap();
        let row = rows
            .iter()
            .find(|row| row_label_of(row).contains("Vieja"))
            .expect("fila individual para app oculta sin sonido");
        let field = toggle_field(row).unwrap();
        assert!(row_label_of(row).starts_with("Ocultar"));
        let mut cfg = Config {
            volumen_app_ocultas: vec!["C:\\Vieja.exe".into()],
            ..Config::default()
        };
        assert!(cfg_bool(&cfg, field));
        set_hidden_app(&mut cfg, "C:\\Vieja.exe", false);
        assert!(!cfg_bool(&cfg, field));
        set_hidden_app(&mut cfg, "C:\\Vieja.exe", true);
        assert!(cfg_bool(&cfg, field));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn all_controls_are_wired_and_no_numeric_slider_for_choices() {
        let dir = std::env::temp_dir()
            .join("opencode")
            .join(format!("ajustes-auditoria-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let list = sections(&dir.to_string_lossy());
        let numeric_sliders = [
            "icon_size",
            "magnification",
            "light_from_h",
            "dark_from_h",
            "isla_aviso_seg",
            "isla_separacion",
            "isla_auto_contraer_seg",
            "isla_expandir_hover_ms",
            "isla_dx",
            "isla_dy",
            "volumen_app_paso",
            "volumen_app_osd_seg",
            "musica_opacidad",
            "musica_radio",
        ];
        let numeric = |field: &str| -> bool {
            numeric_sliders.contains(&field)
                || (field.starts_with("vidrio.")
                    && (field.ends_with(".intensidad")
                        || field.ends_with(".contraste")
                        || field.ends_with(".reflejo")))
                || (field.starts_with("widget.") && field.ends_with(".opacity"))
        };
        let mut cfg = Config::default();
        let mut persistence_failures = Vec::new();
        for (name, rows) in &list {
            for row in rows {
                match row {
                    Row::Toggle(..) | Row::ToggleOwned(..) => {
                        let field = toggle_field(row).unwrap();
                        let before = cfg_bool(&cfg, field);
                        let set = |cfg: &mut Config, value| {
                            if let Some(key) = field.strip_prefix("hidden:") {
                                set_hidden_app(cfg, key, value);
                            } else {
                                set_cfg_bool(cfg, field, value);
                            }
                        };
                        set(&mut cfg, !before);
                        assert_eq!(
                            cfg_bool(&cfg, field),
                            !before,
                            "interruptor sin efecto {name}/{field}"
                        );
                        if cfg_bool(&Config::parse(&cfg.to_ini_text()), field) == before {
                            persistence_failures.push(format!("{name}/{field}"));
                        }
                        set(&mut cfg, before);
                    }
                    Row::Slider(label, field, min, max) => {
                        assert!(
                            numeric(field),
                            "deslizador no numérico en {name}: {label} ({field})"
                        );
                        let before = cfg_f32(&cfg, field);
                        let target = if (before - min).abs() > (max - before).abs() {
                            *min
                        } else {
                            *max
                        };
                        set_cfg_f32(&mut cfg, field, target);
                        assert!(
                            (cfg_f32(&cfg, field) - target).abs() <= 0.01,
                            "deslizador sin efecto {name}/{field}"
                        );
                        let saved = cfg_f32(&Config::parse(&cfg.to_ini_text()), field);
                        if (saved - target).abs() > 0.01 {
                            persistence_failures
                                .push(format!("{name}/{field}: {target} → {saved}"));
                        }
                        set_cfg_f32(&mut cfg, field, before);
                    }
                    Row::Choice(label, field, options) => {
                        assert!(
                            !numeric(field),
                            "elección como deslizador en {name}: {label}"
                        );
                        assert!(options.len() >= 2, "elección sin opciones {name}: {label}");
                        let before = cfg_int(&cfg, field);
                        let next = (before + 1).rem_euclid(options.len() as i32);
                        set_cfg_int(&mut cfg, field, next);
                        assert_eq!(
                            cfg_int(&cfg, field),
                            next,
                            "elección sin efecto {name}/{field}"
                        );
                        let saved = cfg_int(&Config::parse(&cfg.to_ini_text()), field);
                        if saved != next {
                            persistence_failures.push(format!("{name}/{field}: {next} → {saved}"));
                        }
                        set_cfg_int(&mut cfg, field, before);
                    }
                    Row::Text(_, field) => {
                        let before = cfg_text(&cfg, field);
                        let value = if field.starts_with("juegos_") {
                            "Prueba.exe"
                        } else if before == "Valladolid" {
                            "Sevilla"
                        } else {
                            "Valladolid"
                        };
                        set_cfg_text(&mut cfg, field, value);
                        let saved = cfg_text(&Config::parse(&cfg.to_ini_text()), field);
                        if saved != value {
                            persistence_failures.push(format!("{name}/{field}: {value} → {saved}"));
                        }
                        set_cfg_text(&mut cfg, field, &before);
                    }
                    Row::Button(..) | Row::Info(_) | Row::PlayerPreview | Row::GlassPreview(_) => {}
                }
            }
        }
        let general = &list.iter().find(|(name, _)| name == "General").unwrap().1;
        assert!(!general
            .iter()
            .any(|row| matches!(row, Row::Toggle(_, "menu_bar"))));
        assert!(!general
            .iter()
            .any(|row| matches!(row, Row::Toggle(_, "perifericos_dock"))));
        let dock = &list.iter().find(|(name, _)| name == "Dock").unwrap().1;
        assert!(dock
            .iter()
            .any(|row| matches!(row, Row::Slider("Tamaño de iconos", "icon_size", _, _))));
        assert!(dock
            .iter()
            .any(|row| matches!(row, Row::Toggle(_, "perifericos_dock"))));
        let periph = &list
            .iter()
            .find(|(name, _)| name == "Periféricos")
            .unwrap()
            .1;
        assert!(!periph
            .iter()
            .any(|row| matches!(row, Row::Toggle(_, "perifericos_dock"))));
        assert!(periph
            .iter()
            .any(|row| matches!(row, Row::Choice(_, "perifericos_color", _))));
        assert!(periph
            .iter()
            .any(|row| matches!(row, Row::Button("Restablecer", Act::ResetSection(_)))));
        let mut st = test_state();
        st.data_dir = dir.to_string_lossy().into_owned();
        st.query = "Retardo de expansión".into();
        assert!(st.widget_key(9, false, 600, 1.0));
        let before = st.cfg.isla_expandir_hover_ms;
        assert!(st.widget_key(0x27, false, 600, 1.0));
        assert_eq!(st.cfg.isla_expandir_hover_ms, before + 50);
        assert!(st.widget_key(0x25, false, 600, 1.0));
        assert_eq!(st.cfg.isla_expandir_hover_ms, before);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(persistence_failures.is_empty(), "{persistence_failures:#?}");
    }

    #[test]
    fn every_section_renders_with_scroll_at_all_dpi_and_themes() {
        let mut st = test_state();
        for (dpi, scale) in [("100%", 1.0f32), ("125%", 1.25), ("150%", 1.5)] {
            let width = (880.0 * scale) as i32;
            let height = (600.0 * scale) as i32;
            let step = sidebar_step(st.sections.len(), height, scale);
            let pill_h = (step - 4.0 * scale).max(18.0 * scale);
            let last_bottom = SIDE_TOP * scale
                + step * (st.sections.len() - 1) as f32
                + (step - pill_h) / 2.0
                + pill_h;
            assert!(
                last_bottom <= height as f32 + 0.01,
                "última sección fuera de la barra lateral dpi={dpi}"
            );
            for light in [true, false] {
                let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
                let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                for section in 0..st.sections.len() {
                    st.section = section;
                    st.light = light;
                    st.query.clear();
                    st.scroll = 0.0;
                    st.widget_focus = None;
                    draw_settings(&canvas, &st, width, height, scale);
                    let (_, _, top_px) =
                        macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    let opaque = top_px.iter().filter(|p| **p >> 24 != 0).count();
                    assert!(
                        opaque > top_px.len() / 2,
                        "sección sin pintar {} dpi={dpi} light={light}",
                        st.sections[section].0
                    );
                    let display = st.display_rows();
                    let rows = layout_rows(&display, 0.0, height, scale);
                    if let Some((_, _, y, _)) = rows.first() {
                        assert!(
                            *y >= TOP * scale - 0.01,
                            "primera fila recortada {} dpi={dpi}",
                            st.sections[section].0
                        );
                        assert!(*y < height as f32);
                    }
                    if section == settings_windows::SECTION_INDEX {
                        continue;
                    }
                    let max = max_scroll_for(&display, height, scale);
                    if max > 0.0 {
                        st.scroll = max;
                        draw_settings(&canvas, &st, width, height, scale);
                        let (_, _, bottom_px) =
                            macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                        assert_ne!(
                            top_px, bottom_px,
                            "desplazamiento sin cambio {} dpi={dpi} light={light}",
                            st.sections[section].0
                        );
                        for (_, _, y, h) in layout_rows(&display, max, height, scale) {
                            assert!(y + h > TOP * scale - 0.01);
                            assert!(y < height as f32);
                        }
                    }
                }
            }
        }
    }
}
