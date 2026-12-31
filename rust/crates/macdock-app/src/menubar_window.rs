//! Barra superior (`MenuBar.cs`, Ola C): franja translúcida de 26·s px
//! en el borde superior del monitor primario con logo, nombre de la app
//! activa y título a la izquierda; reloj, Centro de Control, batería,
//! volumen, Wi-Fi y bandeja a la derecha. Reserva el espacio con
//! AppBar, se oculta a pantalla completa y puede auto-ocultarse por
//! deslizamiento. Sin `unsafe`.

use crate::context_menu::{run_context_menu, CtxItem};
use crate::island_window::ms_to_next_minute;
use macdock_core::power::PowerKind;
use macdock_core::Config;
use macdock_native::gdiplus::{Pen, RectF};
use macdock_native::window::LayeredWindow;
use macdock_native::{dwm, win32};
use macdock_render::canvas::Canvas;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

pub const PART_LOGO: i32 = 0;
pub const PART_APP: i32 = 1;
pub const PART_TRAY: i32 = 2;
pub const PART_WIFI: i32 = 3;
pub const PART_VOLUME: i32 = 4;
pub const PART_BATTERY: i32 = 5;
pub const PART_CC: i32 = 6;
pub const PART_CLOCK: i32 = 7;
pub const PART_LAUNCHER: i32 = 8;

const HIT_ORDER: [i32; 9] = [
    PART_LAUNCHER,
    PART_LOGO,
    PART_APP,
    PART_TRAY,
    PART_WIFI,
    PART_VOLUME,
    PART_BATTERY,
    PART_CC,
    PART_CLOCK,
];

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

const WEEKDAYS_ES: [&str; 7] = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"];
const MONTHS_ES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
];

/// ¿El bitmap temporal persistente falta o ya no coincide en tamaño?
#[allow(dead_code)] // solo lo ejercita el test de ciclo de vida
fn tmp_stale(img: Option<&macdock_native::gdiplus::BitmapImage>, w: i32, h: i32) -> bool {
    img.is_none_or(|i| i.width != w || i.height != h)
}

/// `MenuBar.BarHeight`.
pub fn bar_height(scale: f32) -> i32 {
    (26.0 * scale).round_ties_even() as i32
}

/// `MenuBar.ClockText` (Program.TimeText: HH:mm, o h:mm a. m./p. m.).
fn clock_text(clock12: bool) -> String {
    let (_, month, day, dow, hh, mm, _) = win32::local_time();
    let dow_s = WEEKDAYS_ES.get(dow as usize).copied().unwrap_or("");
    let mon_s = MONTHS_ES
        .get((month as usize).saturating_sub(1))
        .copied()
        .unwrap_or("");
    let time = if clock12 {
        let h12 = if hh % 12 == 0 { 12 } else { hh % 12 };
        let suf = if hh < 12 { "a. m." } else { "p. m." };
        format!("{h12}:{mm:02} {suf}")
    } else {
        format!("{hh:02}:{mm:02}")
    };
    format!("{dow_s} {day} {mon_s}   {time}")
}

/// Acciones del menú del sistema (`MenuBar.SystemMenuItems`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SystemAction {
    TaskManager,
    StartMenu,
    About,
    ControlCenter,
    WindowsSettings,
    AppSettings,
    Power(PowerKind),
}

fn menu_item(label: &str, enabled: bool) -> CtxItem {
    let mut it = CtxItem::new(label);
    it.enabled = enabled;
    it
}

/// `MenuBar.SystemMenuItems`: filas, separadores y habilitación de
/// «Suspender» según `PowerActions.CanSuspend`.
fn system_menu_entries(
    minimal: bool,
    can_suspend: bool,
    has_settings: bool,
) -> Vec<(Option<SystemAction>, CtxItem)> {
    use PowerKind::*;
    let mut v: Vec<(Option<SystemAction>, CtxItem)> = Vec::new();
    fn push(
        v: &mut Vec<(Option<SystemAction>, CtxItem)>,
        action: SystemAction,
        label: &str,
        enabled: bool,
    ) {
        v.push((Some(action), menu_item(label, enabled)));
    }
    if minimal {
        push(
            &mut v,
            SystemAction::TaskManager,
            "Administrador de tareas",
            true,
        );
        v.push((None, CtxItem::sep()));
        if has_settings {
            push(
                &mut v,
                SystemAction::AppSettings,
                "Ajustes de EDRIONYX...",
                true,
            );
            v.push((None, CtxItem::sep()));
        }
    } else {
        push(&mut v, SystemAction::StartMenu, "Menú Inicio", true);
        push(&mut v, SystemAction::About, "Acerca de este equipo", true);
        v.push((None, CtxItem::sep()));
        push(
            &mut v,
            SystemAction::ControlCenter,
            "Centro de Control...",
            true,
        );
        push(&mut v, SystemAction::WindowsSettings, "Configuración", true);
        push(
            &mut v,
            SystemAction::TaskManager,
            "Administrador de tareas",
            true,
        );
        if has_settings {
            v.push((None, CtxItem::sep()));
            push(
                &mut v,
                SystemAction::AppSettings,
                "Ajustes de EDRIONYX...",
                true,
            );
        }
        v.push((None, CtxItem::sep()));
    }
    push(
        &mut v,
        SystemAction::Power(Suspend),
        "Suspender",
        can_suspend,
    );
    push(&mut v, SystemAction::Power(Restart), "Reiniciar...", true);
    push(&mut v, SystemAction::Power(Shutdown), "Apagar...", true);
    v.push((None, CtxItem::sep()));
    push(&mut v, SystemAction::Power(Lock), "Bloquear pantalla", true);
    push(
        &mut v,
        SystemAction::Power(Logoff),
        "Cerrar sesión...",
        true,
    );
    v
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppAction {
    Minimize,
    ToggleZoom,
    Close,
}

pub(crate) enum MenuRequest {
    System {
        anchor: (i32, i32),
        compact: bool,
        light: bool,
    },
    App {
        anchor: (i32, i32),
        hwnd: isize,
        light: bool,
    },
}

impl MenuRequest {
    pub(crate) fn run(self) -> Option<SystemAction> {
        match self {
            Self::System {
                anchor: (x, y),
                compact,
                light,
            } => {
                let entries = system_menu_entries(compact, crate::power_ui::can_suspend(), true);
                let items: Vec<_> = entries.iter().map(|entry| entry.1.clone()).collect();
                let selected = run_context_menu(x, y, &items, light)?;
                entries.get(selected).and_then(|entry| entry.0)
            }
            Self::App {
                anchor: (x, y),
                hwnd,
                light,
            } => {
                let zoomed = win32::is_zoomed(hwnd);
                let entries = app_menu_entries(zoomed);
                let items: Vec<_> = entries.iter().map(|entry| entry.1.clone()).collect();
                let selected = run_context_menu(x, y, &items, light)?;
                match entries.get(selected).and_then(|entry| entry.0) {
                    Some(AppAction::Minimize) => {
                        win32::show_window(hwnd, 6);
                    }
                    Some(AppAction::ToggleZoom) => {
                        win32::show_window(hwnd, if zoomed { 9 } else { 3 });
                    }
                    Some(AppAction::Close) => {
                        macdock_native::post_message(hwnd, 0x10, 0, 0);
                    }
                    None => {}
                }
                None
            }
        }
    }
}

/// `MenuBar.AppMenu`: ventana en primer plano.
fn app_menu_entries(zoomed: bool) -> Vec<(Option<AppAction>, CtxItem)> {
    vec![
        (Some(AppAction::Minimize), menu_item("Minimizar", true)),
        (
            Some(AppAction::ToggleZoom),
            menu_item(
                if zoomed {
                    "Restaurar tamaño"
                } else {
                    "Maximizar"
                },
                true,
            ),
        ),
        (None, CtxItem::sep()),
        (Some(AppAction::Close), menu_item("Cerrar ventana", true)),
    ]
}

/// Partes y rects de hit compartidos con el handler de la ventana.
struct BarUi {
    hover: i32,
    click: Option<i32>,
    rects: HashMap<i32, (f32, f32, f32, f32)>,
    open_centro: bool,
    open_launcher: bool,
    open_settings: bool,
    open_tray: Option<(i32, i32)>,
    wheel_on_app: i32,
}

impl BarUi {
    fn hit(&self, x: f32, y: f32) -> i32 {
        for part in HIT_ORDER {
            if let Some(&(rx, ry, rw, rh)) = self.rects.get(&part) {
                if x >= rx && x < rx + rw && y >= ry && y < ry + rh {
                    return part;
                }
            }
        }
        -1
    }
}

pub struct MenuBarWin {
    window: LayeredWindow,
    canvas: Canvas,
    glass: Option<Box<crate::glass_engine::Layer>>,
    s: f32,
    light: bool,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    launcher_enabled: bool,
    minimal: bool,
    compact_system_menu: bool,
    auto_hide: bool,
    clock12: bool,
    app_name: String,
    title: String,
    name_cache: HashMap<String, String>,
    last_key: String,
    last_connectivity: (i32, bool, bool),
    hover_part: i32,
    tray_emphasized: bool,
    tray_motion: crate::panel_motion::PanelMotion,
    tray_frame: crate::panel_motion::Frame,
    full: bool,
    slide: f32,
    slide_target: f32,
    auto_hidden: bool,
    auto_leave: Option<Instant>,
    appbar_on: bool,
    fixed_once: HashSet<String>,
    last_fix: Option<Instant>,
    fg_wnd: isize,
    centro_anchor_ov: Option<(i32, i32)>,
    ui: Rc<RefCell<BarUi>>,
}

impl MenuBarWin {
    pub fn create(
        cfg: &Config,
        scale: f32,
        light: bool,
        bounds: (i32, i32, i32),
    ) -> Option<MenuBarWin> {
        let (x, y, w) = bounds;
        let h = bar_height(scale);
        let ui = Rc::new(RefCell::new(BarUi {
            hover: -1,
            click: None,
            rects: HashMap::new(),
            open_centro: false,
            open_launcher: false,
            open_settings: false,
            open_tray: None,
            wheel_on_app: 0,
        }));
        let ui_handler = ui.clone();
        let window = LayeredWindow::create(
            "MacDockMenuBar",
            "Barra superior de EDRIONYX",
            x,
            y,
            w.max(1),
            h.max(1),
            Box::new(move |hwnd, msg, w, l| {
                let px = (l & 0xFFFF) as i16 as i32 as f32;
                let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
                match msg {
                    0x020A => {
                        if let Some(rect) = win32::get_window_rect(hwnd) {
                            let mut ui = ui_handler.try_borrow_mut().ok()?;
                            if ui.hit(px - rect.left as f32, py - rect.top as f32) == PART_APP {
                                ui.wheel_on_app += (w >> 16) as i16 as i32;
                            }
                        }
                        Some(0)
                    }
                    0x0200 => {
                        // WM_MOUSEMOVE
                        let mut u = ui_handler.try_borrow_mut().ok()?;
                        let part = u.hit(px, py);
                        if u.hover != part {
                            if u.hover == -1 {
                                macdock_native::window::track_mouse_leave(hwnd);
                            }
                            u.hover = part;
                        }
                        Some(0)
                    }
                    0x02A3 => {
                        // WM_MOUSELEAVE
                        ui_handler.try_borrow_mut().ok()?.hover = -1;
                        Some(0)
                    }
                    0x0202 | 0x0205 | 0x0208 | 0x020C => {
                        let mut ui = ui_handler.try_borrow_mut().ok()?;
                        let part = ui.hit(px, py);
                        if part >= 0 && (part != PART_LAUNCHER || msg == 0x0202) {
                            ui.click = Some(part);
                        }
                        Some(0)
                    }
                    _ => None,
                }
            }),
        )?;
        let dc = window.dc()?;
        let canvas = Canvas::from_hdc(dc)?;
        let mut tray_motion = crate::panel_motion::PanelMotion::opening(false, 2.0 * scale);
        tray_motion.snap(false);
        let mut mb = MenuBarWin {
            window,
            canvas,
            glass: None,
            s: scale,
            light,
            x,
            y,
            w,
            h,
            launcher_enabled: cfg.lanzador_en_barra,
            minimal: cfg.barra_minima,
            compact_system_menu: cfg.menu_sistema_compacto,
            auto_hide: cfg.menu_bar_auto_hide,
            clock12: cfg.clock12h,
            app_name: "Escritorio".into(),
            title: String::new(),
            name_cache: HashMap::new(),
            last_key: String::new(),
            last_connectivity: (-1, false, false),
            hover_part: -1,
            tray_emphasized: false,
            tray_frame: tray_motion.frame(),
            tray_motion,
            full: false,
            slide: 0.0,
            slide_target: 0.0,
            auto_hidden: false,
            auto_leave: None,
            appbar_on: false,
            fixed_once: HashSet::new(),
            last_fix: None,
            fg_wnd: 0,
            centro_anchor_ov: None,
            ui,
        };
        mb.set_game_no_activate(crate::game_mode::effects().active);
        mb.window.show_no_activate();
        mb.set_glass(cfg);
        mb.register_appbar();
        mb.update_active();
        mb.redraw(true);
        Some(mb)
    }

    fn register_appbar(&mut self) {
        if self.appbar_on {
            return;
        }
        let msg = macdock_native::register_window_message("MacDockMenuBarMsg");
        win32::appbar_new(self.window.hwnd(), msg);
        self.appbar_on = true;
        win32::appbar_set_pos_top(
            self.window.hwnd(),
            [self.x, self.y, self.x + self.w, self.y + self.h],
        );
    }

    fn unregister_appbar(&mut self) {
        if !self.appbar_on {
            return;
        }
        win32::appbar_remove(self.window.hwnd());
        self.appbar_on = false;
    }

    pub fn set_game_no_activate(&self, enabled: bool) {
        self.window.set_game_no_activate(enabled);
    }

    pub fn destroy(&mut self) {
        self.unregister_appbar();
        self.window.destroy();
    }

    /// `--trim`: forzar el próximo repintado completo.
    pub fn trim(&mut self) {
        self.last_key.clear();
    }

    fn present_at(&self) {
        let dy = (self.slide * self.h as f32).round_ties_even() as i32;
        self.window.present(self.x, self.y - dy, 255);
    }

    fn hover(&self, part: i32) -> bool {
        self.hover_part == part
    }

    fn draw_hover(&self, canvas: &Canvas, part: i32, r: (f32, f32, f32, f32)) {
        let opacity = if part == PART_TRAY {
            self.tray_frame.alpha
        } else if self.hover(part) {
            255
        } else {
            0
        };
        if opacity == 0 {
            return;
        }
        let s = self.s;
        let bounds = (
            r.0 + 5.0 * s,
            r.1 + 4.0 * s,
            (r.2 - 10.0 * s).max(0.0),
            (r.3 - 8.0 * s).max(0.0),
        );
        if bounds.2 <= 0.0 || bounds.3 <= 0.0 {
            return;
        }
        let hv = macdock_core::tokens::hover(self.light).to_u32_argb();
        let hv = (hv & 0x00ff_ffff) | ((hv >> 24) * u32::from(opacity) / 255) << 24;
        let rad = (6.0 * s).min(bounds.2.min(bounds.3) / 2.0);
        canvas.fill_rounded_rect(
            hv,
            RectF {
                x: bounds.0,
                y: bounds.1,
                width: bounds.2,
                height: bounds.3,
            },
            rad,
        );
    }

    /// `MenuBar.Redraw` (con la clave de caché del original).
    pub fn redraw(&mut self, force: bool) {
        if self.full || self.auto_hidden || self.w <= 0 {
            return;
        }
        if !crate::game_mode::effects().pause_updates && self.tray_motion.wake().is_none() {
            let (pct, online) = match macdock_native::sys::system_battery() {
                Some((pct, charging, present)) if present && pct >= 0 => (pct, charging),
                _ => (-1, false),
            };
            self.last_connectivity = (pct, online, win32::network_available());
        }
        let (bat_pct, bat_online, net) = self.last_connectivity;
        let clock = clock_text(self.clock12);
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.app_name,
            self.title,
            clock,
            bat_pct,
            bat_online,
            net,
            self.hover_part,
            self.tray_frame.alpha
        );
        if !force && key == self.last_key {
            return;
        }
        self.last_key = key;
        // Directo sobre la superficie en capa (medido: es la ruta
        // que mejor compone el alfa de la franja; el paso por
        // temporal PArgb la llevaba a 53 vs 24 en las filas altas).
        // PixelOffsetModeHighQuality como MenuBar.cs:362.
        self.canvas.clear(0, self.w, self.h);
        self.canvas.set_pixel_offset_high_quality();
        let rects = self.draw_bar(&self.canvas, clock, net, bat_pct, bat_online);
        self.ui.borrow_mut().rects = rects;
        self.present_at();
    }

    /// Cuerpo del repintado sobre un bitmap temporal (RenderSurface).
    fn draw_bar(
        &self,
        canvas: &Canvas,
        clock: String,
        net: bool,
        bat_pct: i32,
        bat_online: bool,
    ) -> HashMap<i32, (f32, f32, f32, f32)> {
        let rects = {
            let s = self.s;
            let (w, h) = (self.w as f32, self.h as f32);
            let cy = h / 2.0;
            let fg = if self.light {
                argb(255, 20, 20, 22)
            } else {
                argb(255, 245, 245, 247)
            };
            let dim = if self.light {
                argb(150, 20, 20, 22)
            } else {
                argb(160, 245, 245, 247)
            };
            const BOLD: &str = "Inter SemiBold";
            const REG: &str = "Inter";
            const ICON: &str = "Segoe MDL2 Assets";
            let fs = 13.0 * s;
            canvas.clear(0, self.w, self.h);
            // PixelOffsetMode.HighQuality (MenuBar.cs:362): sin él los
            // glifos se desplazan ~1 px respecto al original.
            canvas.set_pixel_offset_high_quality();
            let bg = if self.light {
                argb(190, 246, 246, 248)
            } else {
                argb(150, 18, 18, 22)
            };
            canvas.fill_rect(bg, 0, 0, self.w, self.h);
            if let Some(glass) = &self.glass {
                glass.draw(
                    canvas,
                    macdock_native::gdiplus::RectF {
                        x: 0.0,
                        y: 0.0,
                        width: w,
                        height: h,
                    },
                    0.0,
                    bg,
                );
            }
            let sheen = if self.light {
                argb(30, 255, 255, 255)
            } else {
                argb(14, 255, 255, 255)
            };
            canvas.fill_rect_f(sheen, 0.0, 0.0, w, h * 0.55);
            let shade = if self.light {
                argb(10, 0, 0, 0)
            } else {
                argb(30, 0, 0, 0)
            };
            canvas.fill_rect_f(shade, 0.0, h * 0.70, w, h * 0.30);
            if let Some(pen) = Pen::new(
                if self.light {
                    argb(30, 0, 0, 0)
                } else {
                    argb(40, 255, 255, 255)
                },
                (0.8 * s).max(1.0),
            ) {
                canvas
                    .graphics()
                    .draw_line_f(&pen, 0.0, h - 1.0, w, h - 1.0);
            }
            let mut rects: HashMap<i32, (f32, f32, f32, f32)> = HashMap::new();
            let mut x = 14.0 * s;
            if self.launcher_enabled {
                let r = (0.0, 0.0, 27.0 * s, h);
                rects.insert(PART_LAUNCHER, r);
                self.draw_hover(canvas, PART_LAUNCHER, r);
                let size = 2.1 * s;
                let gap = 3.8 * s;
                for row in -1..=1 {
                    for col in -1..=1 {
                        canvas.fill_ellipse_f(
                            fg,
                            r.2 / 2.0 + col as f32 * gap - size / 2.0,
                            cy + row as f32 * gap - size / 2.0,
                            size,
                            size,
                        );
                    }
                }
                x += r.2;
            }
            if !self.minimal {
                let lq = 5.5 * s;
                let lg = 1.4 * s;
                let ly = cy - lq - lg / 2.0;
                let r = (x - 8.0 * s, 0.0, lq * 2.0 + lg + 16.0 * s, h);
                rects.insert(PART_LOGO, r);
                self.draw_hover(canvas, PART_LOGO, r);
                for (dx, dy) in [
                    (0.0, 0.0),
                    (lq + lg, 0.0),
                    (0.0, lq + lg),
                    (lq + lg, lq + lg),
                ] {
                    canvas.fill_rect_f(fg, x + dx, ly + dy, lq, lq);
                }
                x += lq * 2.0 + lg + 20.0 * s;
                let (an_w, an_h) = canvas.measure_text_named(&self.app_name, BOLD, fs);
                let r = (x - 8.0 * s, 0.0, an_w + 16.0 * s, h);
                rects.insert(PART_APP, r);
                self.draw_hover(canvas, PART_APP, r);
                canvas.draw_text_named_point(&self.app_name, BOLD, fs, x, cy - an_h / 2.0, fg);
                x += an_w + 16.0 * s;
            }
            let mut rx = w - 14.0 * s;
            let (cs_w, cs_h) = canvas.measure_text_named(&clock, REG, fs);
            rx -= cs_w;
            let r = (rx - 8.0 * s, 0.0, cs_w + 16.0 * s, h);
            rects.insert(PART_CLOCK, r);
            self.draw_hover(canvas, PART_CLOCK, r);
            canvas.draw_text_named_point(&clock, REG, fs, rx, cy - cs_h / 2.0, fg);
            rx -= 16.0 * s;
            // Icono del Centro de Control (dos píldoras con punto).
            let cc_w = 15.0 * s;
            let cc_h = 12.0 * s;
            rx -= cc_w;
            let r = (rx - 6.0 * s, 0.0, cc_w + 12.0 * s, h);
            rects.insert(PART_CC, r);
            self.draw_hover(canvas, PART_CC, r);
            self.draw_cc_icon(canvas, rx, cy - cc_h / 2.0, cc_w, cc_h, fg);
            rx -= 16.0 * s;
            if bat_pct >= 0 {
                let pt = format!("{bat_pct}%");
                let bw = 22.0 * s;
                let bh = 11.0 * s;
                rx -= bw + 2.0 * s;
                let by = cy - bh / 2.0;
                let (pts_w, pts_h) = canvas.measure_text_named(&pt, REG, fs);
                let text_x = rx - (pts_w + 3.0 * s);
                let r = (text_x - 6.0 * s, 0.0, pts_w + bw + 18.0 * s, h);
                rects.insert(PART_BATTERY, r);
                self.draw_hover(canvas, PART_BATTERY, r);
                if let Some(pen) = Pen::new(dim, (1.1 * s).max(1.0)) {
                    canvas.stroke_rounded_rect(
                        dim,
                        (1.1 * s).max(1.0),
                        RectF {
                            x: rx,
                            y: by,
                            width: bw,
                            height: bh,
                        },
                        3.0 * s,
                    );
                    let _ = pen;
                }
                canvas.fill_rect_f(dim, rx + bw + 0.8 * s, cy - 2.2 * s, 1.6 * s, 4.4 * s);
                let fill = if bat_pct <= 20 {
                    argb(255, 255, 69, 58)
                } else if bat_online {
                    argb(255, 52, 199, 89)
                } else {
                    fg
                };
                let pct01 = bat_pct as f32 / 100.0;
                canvas.fill_rounded_rect(
                    fill,
                    RectF {
                        x: rx + 2.0 * s,
                        y: by + 2.0 * s,
                        width: ((bw - 4.0 * s) * pct01).max(1.5 * s),
                        height: bh - 4.0 * s,
                    },
                    1.5 * s,
                );
                rx = text_x;
                canvas.draw_text_named_point(&pt, REG, fs, rx, cy - pts_h / 2.0, fg);
                rx -= 18.0 * s;
            }
            let (vs_w, vs_h) = canvas.measure_text_named("\u{E767}", ICON, fs);
            rx -= vs_w;
            let r = (rx - 6.0 * s, 0.0, vs_w + 12.0 * s, h);
            rects.insert(PART_VOLUME, r);
            self.draw_hover(canvas, PART_VOLUME, r);
            canvas.draw_text_named_point("\u{E767}", ICON, fs, rx, cy - vs_h / 2.0, fg);
            rx -= 16.0 * s;
            let (ws_w, ws_h) = canvas.measure_text_named("\u{E701}", ICON, fs);
            rx -= ws_w;
            let r = (rx - 6.0 * s, 0.0, ws_w + 12.0 * s, h);
            rects.insert(PART_WIFI, r);
            self.draw_hover(canvas, PART_WIFI, r);
            canvas.draw_text_named_point(
                "\u{E701}",
                ICON,
                fs,
                rx,
                cy - ws_h / 2.0,
                if net { fg } else { dim },
            );
            if !net {
                if let Some(pen) = Pen::new(dim, 1.4 * s) {
                    canvas.graphics().draw_line_f(
                        &pen,
                        rx,
                        cy + ws_h / 3.0,
                        rx + ws_w,
                        cy - ws_h / 3.0,
                    );
                }
            }
            rx -= 16.0 * s;
            let (tr_w, tr_h) = canvas.measure_text_named("\u{E70E}", ICON, fs);
            rx -= tr_w;
            let r = (rx - 6.0 * s, 0.0, tr_w + 12.0 * s, h);
            rects.insert(PART_TRAY, r);
            self.draw_hover(canvas, PART_TRAY, r);
            let dy = if self.tray_frame.alpha == 0 {
                0
            } else {
                self.tray_frame.dy
            };
            canvas.draw_text_named_point("\u{E70E}", ICON, fs, rx, cy - tr_h / 2.0 + dy as f32, fg);
            rx -= 24.0 * s;
            if !self.minimal
                && !self.title.is_empty()
                && self.title != self.app_name
                && rx - x > 80.0 * s
            {
                let max_w = (rx - x).min(w * 0.45);
                let (_tw, reg_h) = canvas.measure_text_named("Ag", REG, fs);
                canvas.draw_text_named_default(
                    &self.title,
                    REG,
                    fs,
                    RectF {
                        x,
                        y: cy - reg_h / 2.0 - 1.0,
                        width: max_w,
                        height: reg_h + 2.0,
                    },
                    dim,
                    false,
                    false,
                    true,
                );
            }
            rects
        };
        rects
    }

    fn draw_cc_icon(&self, canvas: &Canvas, x: f32, y: f32, w: f32, h: f32, fg: u32) {
        let s = self.s;
        let ph = h * 0.42;
        let width = (1.15 * s).max(1.0);
        canvas.stroke_rounded_rect(
            fg,
            width,
            RectF {
                x,
                y,
                width: w,
                height: ph,
            },
            ph / 2.0,
        );
        canvas.stroke_rounded_rect(
            fg,
            width,
            RectF {
                x,
                y: y + h - ph,
                width: w,
                height: ph,
            },
            ph / 2.0,
        );
        let d = ph - 1.6 * s;
        canvas.fill_ellipse_f(fg, x + w - d - 0.8 * s, y + 0.8 * s, d, d);
        canvas.fill_ellipse_f(fg, x + 0.8 * s, y + h - ph + 0.8 * s, d, d);
    }

    /// `MenuBar.UpdateActive`: nombre/título de la ventana en primer plano.
    pub fn update_active(&mut self) {
        let h = win32::foreground_window();
        if h == 0 || h == self.window.hwnd() {
            return;
        }
        let pid = win32::window_process_id(h);
        if pid == 0 || pid == std::process::id() {
            return;
        }
        let cls = win32::class_name(h);
        match cls.as_str() {
            "Shell_TrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "#32768"
            | "TopLevelWindowForOverflowXamlIsland"
            | "NotifyIconOverflowWindow" => return,
            _ => {}
        }
        self.fg_wnd = h;
        let (app, title) = if cls == "Progman" || cls == "WorkerW" {
            ("Escritorio".to_string(), String::new())
        } else {
            let path = win32::process_path(pid).unwrap_or_default();
            let title = win32::window_text(h);
            if path.to_lowercase().ends_with("\\explorer.exe") {
                ("Explorador".into(), title)
            } else {
                (self.nice_name(&path), title)
            }
        };
        if app != self.app_name || title != self.title {
            self.app_name = app;
            self.title = title;
            self.redraw(false);
        }
    }

    fn nice_name(&mut self, path: &str) -> String {
        if path.is_empty() {
            return "App".into();
        }
        if let Some(n) = self.name_cache.get(path) {
            return n.clone();
        }
        let mut n = std::path::Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "App".into());
        if let Some(desc) = win32::file_description(path) {
            if desc.chars().count() < 40 {
                n = desc;
            }
        }
        self.name_cache.insert(path.to_string(), n.clone());
        n
    }

    /// Oculta/muestra a pantalla completa (`SetFull`).
    pub fn set_full(&mut self, full: bool) {
        if full == self.full {
            return;
        }
        self.full = full;
        if full {
            win32::show_window(self.window.hwnd(), 0);
        } else if self.auto_hide {
            self.slide = 1.0;
            self.slide_target = 1.0;
            if !self.auto_hidden {
                self.finish_hide();
            }
        } else {
            self.auto_hidden = false;
            self.slide = 0.0;
            self.slide_target = 0.0;
            self.register_appbar();
            win32::show_window(self.window.hwnd(), 8);
            self.update_active();
            self.redraw(true);
        }
    }

    fn finish_hide(&mut self) {
        if self.auto_hidden {
            return;
        }
        self.auto_hidden = true;
        self.auto_leave = None;
        self.slide = 1.0;
        self.slide_target = 1.0;
        self.unregister_appbar();
        win32::show_window(self.window.hwnd(), 0);
    }

    fn show_auto(&mut self) {
        if self.full {
            return;
        }
        self.auto_leave = None;
        let was_hidden = self.auto_hidden;
        if !was_hidden && self.slide_target == 0.0 && self.slide == 0.0 {
            return;
        }
        self.auto_hidden = false;
        self.register_appbar();
        win32::show_window(self.window.hwnd(), 8);
        if was_hidden || self.slide >= 1.0 {
            self.slide = 1.0;
            self.present_at();
            self.update_active();
            self.redraw(true);
        }
        self.slide_target = 0.0;
    }

    /// `MenuBar.AutoTick` con el cursor y los límites del monitor.
    fn auto_tick(&mut self, cursor: (i32, i32)) {
        if !self.auto_hide {
            if self.auto_hidden || self.slide_target > 0.0 || self.slide > 0.0 {
                self.show_auto();
            }
            return;
        }
        if self.full {
            return;
        }
        let in_x = cursor.0 >= self.x && cursor.0 < self.x + self.w;
        let at_top = in_x && cursor.1 <= self.y + 1;
        let on_bar = !self.auto_hidden
            && in_x
            && cursor.1 >= self.y
            && cursor.1 <= self.y + self.h + (4.0 * self.s) as i32;
        if self.auto_hidden {
            if at_top {
                self.show_auto();
            }
            return;
        }
        if at_top || on_bar {
            self.auto_leave = None;
            if self.slide_target > 0.0 {
                self.show_auto();
            }
            return;
        }
        let leave = *self.auto_leave.get_or_insert_with(Instant::now);
        if leave.elapsed().as_millis() > 500 {
            self.slide_target = 1.0;
        }
    }

    /// `Dock.FixUnderMenuBar`: baja la ventana en primer plano que quede
    /// bajo la barra (una vez por ventana/posición).
    fn fix_under_menubar(&mut self) {
        if self.full || self.auto_hidden {
            return;
        }
        let due = self
            .last_fix
            .map(|t| t.elapsed().as_secs() >= 2)
            .unwrap_or(true);
        if !due {
            return;
        }
        self.last_fix = Some(Instant::now());
        let h = win32::foreground_window();
        if h == 0 || win32::is_iconic(h) || win32::is_zoomed(h) {
            return;
        }
        let pid = win32::window_process_id(h);
        if pid == 0 || pid == std::process::id() {
            return;
        }
        let cls = win32::class_name(h);
        match cls.as_str() {
            "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow" => return,
            _ => {}
        }
        let style = win32::get_window_long_ptr(h, -16) as u32;
        if style & 0x0004_0000 == 0 && style & 0x00C0_0000 == 0 {
            return;
        }
        let r = dwm::dwm_get_window_attribute_rect(h, 9).or_else(|| win32::get_window_rect(h));
        let Some(r) = r else {
            return;
        };
        let (wl, wt, ww, wh, _scale) = crate::primary_work();
        if r.top >= wt - 2 || r.left > self.x + 2 || r.right < self.x + self.w - 2 {
            return;
        }
        let key = format!("{h}|{}|{}", r.top, r.bottom);
        if !self.fixed_once.insert(key) {
            return;
        }
        win32::set_window_pos(h, 0, wl, wt, ww, wh, 0x0004 | 0x0010);
    }

    fn handle_click(&mut self, part: i32) -> Option<MenuRequest> {
        if opens_control_center(part) {
            self.centro_anchor_ov = None;
            self.ui.borrow_mut().open_centro = true;
            return None;
        }
        match part {
            PART_CLOCK => {
                // N.PressKeys(0x5B, 0x4E): notificaciones y calendario.
                win32::press_keys(&[0x5B, 0x4E]);
            }
            PART_LOGO => return Some(self.system_menu_at(self.menu_anchor(PART_LOGO))),
            PART_APP if self.fg_wnd != 0 && self.app_name != "Escritorio" => {
                return Some(MenuRequest::App {
                    anchor: self.menu_anchor(PART_APP),
                    hwnd: self.fg_wnd,
                    light: self.light,
                });
            }
            PART_LAUNCHER => {
                self.ui.borrow_mut().open_launcher = true;
            }
            PART_TRAY => {
                // Ancla del juez: (X + (int)(rTray.Left + rTray.Width / 2), Y + H).
                let anchor = self
                    .ui
                    .borrow()
                    .rects
                    .get(&PART_TRAY)
                    .map(|r| (self.x + (r.0 + r.2 / 2.0) as i32, self.y + self.h));
                if let Some(a) = anchor {
                    self.ui.borrow_mut().open_tray = Some(a);
                }
            }
            _ => {}
        }
        None
    }

    fn menu_anchor(&self, part: i32) -> (i32, i32) {
        let rx = self
            .ui
            .borrow()
            .rects
            .get(&part)
            .map(|r| self.x + r.0 as i32)
            .unwrap_or(self.x);
        (rx, self.y + self.h)
    }

    /// Menú del sistema en una posición absoluta (logo de la barra o icono del Dock).
    pub(crate) fn system_menu_at(&self, anchor: (i32, i32)) -> MenuRequest {
        MenuRequest::System {
            anchor,
            compact: self.compact_system_menu,
            light: self.light,
        }
    }

    /// Reaplica los ajustes que el original cambia en caliente.
    pub fn apply_config(&mut self, cfg: &Config) {
        self.set_glass(cfg);
        self.minimal = cfg.barra_minima;
        self.compact_system_menu = cfg.menu_sistema_compacto;
        self.auto_hide = cfg.menu_bar_auto_hide;
        self.clock12 = cfg.clock12h;
        self.launcher_enabled = cfg.lanzador_en_barra;
    }

    pub(crate) fn set_light(&mut self, light: bool) {
        self.light = light;
        self.last_key.clear();
    }

    pub(crate) fn do_system_action(&mut self, action: SystemAction) {
        match action {
            SystemAction::TaskManager => {
                macdock_native::shell_execute_open(std::path::Path::new("taskmgr.exe"));
            }
            SystemAction::StartMenu => win32::press_keys(&[0x5B]),
            SystemAction::About => {
                macdock_native::shell_execute_open(std::path::Path::new("ms-settings:about"));
            }
            SystemAction::ControlCenter => {
                self.centro_anchor_ov = Some((
                    self.x + (200.0 * self.s) as i32,
                    self.y + self.h + (6.0 * self.s) as i32,
                ));
                self.ui.borrow_mut().open_centro = true;
            }
            SystemAction::WindowsSettings => {
                macdock_native::shell_execute_open(std::path::Path::new("ms-settings:"));
            }
            SystemAction::AppSettings => self.ui.borrow_mut().open_settings = true,
            SystemAction::Power(kind) => {
                crate::power_ui::request(kind);
            }
        }
    }

    /// ¿Se pidió abrir el Centro (clic en CC/Wi-Fi/Vol/Bat o menú)? Lo consume el Dock.
    pub fn take_open_centro(&mut self) -> bool {
        std::mem::take(&mut self.ui.borrow_mut().open_centro)
    }

    /// ¿Se pidió el Lanzador (clic en el icono de cuadrícula)?
    pub fn take_open_launcher(&mut self) -> bool {
        let mut u = self.ui.borrow_mut();
        let v = u.open_launcher;
        u.open_launcher = false;
        v
    }

    /// Ancla del clic en la bandeja (`ShowTray` del juez); la consume el Dock.
    pub fn take_tray_anchor(&mut self) -> Option<(i32, i32)> {
        self.ui.borrow_mut().open_tray.take()
    }

    /// ¿Se pidió abrir Ajustes desde el menú del sistema?
    pub fn take_open_settings(&mut self) -> bool {
        let mut u = self.ui.borrow_mut();
        let v = u.open_settings;
        u.open_settings = false;
        v
    }

    pub(crate) fn take_volume_wheel(&mut self) -> (u32, i32) {
        let delta = std::mem::take(&mut self.ui.borrow_mut().wheel_on_app);
        let pid = if delta != 0 {
            win32::window_process_id(self.fg_wnd)
        } else {
            0
        };
        (pid, delta)
    }

    /// Ancla del Centro desde la MenuBar (MenuBar.cs:551).
    pub fn centro_anchor(&self) -> (i32, i32) {
        if let Some(a) = self.centro_anchor_ov {
            return a;
        }
        (
            self.x + self.w - (12.0 * self.s) as i32,
            self.y + self.h + (6.0 * self.s) as i32,
        )
    }

    /// Un paso: hover/clic, app activa, auto-ocultación, deslizamiento,
    /// `FixUnderMenuBar` (2 s) y repintado si cambió la clave.
    pub(crate) fn tick(
        &mut self,
        cursor: (i32, i32),
        tray_active: bool,
        animate_tray: bool,
    ) -> Option<MenuRequest> {
        if let Some(glass) = &mut self.glass {
            let rect = (!self.full && !self.auto_hidden && self.slide == 0.0).then_some(
                macdock_native::Rect {
                    left: self.x,
                    top: self.y,
                    right: self.x + self.w,
                    bottom: self.y + self.h,
                },
            );
            if glass.tick(rect) {
                self.redraw(true);
            }
        }
        if self.full {
            return None;
        }
        let (hover, click) = {
            let u = self.ui.borrow();
            (u.hover, u.click)
        };
        self.hover_part = hover;
        let emphasize = hover == PART_TRAY || tray_active || click == Some(PART_TRAY);
        if !animate_tray {
            self.tray_motion.snap(emphasize);
        } else if emphasize != self.tray_emphasized {
            self.tray_motion.target(emphasize);
        }
        self.tray_emphasized = emphasize;
        self.tray_frame = self.tray_motion.frame();
        let menu = click.and_then(|part| {
            self.ui.borrow_mut().click = None;
            self.handle_click(part)
        });
        self.update_active();
        self.auto_tick(cursor);
        if self.slide != self.slide_target {
            self.slide += (self.slide_target - self.slide) * 0.34;
            if (self.slide_target - self.slide).abs() < 0.01 {
                self.slide = self.slide_target;
            }
            if self.slide >= 1.0 && self.slide_target >= 1.0 {
                self.finish_hide();
            } else {
                self.present_at();
            }
        }
        self.fix_under_menubar();
        self.redraw(false);
        menu
    }

    /// Un disparo al siguiente cambio visible: 16 ms deslizando; el
    /// minuto del reloj; con auto-ocultación, sondeo del cursor a
    /// 250 ms (sin evento de ratón global que lo sustituya) y el plazo
    /// de salida de 500 ms.
    pub fn wake_ms(&self) -> Option<u64> {
        if self.full {
            return None;
        }
        let mut best: Option<u64> = None;
        let mut consider = |v: u64| {
            best = Some(best.map_or(v, |b| b.min(v)));
        };
        if let Some(wake) = self.glass.as_ref().and_then(|glass| glass.wake()) {
            consider(wake);
        }
        if let Some(wake) = self.tray_motion.wake() {
            consider(u64::from(wake));
        }
        if self.slide != self.slide_target {
            consider(16);
        }
        if self.auto_hide {
            if let Some(t) = self.auto_leave {
                consider((500u128.saturating_sub(t.elapsed().as_millis())) as u64);
            } else {
                consider(250);
            }
        }
        if !self.auto_hidden {
            let (_, _, _, _, _, sec, _) = win32::local_time();
            let ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_millis())
                .unwrap_or(0);
            consider(ms_to_next_minute(sec as i32, ms));
        }
        best.map(|v| v.max(1))
    }

    fn set_glass(&mut self, cfg: &Config) {
        crate::glass_engine::Layer::apply(
            &mut self.glass,
            cfg,
            macdock_core::glass::Surface::Bar,
            self.window.hwnd(),
        );
    }
}

fn opens_control_center(part: i32) -> bool {
    matches!(part, PART_WIFI | PART_VOLUME | PART_BATTERY | PART_CC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_clicks_open_control_center_home() {
        assert_eq!(
            [PART_WIFI, PART_VOLUME, PART_BATTERY, PART_CC, PART_CLOCK].map(opens_control_center),
            [true, true, true, true, false],
        );
    }

    #[test]
    fn clock_text_shape() {
        let t = clock_text(false);
        // "dom 1 ene   09:05" (día/mes variables, forma fija con 3 espacios).
        assert!(t.contains("   "), "tres espacios antes de la hora: {t}");
        assert_eq!(t.matches(' ').count(), 5, "forma: {t}");
    }

    #[test]
    fn tmp_stale_tracks_size() {
        assert!(tmp_stale(None, 1920, 32));
        let _token = macdock_native::gdiplus::Token::start().expect("gdi+");
        let img = macdock_native::gdiplus::BitmapImage::new_pargb_allocated(1920, 32)
            .expect("bitmap temporal");
        assert!(!tmp_stale(Some(&img), 1920, 32));
        assert!(tmp_stale(Some(&img), 1280, 32));
        assert!(tmp_stale(Some(&img), 1920, 40));
    }

    #[test]
    fn bar_height_rounds() {
        // Math.Round de .NET es bancario: 32,5 → 32 (como el original).
        assert_eq!(bar_height(1.25), 32);
        assert_eq!(bar_height(1.0), 26);
    }

    fn labels<T>(entries: &[(Option<T>, CtxItem)]) -> Vec<&str> {
        entries.iter().map(|e| e.1.label.as_str()).collect()
    }

    #[test]
    fn system_menu_full_matches_judge() {
        let e = system_menu_entries(false, true, true);
        assert_eq!(
            labels(&e),
            vec![
                "Menú Inicio",
                "Acerca de este equipo",
                "",
                "Centro de Control...",
                "Configuración",
                "Administrador de tareas",
                "",
                "Ajustes de EDRIONYX...",
                "",
                "Suspender",
                "Reiniciar...",
                "Apagar...",
                "",
                "Bloquear pantalla",
                "Cerrar sesión...",
            ]
        );
        let idx = e.iter().position(|x| x.1.label == "Suspender").unwrap();
        assert!(e[idx].1.enabled);
        assert_eq!(e[idx].0, Some(SystemAction::Power(PowerKind::Suspend)));
        let no_susp = system_menu_entries(false, false, true);
        assert!(!no_susp[idx].1.enabled);
        let no_set = system_menu_entries(false, true, false);
        assert!(!labels(&no_set).contains(&"Ajustes de EDRIONYX..."));
    }

    #[test]
    fn system_menu_compact_matches_judge() {
        let e = system_menu_entries(true, true, true);
        assert_eq!(
            labels(&e),
            vec![
                "Administrador de tareas",
                "",
                "Ajustes de EDRIONYX...",
                "",
                "Suspender",
                "Reiniciar...",
                "Apagar...",
                "",
                "Bloquear pantalla",
                "Cerrar sesión...",
            ]
        );
        let sin = system_menu_entries(true, true, false);
        assert_eq!(
            labels(&sin),
            vec![
                "Administrador de tareas",
                "",
                "Suspender",
                "Reiniciar...",
                "Apagar...",
                "",
                "Bloquear pantalla",
                "Cerrar sesión...",
            ]
        );
    }

    #[test]
    fn app_menu_zoom_label() {
        let e = app_menu_entries(false);
        assert_eq!(
            labels(&e),
            vec!["Minimizar", "Maximizar", "", "Cerrar ventana"]
        );
        let z = app_menu_entries(true);
        assert_eq!(z[1].1.label, "Restaurar tamaño");
        assert_eq!(z[1].0, Some(AppAction::ToggleZoom));
    }
}
