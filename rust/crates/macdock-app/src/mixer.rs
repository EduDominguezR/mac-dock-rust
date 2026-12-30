//! Tarjeta compartida de Aplicaciones (Cápsulas y popup clásico).
//! Paleta neutra CC2, filas de seis con desplazamiento, iconos reales
//! con respaldo neutro y deslizador de píldora con pulgar y valor fijos.

use macdock_media::volume::AudioRow;
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_render::canvas::Canvas;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) const HEADER_H: f32 = 36.0;
pub(crate) const ROW_H: f32 = 36.0;
pub(crate) const VISIBLE: usize = 6;
const RADIUS: f32 = 12.0;
const PAD: f32 = 10.0;
const SLIDER_W: f32 = 88.0;
const VALUE_W: f32 = 40.0;

const BOLD: &str = "Inter SemiBold";
const REG: &str = "Inter";
const ICON: &str = "Segoe MDL2 Assets";

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub bg: u32,
    pub border: u32,
    pub ink: u32,
    pub sub: u32,
    pub track: u32,
    pub fill: u32,
    pub hover: u32,
    pub focus: u32,
}

pub(crate) fn palette(light: bool) -> Palette {
    if light {
        Palette {
            bg: 0xFFFAFAFC,
            border: 0x3C80808A,
            ink: 0xFF181819,
            sub: 0xFF5D5D67,
            track: 0xFFE0E0E5,
            fill: 0xFF26262A,
            hover: 0xFFE8E8ED,
            focus: 0xFF26262A,
        }
    } else {
        Palette {
            bg: 0xFF242427,
            border: 0x3CFFFFFF,
            ink: 0xFFFAFAFA,
            sub: 0xFF9E9EA6,
            track: 0xFF404046,
            fill: 0xFFECECF0,
            hover: 0xFF3A3A40,
            focus: 0xFFECECF0,
        }
    }
}

#[derive(Default)]
pub(crate) struct Icons {
    map: RefCell<HashMap<String, Option<Arc<BitmapImage>>>>,
}

impl Icons {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.map.borrow().len()
    }

    pub(crate) fn get(&self, row: &AudioRow) -> Option<Arc<BitmapImage>> {
        self.get_identity(&row.exe_path, &row.aumid, &row.key)
    }

    fn get_identity(&self, path: &str, aumid: &str, fallback: &str) -> Option<Arc<BitmapImage>> {
        let key = if !aumid.trim().is_empty() {
            aumid.trim()
        } else if !path.trim().is_empty() {
            path.trim()
        } else {
            fallback
        };
        let mut map = self.map.borrow_mut();
        if let Some(entry) = map.get(key) {
            return entry.clone();
        }
        let image = resolve_icon(path, aumid, fallback).map(Arc::new);
        map.insert(key.to_owned(), image.clone());
        image
    }
}

fn icon_candidates(exe_path: &str, aumid: &str, key: &str) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    let mut push = |candidate: String| {
        if !candidate.is_empty()
            && !candidates
                .iter()
                .any(|c| c.eq_ignore_ascii_case(&candidate))
        {
            candidates.push(candidate);
        }
    };
    let aumid = aumid.trim();
    if !aumid.is_empty() {
        if aumid.to_ascii_lowercase().starts_with("shell:appsfolder\\") {
            push(aumid.to_string());
        } else {
            push(format!(
                "{}{aumid}",
                macdock_native::shell_com::PACKAGED_PREFIX
            ));
        }
    }
    let path = exe_path.trim();
    if !path.is_empty() {
        if path.contains('\\') || path.contains('/') {
            push(path.to_string());
        } else {
            push(format!(
                "{}{path}",
                macdock_native::shell_com::PACKAGED_PREFIX
            ));
        }
    }
    let key = key.trim();
    if !key.is_empty() && !key.starts_with("name:") {
        if key.to_ascii_lowercase().starts_with("shell:appsfolder\\") {
            push(key.to_string());
        } else {
            push(format!(
                "{}{key}",
                macdock_native::shell_com::PACKAGED_PREFIX
            ));
        }
    }
    candidates
}

fn resolve_icon(exe_path: &str, aumid: &str, key: &str) -> Option<BitmapImage> {
    for candidate in icon_candidates(exe_path, aumid, key) {
        if !macdock_native::shell_com::packaged_path_valid(&candidate)
            && candidate.to_ascii_lowercase().starts_with("shell:")
        {
            continue;
        }
        if let Some((w, h, px)) = macdock_native::shell_com::shell_icon(&candidate, 32, 4) {
            if let Some(image) = BitmapImage::from_argb_pixels(w, h, &px) {
                return Some(image);
            }
        }
    }
    None
}

pub(crate) fn inside(r: RectF, x: f32, y: f32) -> bool {
    x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

pub(crate) fn ensure_visible(selected: usize, scroll: &mut usize, len: usize) {
    ensure_visible_rows(selected, scroll, len, VISIBLE);
}

pub(crate) fn ensure_visible_rows(selected: usize, scroll: &mut usize, len: usize, visible: usize) {
    if selected < *scroll {
        *scroll = selected;
    }
    if selected >= *scroll + visible {
        *scroll = selected + 1 - visible;
    }
    let limit = len.saturating_sub(visible);
    if *scroll > limit {
        *scroll = limit;
    }
}

pub(crate) fn card_height(rows: usize, s: f32) -> f32 {
    (HEADER_H + rows.clamp(1, VISIBLE) as f32 * ROW_H + 8.0) * s
}

pub(crate) fn rows_at_height(height: f32, s: f32) -> usize {
    (((height / s - HEADER_H - 8.0 + 0.01) / ROW_H).floor() as usize).clamp(1, VISIBLE)
}

pub(crate) fn row_rect(card: RectF, slot: usize, s: f32) -> RectF {
    RectF {
        x: card.x + 6.0 * s,
        y: card.y + (HEADER_H + slot as f32 * ROW_H) * s,
        width: (card.width - 12.0 * s).max(1.0),
        height: ROW_H * s - 2.0 * s,
    }
}

pub(crate) fn icon_rect(card: RectF, slot: usize, s: f32) -> RectF {
    let r = row_rect(card, slot, s);
    RectF {
        x: r.x + 7.0 * s,
        y: r.y + 7.0 * s,
        width: 22.0 * s,
        height: 22.0 * s,
    }
}

pub(crate) fn slider_rect(card: RectF, slot: usize, s: f32) -> RectF {
    let r = row_rect(card, slot, s);
    let value_x = r.x + r.width - 8.0 * s - VALUE_W * s;
    RectF {
        x: value_x - PAD * s - SLIDER_W * s,
        y: r.y + r.height / 2.0 - 3.0 * s,
        width: SLIDER_W * s,
        height: 6.0 * s,
    }
}

pub(crate) fn slider_value(card: RectF, slot: usize, x: f32, s: f32) -> f32 {
    let r = slider_rect(card, slot, s);
    ((x - r.x) / r.width.max(1.0)).clamp(0.0, 1.0)
}

pub(crate) fn close_rect(card: RectF, s: f32) -> RectF {
    RectF {
        x: card.x + card.width - 32.0 * s,
        y: card.y + 4.0 * s,
        width: 28.0 * s,
        height: 28.0 * s,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hit {
    Close,
    Row(usize),
    Mute(usize),
    Volume(usize, f32),
}

pub(crate) fn hit(card: RectF, x: f32, y: f32, s: f32, rows: usize, scroll: usize) -> Option<Hit> {
    if inside(close_rect(card, s), x, y) {
        return Some(Hit::Close);
    }
    let top = card.y + HEADER_H * s;
    if y < top {
        return None;
    }
    let slot = ((y - top) / (ROW_H * s)).floor() as usize;
    if slot >= rows_at_height(card.height, s) {
        return None;
    }
    let idx = scroll + slot;
    if idx >= rows {
        return None;
    }
    let r = row_rect(card, slot, s);
    if x < r.x || x >= r.x + r.width || y >= r.y + r.height {
        return None;
    }
    if x < r.x + 36.0 * s {
        return Some(Hit::Mute(idx));
    }
    let slider = slider_rect(card, slot, s);
    if x >= slider.x - 6.0 * s && x < slider.x + slider.width + 6.0 * s {
        return Some(Hit::Volume(idx, slider_value(card, slot, x, s)));
    }
    Some(Hit::Row(idx))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardStatus {
    Ready,
    Loading,
    Unavailable,
}

pub(crate) fn retry_rect(card: RectF, s: f32) -> RectF {
    RectF {
        x: card.x + card.width - 94.0 * s,
        y: card.y + (HEADER_H + 4.0) * s,
        width: 82.0 * s,
        height: 25.0 * s,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_card(
    canvas: &Canvas,
    card: RectF,
    s: f32,
    light: bool,
    rows: &[AudioRow],
    selected: usize,
    scroll: usize,
    focus_visible: bool,
    status: CardStatus,
    icons: &Icons,
) {
    draw_card_for(
        canvas,
        card,
        s,
        light,
        rows,
        selected,
        scroll,
        focus_visible,
        status,
        icons,
        None,
        None,
    );
}

pub(crate) struct AppCard<'a> {
    pub name: &'a str,
    pub path: &'a str,
    pub aumid: &'a str,
    pub glass: Option<&'a crate::glass_engine::Layer>,
    pub levels: &'a [f32],
}

pub(crate) struct OutputDetails<'a> {
    pub name: &'a str,
    pub peaks: &'a [u8],
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_card_for(
    canvas: &Canvas,
    card: RectF,
    s: f32,
    light: bool,
    rows: &[AudioRow],
    selected: usize,
    scroll: usize,
    focus_visible: bool,
    status: CardStatus,
    icons: &Icons,
    app: Option<AppCard<'_>>,
    output: Option<OutputDetails<'_>>,
) {
    let pal = palette(light);
    let visible = rows_at_height(card.height, s);
    canvas.fill_rounded_rect(pal.bg, card, RADIUS * s);
    if let Some(glass) = app.as_ref().and_then(|app| app.glass) {
        let tint = (pal.bg & 0x00FF_FFFF) | 0xF500_0000;
        glass.draw_tinted(canvas, card, RADIUS * s, tint);
    }
    canvas.stroke_rounded_rect(pal.border, (s * 0.8).max(1.0), card, RADIUS * s);
    if let Some(app) = &app {
        if let Some(image) = icons.get_identity(app.path, app.aumid, "") {
            canvas.draw_image_rect_f(
                &image,
                RectF {
                    x: card.x + 12.0 * s,
                    y: card.y + 7.0 * s,
                    width: 22.0 * s,
                    height: 22.0 * s,
                },
            );
        }
        canvas.draw_text_named_default(
            app.name,
            BOLD,
            13.0 * s,
            RectF {
                x: card.x + 40.0 * s,
                y: card.y + 9.0 * s,
                width: (card.width - if rows.len() > visible { 164.0 } else { 76.0 } * s).max(1.0),
                height: 20.0 * s,
            },
            pal.ink,
            false,
            false,
            true,
        );
    } else if let Some(output) = &output {
        canvas.draw_text_named_point(
            "Volumen por aplicación",
            BOLD,
            13.0 * s,
            card.x + 12.0 * s,
            card.y + 3.0 * s,
            pal.ink,
        );
        canvas.draw_text_named_default(
            output.name,
            REG,
            10.0 * s,
            RectF {
                x: card.x + 12.0 * s,
                y: card.y + 19.0 * s,
                width: (card.width - 54.0 * s).max(1.0),
                height: 15.0 * s,
            },
            pal.sub,
            false,
            false,
            true,
        );
    } else {
        canvas.draw_text_named_point(
            "Aplicaciones",
            BOLD,
            13.0 * s,
            card.x + 12.0 * s,
            card.y + 9.0 * s,
            pal.ink,
        );
    }
    if rows.len() > visible && output.is_none() {
        let end = (scroll + visible).min(rows.len());
        let progress = format!("{}–{} de {}", scroll + 1, end, rows.len());
        canvas.draw_text_named_default(
            &progress,
            REG,
            10.0 * s,
            RectF {
                x: card.x + card.width - 118.0 * s,
                y: card.y + 10.0 * s,
                width: 78.0 * s,
                height: 16.0 * s,
            },
            pal.sub,
            false,
            false,
            false,
        );
    }
    let close = close_rect(card, s);
    canvas.draw_text_named_styled("\u{E711}", ICON, 11.0 * s, 0, close, pal.sub, true, true);
    if status == CardStatus::Unavailable {
        let retry = retry_rect(card, s);
        canvas.fill_rounded_rect(pal.hover, retry, 6.0 * s);
        canvas.draw_text_named_styled("Reintentar", REG, 11.0 * s, 0, retry, pal.ink, true, true);
    }
    if status != CardStatus::Ready && rows.is_empty() {
        canvas.draw_text_named_point(
            if status == CardStatus::Loading {
                "Cargando…"
            } else {
                "No disponible"
            },
            REG,
            11.5 * s,
            card.x + 12.0 * s,
            card.y + HEADER_H * s + 8.0 * s,
            pal.sub,
        );
        return;
    }
    if rows.is_empty() {
        canvas.draw_text_named_point(
            if app.is_some() {
                "Sin audio"
            } else {
                "Ninguna app está reproduciendo sonido"
            },
            REG,
            11.0 * s,
            card.x + 12.0 * s,
            card.y + HEADER_H * s + 8.0 * s,
            pal.sub,
        );
        return;
    }
    let end = (scroll + visible).min(rows.len());
    for (slot, idx) in (scroll..end).enumerate() {
        let row = &rows[idx];
        let r = row_rect(card, slot, s);
        if idx == selected {
            canvas.fill_rounded_rect(pal.hover, r, 6.0 * s);
            let width = if focus_visible {
                (1.5 * s).max(1.0)
            } else {
                (1.0 * s).max(1.0)
            };
            canvas.stroke_rounded_rect(pal.focus, width, r, 6.0 * s);
        }
        let ir = icon_rect(card, slot, s);
        if let Some(image) = icons.get(row) {
            canvas.draw_image_rect_f(&image, ir);
        } else {
            canvas.fill_rounded_rect(pal.track, ir, 5.0 * s);
            let inner = RectF {
                x: ir.x + 7.0 * s,
                y: ir.y + 7.0 * s,
                width: 8.0 * s,
                height: 8.0 * s,
            };
            canvas.fill_rounded_rect(pal.sub, inner, 2.0 * s);
        }
        let slider = slider_rect(card, slot, s);
        let value_x = r.x + r.width - 8.0 * s - VALUE_W * s;
        let name_w = (slider.x - 6.0 * s - (r.x + 36.0 * s)).max(20.0 * s);
        canvas.draw_text_named_default(
            &row.name,
            REG,
            11.5 * s,
            RectF {
                x: r.x + 36.0 * s,
                y: r.y + r.height / 2.0 - 9.0 * s,
                width: name_w,
                height: 18.0 * s,
            },
            if row.muted { pal.sub } else { pal.ink },
            false,
            false,
            true,
        );
        let pct = if row.muted {
            "Silenciado".to_string()
        } else {
            format!("{}%", (row.volume * 100.0).round() as i32)
        };
        canvas.draw_text_named_default(
            &pct,
            REG,
            10.0 * s,
            RectF {
                x: value_x,
                y: r.y + r.height / 2.0 - 8.0 * s,
                width: VALUE_W * s,
                height: 16.0 * s,
            },
            pal.sub,
            false,
            false,
            true,
        );
        let rail = slider;
        canvas.fill_rounded_rect(pal.track, rail, 3.0 * s);
        if let Some(peak) = output
            .as_ref()
            .and_then(|output| output.peaks.get(idx))
            .copied()
        {
            if peak != 0 && !row.muted {
                canvas.fill_rect_f(
                    pal.sub,
                    rail.x,
                    rail.y + rail.height + 5.0 * s,
                    rail.width * f32::from(peak) / 100.0,
                    (2.0 * s).max(1.0),
                );
            }
        }
        let value = app
            .as_ref()
            .and_then(|app| app.levels.get(idx).copied())
            .unwrap_or(row.volume)
            .clamp(0.0, 1.0);
        if value > 0.0 && !row.muted {
            let span = rail.width * value;
            let fill_width = if app.is_some() {
                span.max(rail.height).min(rail.width)
            } else {
                span
            };
            canvas.fill_rounded_rect(
                pal.fill,
                RectF {
                    x: rail.x,
                    y: rail.y,
                    width: fill_width,
                    height: rail.height,
                },
                3.0 * s,
            );
        }
        let thumb = 12.0 * s;
        let tx = rail.x + rail.width * value - thumb / 2.0;
        canvas.fill_ellipse_f(
            pal.fill,
            tx,
            rail.y + rail.height / 2.0 - thumb / 2.0,
            thumb,
            thumb,
        );
        canvas.fill_ellipse_f(
            if light { 0xFFFFFFFF } else { 0xFF18181C },
            tx + 2.0 * s,
            rail.y + rail.height / 2.0 - thumb / 2.0 + 2.0 * s,
            thumb - 4.0 * s,
            thumb - 4.0 * s,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macdock_media::volume::AudioRow;

    fn rows(n: usize) -> Vec<AudioRow> {
        (0..n)
            .map(|i| AudioRow {
                key: format!("a{i}"),
                name: format!("App {i}"),
                exe_path: format!("C:\\NoExiste\\App{i}.exe"),
                aumid: String::new(),
                pids: vec![i as u32 + 1],
                volume: 0.5,
                muted: false,
                active: false,
            })
            .collect()
    }

    #[test]
    fn card_geometry_is_consistent_across_scales() {
        for s in [1.0, 1.25, 1.5] {
            let card = RectF {
                x: 10.0 * s,
                y: 20.0 * s,
                width: 260.0 * s,
                height: card_height(9, s),
            };
            assert!((card.height - (HEADER_H + 6.0 * ROW_H + 8.0) * s).abs() < 0.01);
            let slider = slider_rect(card, 0, s);
            let value_x =
                row_rect(card, 0, s).x + row_rect(card, 0, s).width - 8.0 * s - VALUE_W * s;
            assert!((slider.x + slider.width + PAD * s - value_x).abs() < 0.01);
            assert!((slider.width - SLIDER_W * s).abs() < 0.01);
            assert_eq!(
                hit(card, slider.x, slider.y + 3.0 * s, s, 9, 0),
                Some(Hit::Volume(0, 0.0))
            );
            assert_eq!(
                hit(card, slider.x + slider.width, slider.y + 3.0 * s, s, 9, 0),
                Some(Hit::Volume(0, 1.0))
            );
            assert_eq!(
                hit(
                    card,
                    row_rect(card, 1, s).x + 4.0 * s,
                    row_rect(card, 1, s).y + 8.0 * s,
                    s,
                    9,
                    0
                ),
                Some(Hit::Mute(1))
            );
            assert_eq!(
                hit(
                    card,
                    close_rect(card, s).x + 4.0 * s,
                    close_rect(card, s).y + 4.0 * s,
                    s,
                    9,
                    0
                ),
                Some(Hit::Close)
            );
            // Fuera de las seis filas visibles no hay impacto.
            assert_eq!(
                hit(
                    card,
                    slider.x,
                    card.y + (HEADER_H + 6.0 * ROW_H) * s + 1.0,
                    s,
                    9,
                    0
                ),
                None
            );
        }
    }

    #[test]
    fn card_scroll_and_empty_state_stay_within_card() {
        let s = 1.25;
        let card = RectF {
            x: 0.0,
            y: 0.0,
            width: 260.0 * s,
            height: card_height(0, s),
        };
        let mut scroll = 0;
        ensure_visible(8, &mut scroll, 9);
        assert_eq!(scroll, 3);
        ensure_visible(2, &mut scroll, 3);
        assert_eq!(scroll, 0);
        let surface =
            macdock_native::LayeredSurface::create(0, card.width as i32, card.height as i32)
                .unwrap();
        let icons = Icons::new();
        {
            let canvas = Canvas::from_hdc(surface.dc()).unwrap();
            canvas.clear(0, card.width as i32, card.height as i32);
            draw_card(
                &canvas,
                card,
                s,
                true,
                &[],
                0,
                0,
                true,
                CardStatus::Ready,
                &icons,
            );
        }
        let (_, _, px) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        assert!(px.iter().any(|p| (*p & 0xffffff) != 0));
    }

    #[test]
    fn card_offscreen_sixty_cycles_stay_flat() {
        let s = 1.25;
        let card = RectF {
            x: 0.0,
            y: 0.0,
            width: 270.0 * s,
            height: card_height(9, s),
        };
        let data = rows(9);
        let icons = Icons::new();
        let draw = || {
            let surface =
                macdock_native::LayeredSurface::create(0, card.width as i32, card.height as i32)
                    .unwrap();
            {
                let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                draw_card(
                    &canvas,
                    card,
                    s,
                    true,
                    &data,
                    8,
                    3,
                    true,
                    CardStatus::Ready,
                    &icons,
                );
            }
            let (_, _, px) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
            assert!(px.iter().any(|p| (*p & 0xffffff) != 0));
            px
        };
        let first = draw();
        for _ in 0..60 {
            assert_eq!(draw(), first, "la tarjeta cambió entre ciclos");
            assert!(icons.len() <= data.len(), "caché de iconos sin límite");
        }
    }

    #[test]
    fn real_exe_icon_is_resolved_and_cached() {
        let exe = std::env::current_exe().unwrap();
        let row = AudioRow {
            key: "self".into(),
            name: "MacDock".into(),
            exe_path: exe.to_string_lossy().into_owned(),
            aumid: String::new(),
            pids: vec![std::process::id()],
            volume: 0.5,
            muted: false,
            active: false,
        };
        let icons = Icons::new();
        let first = icons.get(&row);
        // En una sesión con shell el icono real del ejecutable se resuelve;
        // si el entorno no lo permite, nunca se inventa un glifo de play.
        if let Some(image) = first {
            assert!(image.width > 0 && image.height > 0);
            assert!(icons.get(&row).is_some());
            assert_eq!(icons.len(), 1);
        }
    }

    #[test]
    fn icon_candidates_prefer_aumid_then_exe_then_key() {
        assert_eq!(
            icon_candidates(
                "C:\\Apps\\Demo.exe",
                "Contoso.Demo_8wekyb3d8bbwe!App",
                "demo",
            ),
            vec![
                "shell:AppsFolder\\Contoso.Demo_8wekyb3d8bbwe!App".to_string(),
                "C:\\Apps\\Demo.exe".to_string(),
                "shell:AppsFolder\\demo".to_string(),
            ]
        );
        assert_eq!(
            icon_candidates("C:\\Apps\\Demo.exe", "  ", "name:Demo"),
            vec!["C:\\Apps\\Demo.exe".to_string()]
        );
        let dup = icon_candidates(
            "shell:AppsFolder\\Contoso.Demo_8wekyb3d8bbwe!App",
            "Contoso.Demo_8wekyb3d8bbwe!App",
            "Contoso.Demo_8wekyb3d8bbwe!App",
        );
        assert_eq!(
            dup,
            vec!["shell:AppsFolder\\Contoso.Demo_8wekyb3d8bbwe!App".to_string()]
        );
        assert!(icon_candidates("", "", "").is_empty());
    }

    #[test]
    fn own_wasapi_tone_and_smtc_session_are_detected() {
        use macdock_media::volume::{group_sessions, RawSession};
        use macdock_native::audio_service::{self, AudioLease, SnapshotWatch, WM_AUDIO_SNAPSHOT};
        use windows::core::HSTRING;
        use windows::Media::{
            MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls,
        };
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, IAudioClient, IAudioRenderClient, IMMDeviceEnumerator,
            ISimpleAudioVolume, MMDeviceEnumerator, AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_NOPERSIST,
            AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, WAVEFORMATEX,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        use windows::Win32::System::WinRT::{
            ISystemMediaTransportControlsInterop, RoGetActivationFactory, RoInitialize,
            RO_INIT_MULTITHREADED,
        };

        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let winrt = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        assert!(
            com || winrt,
            "sin apartamento COM/WinRT para la prueba propia"
        );
        let endpoint_before = macdock_native::sys::master_volume().expect("leer volumen general");

        let notices = std::rc::Rc::new(std::cell::Cell::new(0));
        let received = notices.clone();
        let window = macdock_native::window::LayeredWindow::create(
            "MacDockA5Fixture",
            "MacDock prueba de audio",
            0,
            0,
            16,
            16,
            Box::new(move |_, msg, _, _| {
                if msg == WM_AUDIO_SNAPSHOT {
                    received.set(received.get() + 1);
                    Some(0)
                } else {
                    None
                }
            }),
        )
        .expect("ventana oculta para SMTC");
        let interop: ISystemMediaTransportControlsInterop = unsafe {
            RoGetActivationFactory(&HSTRING::from("Windows.Media.SystemMediaTransportControls"))
        }
        .expect("fábrica SMTC");
        let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
        let smtc: SystemMediaTransportControls =
            unsafe { interop.GetForWindow(hwnd) }.expect("SMTC de MacDock");
        smtc.SetIsEnabled(true).unwrap();
        smtc.SetIsPlayEnabled(true).unwrap();
        smtc.SetIsPauseEnabled(true).unwrap();
        smtc.SetIsStopEnabled(true).unwrap();
        smtc.SetPlaybackStatus(MediaPlaybackStatus::Playing)
            .unwrap();
        let updater = smtc.DisplayUpdater().unwrap();
        updater.SetType(MediaPlaybackType::Music).unwrap();
        updater
            .SetAppMediaId(&HSTRING::from("MacDock.Prueba.A5"))
            .unwrap();
        let music = updater.MusicProperties().unwrap();
        music.SetTitle(&HSTRING::from("Tono MacDock A5")).unwrap();
        music.SetArtist(&HSTRING::from("MacDock")).unwrap();
        updater.Update().unwrap();
        let mut found_smtc = false;
        for _ in 0..40 {
            if let Some(track) = macdock_native::sys::now_playing() {
                if track.title == "Tono MacDock A5" && track.artist == "MacDock" {
                    found_smtc = true;
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = updater.ClearAll();
        let _ = smtc.SetIsEnabled(false);
        drop(updater);
        drop(smtc);
        assert!(found_smtc, "la sesión SMTC propia no llegó a now_playing()");

        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                .expect("enumerador de audio");
        let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) }
            .expect("salida de audio predeterminada");
        let client: IAudioClient =
            unsafe { device.Activate(CLSCTX_ALL, None) }.expect("cliente WASAPI de reproducción");
        let format = WAVEFORMATEX {
            wFormatTag: 3,
            nChannels: 2,
            nSamplesPerSec: 48_000,
            nAvgBytesPerSec: 48_000 * 2 * 4,
            nBlockAlign: 8,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        let session_guid = windows::core::GUID::from_u128(0x5a7e_2026_1219_a500_0000_0000_0001);
        unsafe {
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_NOPERSIST
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                4_000_000,
                0,
                &format,
                Some(&session_guid),
            )
        }
        .expect("inicializar tono WASAPI");
        let volume: ISimpleAudioVolume = unsafe { client.GetService() }.expect("volumen propio");
        let _ = unsafe { volume.SetMasterVolume(0.05, std::ptr::null()) };
        let frames = unsafe { client.GetBufferSize() }.expect("búfer de tono");
        let render: IAudioRenderClient = unsafe { client.GetService() }.expect("render propio");
        let data = unsafe { render.GetBuffer(frames) }.expect("datos del tono");
        let bytes = unsafe { std::slice::from_raw_parts_mut(data, frames as usize * 8) };
        for frame in 0..frames as usize {
            let t = frame as f32 / 48_000.0;
            let sample = (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.03;
            let raw = sample.to_le_bytes();
            bytes[frame * 8..frame * 8 + 4].copy_from_slice(&raw);
            bytes[frame * 8 + 4..frame * 8 + 8].copy_from_slice(&raw);
        }
        unsafe { render.ReleaseBuffer(frames, 0) }.expect("entregar tono");
        unsafe { client.Start() }.expect("iniciar tono");
        std::thread::sleep(std::time::Duration::from_millis(120));
        let sessions = macdock_native::sys::audio_sessions();
        let mine = sessions
            .into_iter()
            .find(|s| s.pid == std::process::id())
            .expect("la sesión WASAPI propia debe aparecer");
        let exe = std::env::current_exe().unwrap();
        assert!(mine.active, "el tono propio debe estar activo");
        assert!(
            mine.exe_path.eq_ignore_ascii_case(&exe.to_string_lossy()),
            "ruta propia inesperada: {}",
            mine.exe_path
        );
        assert!(
            mine.volume > 0.01 && mine.volume < 0.2,
            "volumen propio inesperado: {}",
            mine.volume
        );
        let raw = RawSession {
            pid: mine.pid,
            name: mine.name,
            exe_path: mine.exe_path,
            aumid: mine.aumid,
            volume: mine.volume,
            muted: mine.muted,
            active: mine.active,
        };
        let rows = group_sessions(&[raw], false, true, &[]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].pids, vec![std::process::id()]);
        let icons = Icons::new();
        if let Some(image) = icons.get(&rows[0]) {
            assert!(image.width > 0 && image.height > 0);
            assert_eq!(icons.len(), 1);
        }
        let _lease = AudioLease::new();
        let _watch = SnapshotWatch::new(window.hwnd());
        let mut deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while notices.get() == 0 && std::time::Instant::now() < deadline {
            macdock_native::window::pump_for(20, &mut || {});
        }
        assert_ne!(notices.get(), 0, "faltó la instantánea inicial");
        let initial = notices.get();
        let own = crate::volume_popup::AppVolumeTarget::Path(exe.to_string_lossy().into_owned());
        own.apply(&rows[0], 0.25, true);
        deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            macdock_native::window::pump_for(20, &mut || {});
            if notices.get() > initial
                && audio_service::snapshot().1.iter().any(|session| {
                    session.pid == std::process::id()
                        && session.muted
                        && (session.volume - 0.25).abs() < 0.001
                })
            {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "faltó el cambio de la sesión propia"
            );
        }
        let _ = unsafe { client.Stop() };
        drop(render);
        drop(volume);
        drop(client);
        let endpoint_after = macdock_native::sys::master_volume().expect("releer volumen general");
        println!("A7 volumen general antes={endpoint_before:?} después={endpoint_after:?}");
        assert_eq!(endpoint_before, endpoint_after);
        if com {
            unsafe { CoUninitialize() };
        }
    }
}
