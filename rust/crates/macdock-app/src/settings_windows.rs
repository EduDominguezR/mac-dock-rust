//! Sección «Windows y energía» de Ajustes (`WindowsPreferences.cs`):
//! Plan activo y valores de solo lectura; los cambios se hacen desde
//! los enlaces a Preferencias de Windows.

use crate::windows_tuning_backend::{
    active_plan_label, open_windows_preference, NativeTuningBackend, PREFERENCE_GROUPS,
    PREFERENCE_LINKS,
};
use macdock_installer::windows_tuning::{
    State, WindowsTuning, CPU, EXTENSIONS, LID, OPTIONS, SAVER,
};
use macdock_native::gdiplus::RectF;
use macdock_render::canvas::{Canvas, FontKind};
use std::path::Path;

pub const SECTION_INDEX: usize = 8;
const TOP: f32 = 56.0;
const CARD_PAD: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindowsHit {
    Battery(bool),
    NumericFocus(usize),
    NumericStep(usize, i32),
    ChoiceCycle(usize),
    Apply(usize),
    Restore(usize),
    Link(usize),
}

pub struct WindowsUi {
    pub battery: bool,
    pub states: Vec<State>,
    pub plan_label: String,
    pub load_error: Option<String>,
    pub status: String,
    pub link_status: String,
    pub scroll: f32,
    pub drafts: Vec<Option<u32>>,
    pub focus: Option<usize>,
    pub edit_text: String,
    pub confirm_restore: Option<usize>,
    pub loaded: bool,
    read_only: bool,
    tuning: WindowsTuning,
}

fn choice_values(state: &State) -> Vec<u32> {
    if state.id == LID {
        (0..3u32)
            .filter(|i| state.lid_actions & (1i32 << *i) != 0)
            .collect()
    } else {
        vec![0, 1]
    }
}

fn choice_label(state: &State, value: Option<u32>) -> String {
    match value {
        Some(v) if state.id == LID => match v {
            0 => "No hacer nada".to_string(),
            1 => "Suspender".to_string(),
            2 => "Hibernar".to_string(),
            _ => "Seleccionar".to_string(),
        },
        Some(0) => "Mostrar".to_string(),
        Some(1) => "Ocultar".to_string(),
        _ => "Seleccionar".to_string(),
    }
}

fn numeric_max(id: usize) -> u32 {
    if id == CPU || id == SAVER {
        100
    } else {
        u32::MAX
    }
}

impl WindowsUi {
    pub fn new(data_dir: &str) -> Self {
        let tuning = WindowsTuning::new(Path::new(data_dir), NativeTuningBackend);
        let mut ui = Self::with_tuning(tuning);
        ui.read_only = true;
        ui.status = "Solo lectura. Para cambiar un valor, abre Configuración de Windows.".into();
        ui
    }

    pub fn with_tuning(tuning: WindowsTuning) -> Self {
        Self {
            battery: true,
            states: Vec::new(),
            plan_label: "Leyendo el plan activo.".to_string(),
            load_error: None,
            status: "Sin cambios de esta página en esta sesión.".to_string(),
            link_status: "Abre Configuración. EDRIONYX no cambia estos ajustes por su cuenta."
                .to_string(),
            scroll: 0.0,
            drafts: Vec::new(),
            focus: None,
            edit_text: String::new(),
            confirm_restore: None,
            loaded: false,
            read_only: false,
            tuning,
        }
    }

    /// `refresh` del juez: relee los siete estados para el modo activo.
    pub fn refresh(&mut self) {
        match self.tuning.read_states(self.battery) {
            Ok(states) => {
                let plan = states.first().map(|s| s.plan.as_str()).unwrap_or("");
                self.plan_label = active_plan_label(plan);
                self.load_error = None;
                self.drafts = states
                    .iter()
                    .map(|state| {
                        if state.id == LID || state.id == EXTENSIONS {
                            state.value.filter(|v| choice_values(state).contains(v))
                        } else {
                            state.value
                        }
                    })
                    .collect();
                self.states = states;
            }
            Err(error) => {
                self.plan_label = "No se pudo completar la lectura del plan.".to_string();
                self.load_error = Some(format!("No se pudieron leer estos ajustes. {error}"));
                self.states.clear();
                self.drafts.clear();
            }
        }
        self.loaded = true;
        self.focus = None;
        self.edit_text.clear();
    }

    pub fn set_battery(&mut self, battery: bool) {
        self.commit_edit();
        self.battery = battery;
        self.scroll = 0.0;
        self.refresh();
    }

    pub fn commit_edit(&mut self) {
        let Some(id) = self.focus.take() else {
            return;
        };
        if let Ok(number) = self.edit_text.trim().parse::<i64>() {
            let value = number.clamp(0, numeric_max(id) as i64) as u32;
            if let Some(slot) = self.drafts.get_mut(id) {
                *slot = Some(value);
            }
        }
        self.edit_text.clear();
    }

    pub fn type_char(&mut self, c: char) {
        if self.focus.is_some() && c.is_ascii_digit() && self.edit_text.len() < 10 {
            if self.edit_text == "0" {
                self.edit_text.clear();
            }
            self.edit_text.push(c);
        }
    }

    pub fn backspace(&mut self) {
        if self.focus.is_some() {
            self.edit_text.pop();
        }
    }

    pub fn step_focused(&mut self, direction: i32) {
        let Some(id) = self.focus else {
            return;
        };
        let parsed = self
            .edit_text
            .trim()
            .parse::<i64>()
            .unwrap_or_else(|_| self.drafts.get(id).copied().flatten().unwrap_or(0) as i64);
        let max = numeric_max(id) as i64;
        let next = (parsed + direction as i64).clamp(0, max) as u32;
        if let Some(slot) = self.drafts.get_mut(id) {
            *slot = Some(next);
        }
        self.edit_text = next.to_string();
    }

    fn step(&mut self, id: usize, direction: i32) {
        let current = self.drafts.get(id).copied().flatten().unwrap_or(0) as i64;
        let max = numeric_max(id) as i64;
        let next = (current + direction as i64).clamp(0, max) as u32;
        if let Some(slot) = self.drafts.get_mut(id) {
            *slot = Some(next);
        }
    }

    fn cycle_choice(&mut self, id: usize) {
        let Some(state) = self.states.get(id) else {
            return;
        };
        let values = choice_values(state);
        if values.is_empty() {
            return;
        }
        let current = self.drafts.get(id).copied().flatten();
        let next = match current.and_then(|v| values.iter().position(|x| *x == v)) {
            Some(pos) => values[(pos + 1) % values.len()],
            None => values[0],
        };
        if let Some(slot) = self.drafts.get_mut(id) {
            *slot = Some(next);
        }
    }

    fn apply(&mut self, id: usize, restore: bool) {
        let Some(state) = self.states.get(id).cloned() else {
            return;
        };
        let value = if restore {
            None
        } else {
            self.drafts.get(id).copied().flatten()
        };
        self.status = match self.tuning.change(&state, value, restore) {
            Ok(()) => {
                if restore {
                    "Valor original restaurado.".to_string()
                } else {
                    "Valor confirmado por Windows.".to_string()
                }
            }
            Err(message) => message,
        };
        self.refresh();
    }

    pub fn confirm_restore_pending(&mut self, yes: bool) {
        let Some(id) = self.confirm_restore.take() else {
            return;
        };
        if yes {
            self.apply(id, true);
        }
    }

    pub fn click(&mut self, hit: WindowsHit) {
        if self.read_only && !matches!(hit, WindowsHit::Battery(_) | WindowsHit::Link(_)) {
            return;
        }
        match hit {
            WindowsHit::Battery(battery) => self.set_battery(battery),
            WindowsHit::NumericFocus(id) => {
                if self.focus != Some(id) {
                    self.commit_edit();
                    let available = self
                        .states
                        .get(id)
                        .map(|s| s.unavailable.is_none())
                        .unwrap_or(false);
                    if available && id != LID && id != EXTENSIONS {
                        self.focus = Some(id);
                        self.edit_text = self
                            .drafts
                            .get(id)
                            .copied()
                            .flatten()
                            .unwrap_or(0)
                            .to_string();
                    }
                }
            }
            WindowsHit::NumericStep(id, direction) => {
                self.commit_edit();
                self.step(id, direction);
            }
            WindowsHit::ChoiceCycle(id) => {
                self.commit_edit();
                self.cycle_choice(id);
            }
            WindowsHit::Apply(id) => {
                self.commit_edit();
                self.apply(id, false);
            }
            WindowsHit::Restore(id) => {
                self.commit_edit();
                self.confirm_restore = Some(id);
            }
            WindowsHit::Link(_) => {}
        }
    }

    /// `OpenWindowsPreference` + mensajes de `linkStatus` del juez.
    pub fn click_link(&mut self, idx: usize, launch: &mut dyn FnMut(&str) -> bool) {
        let Some(&(_, uri)) = PREFERENCE_LINKS.get(idx) else {
            return;
        };
        let mut fallback_ok = true;
        let opened = open_windows_preference(uri, &mut |u| {
            let ok = launch(u);
            if u == "ms-settings:" && !ok {
                fallback_ok = false;
            }
            ok
        });
        if !opened {
            self.link_status = if fallback_ok {
                "Se abrió la página general de Configuración.".to_string()
            } else {
                "No se pudo abrir Configuración de Windows.".to_string()
            };
        }
    }
}

#[derive(Clone)]
enum ItemKind {
    Label(String),
    Sub(String),
    Heading(String),
    PlanLabel,
    Status,
    LinkStatus,
    Unavailable,
    SegBg,
    Battery(bool),
    Numeric { id: usize },
    Choice { id: usize },
    Apply { id: usize },
    Restore { id: usize },
    Link { idx: usize },
}

#[derive(Clone)]
struct Item {
    rect: RectF,
    kind: ItemKind,
}

struct Layout {
    cards: Vec<RectF>,
    items: Vec<Item>,
    content_h: f32,
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> RectF {
    RectF {
        x,
        y,
        width: width.max(1.0),
        height: height.max(1.0),
    }
}

fn contains(r: RectF, x: f32, y: f32) -> bool {
    x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

fn wrap_text(text: &str, max_width: f32, size_px: f32) -> Vec<String> {
    let max_chars = ((max_width / (size_px * 0.52)).floor() as usize).max(8);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut count = 0usize;
    for word in text.split_whitespace() {
        let len = word.chars().count();
        let extra = usize::from(!current.is_empty());
        if !current.is_empty() && count + extra + len > max_chars {
            lines.push(std::mem::take(&mut current));
            count = 0;
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        count += usize::from(count > 0) + len;
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn minus_rect(box_rect: RectF, s: f32) -> RectF {
    let w = 29.0 * s;
    rect(
        box_rect.x + box_rect.width - 2.0 * w,
        box_rect.y,
        w,
        box_rect.height,
    )
}

fn plus_rect(box_rect: RectF, s: f32) -> RectF {
    let w = 29.0 * s;
    rect(
        box_rect.x + box_rect.width - w,
        box_rect.y,
        w,
        box_rect.height,
    )
}

fn build_layout(ui: &WindowsUi, cx: f32, cw: f32, s: f32) -> Layout {
    let card_x = cx + 16.0 * s;
    let card_w = (cw - 32.0 * s).max(1.0);
    let inner_x = card_x + CARD_PAD * s;
    let inner_w = (card_w - 2.0 * CARD_PAD * s).max(1.0);
    let mut cards = Vec::new();
    let mut items = Vec::new();
    let mut y = 8.0 * s;

    // Tarjeta 1: Energía y batería, plan activo y estado.
    let c1_y = y;
    let c1_h = 102.0 * s;
    cards.push(rect(card_x, c1_y, card_w, c1_h));
    let mut iy = c1_y + CARD_PAD * s;
    let seg_w = (inner_w * 0.45).clamp(120.0 * s, 200.0 * s).min(inner_w);
    let seg = rect(inner_x + inner_w - seg_w, iy, seg_w, 32.0 * s);
    items.push(Item {
        rect: rect(
            inner_x,
            iy + 7.0 * s,
            (inner_w - seg_w - 8.0 * s).max(1.0),
            20.0 * s,
        ),
        kind: ItemKind::Label("Energía y batería".to_string()),
    });
    items.push(Item {
        rect: seg,
        kind: ItemKind::SegBg,
    });
    let half = seg.width / 2.0;
    items.push(Item {
        rect: rect(seg.x, seg.y, half, seg.height),
        kind: ItemKind::Battery(false),
    });
    items.push(Item {
        rect: rect(seg.x + half, seg.y, half, seg.height),
        kind: ItemKind::Battery(true),
    });
    iy += 32.0 * s + 4.0 * s;
    items.push(Item {
        rect: rect(inner_x, iy, inner_w, 20.0 * s),
        kind: ItemKind::PlanLabel,
    });
    iy += 22.0 * s;
    items.push(Item {
        rect: rect(inner_x, iy, inner_w, 20.0 * s),
        kind: ItemKind::Status,
    });
    y = c1_y + c1_h + 14.0 * s;

    // Tarjeta 2: siete ajustes de Windows.
    let c2_y = y;
    let mut iy = c2_y + CARD_PAD * s;
    let mut tmp: Vec<Item> = Vec::new();
    let left_w = (inner_w * 0.59 - 8.0 * s).max(120.0 * s);
    let right_x = inner_x + inner_w * 0.59 + 6.0 * s;
    let right_w = (inner_x + inner_w - right_x).max(100.0 * s);
    if let Some(error) = &ui.load_error {
        for line in wrap_text(error, inner_w, 12.0 * s) {
            tmp.push(Item {
                rect: rect(inner_x, iy, inner_w, 16.0 * s),
                kind: ItemKind::Sub(line),
            });
            iy += 17.0 * s;
        }
        iy += 6.0 * s;
    }
    for state in &ui.states {
        let id = state.id;
        let opt = &OPTIONS[id];
        let mut title = opt.title.to_string();
        if id == CPU || id == SAVER {
            title.push_str(" (%)");
        }
        let block_y = iy;
        if let Some(unavailable) = &state.unavailable {
            tmp.push(Item {
                rect: rect(inner_x, block_y, left_w, 20.0 * s),
                kind: ItemKind::Label(title),
            });
            tmp.push(Item {
                rect: rect(right_x, block_y, right_w, 20.0 * s),
                kind: ItemKind::Unavailable,
            });
            let mut line_y = block_y + 22.0 * s;
            for line in wrap_text(unavailable, inner_w, 11.5 * s) {
                tmp.push(Item {
                    rect: rect(inner_x, line_y, inner_w, 15.0 * s),
                    kind: ItemKind::Sub(line),
                });
                line_y += 16.0 * s;
            }
            iy = line_y + 10.0 * s;
            continue;
        }
        tmp.push(Item {
            rect: rect(inner_x, block_y, left_w, 20.0 * s),
            kind: ItemKind::Label(title),
        });
        let draft = ui.drafts.get(id).copied().flatten();
        let mut note = opt.note.unwrap_or("").to_string();
        if id == LID && draft.is_none() {
            let current = state.value.map(|v| v.to_string()).unwrap_or_default();
            note.push_str(&format!(" Acción actual de Windows: {current}."));
        }
        if id == EXTENSIONS && draft.is_none() {
            note.push_str(" No hay un valor explícito en Windows.");
        }
        let mut line_y = block_y + 22.0 * s;
        for line in wrap_text(&note, left_w, 11.5 * s) {
            tmp.push(Item {
                rect: rect(inner_x, line_y, left_w, 15.0 * s),
                kind: ItemKind::Sub(line),
            });
            line_y += 16.0 * s;
        }
        let left_h = (line_y - block_y) + 4.0 * s;
        let editor_box = rect(right_x, block_y, right_w, 32.0 * s);
        if ui.read_only {
            let value = match state.value {
                Some(value) if id == LID || id == EXTENSIONS => choice_label(state, Some(value)),
                Some(value) if id == CPU || id == SAVER => format!("{value} %"),
                Some(value) => format!("{value} s"),
                None => "Sin valor configurado".into(),
            };
            tmp.push(Item {
                rect: editor_box,
                kind: ItemKind::Label(value),
            });
            iy = block_y + left_h.max(32.0 * s) + 14.0 * s;
            continue;
        }
        if id == LID || id == EXTENSIONS {
            tmp.push(Item {
                rect: editor_box,
                kind: ItemKind::Choice { id },
            });
        } else {
            tmp.push(Item {
                rect: editor_box,
                kind: ItemKind::Numeric { id },
            });
        }
        let btn_y = block_y + 32.0 * s + 6.0 * s;
        let gap = 6.0 * s;
        let btn_w = ((right_w - gap) / 2.0).max(50.0 * s);
        tmp.push(Item {
            rect: rect(right_x, btn_y, btn_w, 30.0 * s),
            kind: ItemKind::Apply { id },
        });
        if state.can_restore {
            tmp.push(Item {
                rect: rect(right_x + btn_w + gap, btn_y, btn_w, 30.0 * s),
                kind: ItemKind::Restore { id },
            });
        }
        let right_h = 32.0 * s + 6.0 * s + 30.0 * s;
        iy = block_y + left_h.max(right_h) + 14.0 * s;
    }
    let c2_h = (iy + CARD_PAD * s - c2_y).max(CARD_PAD * 2.0 * s);
    cards.push(rect(card_x, c2_y, card_w, c2_h));
    items.extend(tmp);
    y = c2_y + c2_h + 14.0 * s;

    // Tarjeta 3: Preferencias de Windows (12 enlaces en 3 grupos).
    let c3_y = y;
    let mut iy = c3_y + CARD_PAD * s;
    let mut tmp: Vec<Item> = Vec::new();
    tmp.push(Item {
        rect: rect(inner_x, iy, inner_w, 20.0 * s),
        kind: ItemKind::Label("Preferencias de Windows".to_string()),
    });
    iy += 24.0 * s;
    tmp.push(Item {
        rect: rect(inner_x, iy, inner_w, 18.0 * s),
        kind: ItemKind::LinkStatus,
    });
    iy += 22.0 * s;
    for (heading, indices) in PREFERENCE_GROUPS {
        tmp.push(Item {
            rect: rect(inner_x, iy, inner_w, 18.0 * s),
            kind: ItemKind::Heading(heading.to_string()),
        });
        iy += 22.0 * s;
        for &idx in indices {
            tmp.push(Item {
                rect: rect(
                    inner_x,
                    iy + 5.0 * s,
                    (inner_w * 0.65 - 8.0 * s).max(1.0),
                    20.0 * s,
                ),
                kind: ItemKind::Label(PREFERENCE_LINKS[idx].0.to_string()),
            });
            let bw = (inner_w * 0.35 - 4.0 * s).max(60.0 * s);
            tmp.push(Item {
                rect: rect(inner_x + inner_w - bw, iy, bw, 30.0 * s),
                kind: ItemKind::Link { idx },
            });
            iy += 36.0 * s;
        }
        iy += 6.0 * s;
    }
    let c3_h = (iy + CARD_PAD * s - c3_y).max(CARD_PAD * 2.0 * s);
    cards.push(rect(card_x, c3_y, card_w, c3_h));
    items.extend(tmp);
    y = c3_y + c3_h + 10.0 * s;

    Layout {
        cards,
        items,
        content_h: y,
    }
}

pub fn max_scroll(ui: &WindowsUi, cw: f32, height: i32, s: f32) -> f32 {
    let layout = build_layout(ui, 0.0, cw, s);
    let avail = (height as f32 - (TOP + 16.0) * s).max(1.0);
    (layout.content_h - avail).max(0.0)
}

pub fn hit_test(
    ui: &WindowsUi,
    px: f32,
    py: f32,
    cx: f32,
    cw: f32,
    height: i32,
    s: f32,
) -> Option<WindowsHit> {
    let view_top = TOP * s;
    if py < view_top || py >= height as f32 - 16.0 * s {
        return None;
    }
    let content_y = py - view_top + ui.scroll;
    let layout = build_layout(ui, cx, cw, s);
    for item in layout.items.iter().rev() {
        if !contains(item.rect, px, content_y) {
            continue;
        }
        match &item.kind {
            ItemKind::Battery(battery) => return Some(WindowsHit::Battery(*battery)),
            ItemKind::Numeric { id } => {
                if contains(minus_rect(item.rect, s), px, content_y) {
                    return Some(WindowsHit::NumericStep(*id, -1));
                }
                if contains(plus_rect(item.rect, s), px, content_y) {
                    return Some(WindowsHit::NumericStep(*id, 1));
                }
                return Some(WindowsHit::NumericFocus(*id));
            }
            ItemKind::Choice { id } => return Some(WindowsHit::ChoiceCycle(*id)),
            ItemKind::Apply { id } => return Some(WindowsHit::Apply(*id)),
            ItemKind::Restore { id } => return Some(WindowsHit::Restore(*id)),
            ItemKind::Link { idx } => return Some(WindowsHit::Link(*idx)),
            _ => return None,
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub fn draw(canvas: &Canvas, ui: &WindowsUi, cx: f32, cw: f32, height: i32, s: f32, light: bool) {
    let (fg, sub, box_bg, border, card, choice_fill): (u32, u32, u32, u32, u32, u32) = if light {
        (
            0xFF1C1C1E, 0xFF787880, 0xFFE2E2E8, 0xFFD8D8DE, 0xFFFFFFFF, 0xFFEFEFF4,
        )
    } else {
        (
            0xFFECECF0, 0xFF9696A0, 0xFF38383E, 0xFF46464E, 0xFF303034, 0xFF3A3A3F,
        )
    };
    let accent: u32 = 0xFF0A84FF;
    let white: u32 = 0xFFFFFFFF;
    let view_top = TOP * s;
    let view_bottom = height as f32 - 16.0 * s;
    if view_bottom <= view_top {
        return;
    }
    let layout = build_layout(ui, cx, cw, s);
    let base_y = view_top - ui.scroll;
    let state = canvas.save();
    if let Some(clip) =
        canvas.rounded_rect_path(rect(cx, view_top, cw, view_bottom - view_top), 0.0)
    {
        canvas.clip_path_intersect(&clip);
    }
    for c in &layout.cards {
        let card_rect = rect(c.x, c.y + base_y, c.width, c.height);
        if card_rect.y > view_bottom || card_rect.y + card_rect.height < view_top {
            continue;
        }
        canvas.fill_rounded_rect(card, card_rect, 10.0 * s);
        canvas.stroke_rounded_rect(border, 1.0, card_rect, 10.0 * s);
    }
    for item in &layout.items {
        let mut r = item.rect;
        r.y += base_y;
        if r.y > view_bottom || r.y + r.height < view_top {
            continue;
        }
        match &item.kind {
            ItemKind::Label(text) => {
                canvas.draw_text(text, FontKind::Regular, 13.0 * s, r, fg, false);
            }
            ItemKind::Sub(text) => {
                canvas.draw_text(text, FontKind::Regular, 11.5 * s, r, sub, false);
            }
            ItemKind::Heading(text) => {
                canvas.draw_text(text, FontKind::Medium, 12.5 * s, r, sub, false);
            }
            ItemKind::PlanLabel => {
                canvas.draw_text(&ui.plan_label, FontKind::Regular, 12.5 * s, r, sub, false);
            }
            ItemKind::Status => {
                canvas.draw_text(&ui.status, FontKind::Regular, 12.0 * s, r, sub, false);
            }
            ItemKind::LinkStatus => {
                canvas.draw_text(&ui.link_status, FontKind::Regular, 11.5 * s, r, sub, false);
            }
            ItemKind::Unavailable => {
                canvas.draw_text("No disponible", FontKind::Regular, 12.5 * s, r, sub, false);
            }
            ItemKind::SegBg => {
                canvas.fill_rounded_rect(box_bg, r, 8.0 * s);
            }
            ItemKind::Battery(battery) => {
                let active = ui.battery == *battery;
                if active {
                    let inset = 2.0 * s;
                    canvas.fill_rounded_rect(
                        accent,
                        rect(
                            r.x + inset,
                            r.y + inset,
                            r.width - 2.0 * inset,
                            r.height - 2.0 * inset,
                        ),
                        7.0 * s,
                    );
                }
                canvas.draw_text(
                    if *battery { "Corriente" } else { "Batería" },
                    FontKind::Regular,
                    12.0 * s,
                    rect(r.x, r.y + 7.0 * s, r.width, 18.0 * s),
                    if active { white } else { fg },
                    true,
                );
            }
            ItemKind::Numeric { id } => {
                let focused = ui.focus == Some(*id);
                canvas.fill_rounded_rect(choice_fill, r, 7.0 * s);
                canvas.stroke_rounded_rect(
                    if focused { accent } else { border },
                    if focused { 1.5 } else { 1.0 },
                    r,
                    7.0 * s,
                );
                let value = if focused {
                    ui.edit_text.clone()
                } else {
                    ui.drafts
                        .get(*id)
                        .copied()
                        .flatten()
                        .map(|v| v.to_string())
                        .unwrap_or_default()
                };
                let minus = minus_rect(r, s);
                let plus = plus_rect(r, s);
                let text_rect = rect(
                    r.x + 8.0 * s,
                    r.y + 7.0 * s,
                    (minus.x - r.x - 12.0 * s).max(1.0),
                    18.0 * s,
                );
                canvas.draw_text(&value, FontKind::Regular, 12.5 * s, text_rect, fg, true);
                canvas.draw_text(
                    "-",
                    FontKind::Medium,
                    14.0 * s,
                    rect(minus.x, minus.y + 5.0 * s, minus.width, 20.0 * s),
                    fg,
                    true,
                );
                canvas.draw_text(
                    "+",
                    FontKind::Medium,
                    14.0 * s,
                    rect(plus.x, plus.y + 5.0 * s, plus.width, 20.0 * s),
                    fg,
                    true,
                );
            }
            ItemKind::Choice { id } => {
                canvas.fill_rounded_rect(choice_fill, r, 7.0 * s);
                canvas.stroke_rounded_rect(border, 1.0, r, 7.0 * s);
                let label = ui
                    .states
                    .get(*id)
                    .map(|state| choice_label(state, ui.drafts.get(*id).copied().flatten()))
                    .unwrap_or_else(|| "Seleccionar".to_string());
                canvas.draw_text(
                    &format!("‹ {label} ›"),
                    FontKind::Regular,
                    12.5 * s,
                    rect(r.x + 4.0 * s, r.y + 7.0 * s, r.width - 8.0 * s, 18.0 * s),
                    fg,
                    true,
                );
            }
            ItemKind::Apply { .. } => {
                canvas.fill_rounded_rect(accent, r, 7.0 * s);
                canvas.draw_text(
                    "Aplicar",
                    FontKind::Medium,
                    12.5 * s,
                    rect(r.x, r.y + 6.0 * s, r.width, 18.0 * s),
                    white,
                    true,
                );
            }
            ItemKind::Restore { .. } => {
                canvas.fill_rounded_rect(box_bg, r, 7.0 * s);
                canvas.stroke_rounded_rect(border, 1.0, r, 7.0 * s);
                canvas.draw_text(
                    "Restaurar",
                    FontKind::Regular,
                    12.5 * s,
                    rect(r.x, r.y + 6.0 * s, r.width, 18.0 * s),
                    fg,
                    true,
                );
            }
            ItemKind::Link { .. } => {
                canvas.fill_rounded_rect(box_bg, r, 7.0 * s);
                canvas.stroke_rounded_rect(border, 1.0, r, 7.0 * s);
                canvas.draw_text(
                    "Abrir",
                    FontKind::Regular,
                    12.5 * s,
                    rect(r.x, r.y + 6.0 * s, r.width, 18.0 * s),
                    fg,
                    true,
                );
            }
        }
    }
    canvas.restore(state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use macdock_installer::windows_tuning::{
        backup_key, parse_backup, TuningBackend, DIM, DISPLAY, SLEEP,
    };
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU64, Ordering};

    const PLAN: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

    #[derive(Default)]
    struct MockState {
        plan: String,
        values: HashMap<(usize, bool), Option<u32>>,
        unavailable: HashMap<(usize, bool), String>,
        lid_actions: i32,
        writes: Vec<(usize, bool, Option<u32>)>,
        activations: Vec<String>,
    }

    struct MockBackend {
        state: Rc<RefCell<MockState>>,
    }

    impl TuningBackend for MockBackend {
        fn active_plan(&self) -> String {
            self.state.borrow().plan.clone()
        }
        fn unavailable(&self, id: usize, battery: bool) -> Option<String> {
            self.state.borrow().unavailable.get(&(id, battery)).cloned()
        }
        fn lid_actions(&self, _plan: &str) -> i32 {
            self.state.borrow().lid_actions
        }
        fn read(&self, _plan: &str, id: usize, battery: bool) -> Result<Option<u32>, String> {
            Ok(self
                .state
                .borrow()
                .values
                .get(&(id, battery))
                .copied()
                .flatten())
        }
        fn write(
            &self,
            _plan: &str,
            id: usize,
            battery: bool,
            value: Option<u32>,
        ) -> Result<(), String> {
            let mut st = self.state.borrow_mut();
            st.writes.push((id, battery, value));
            st.values.insert((id, battery), value);
            Ok(())
        }
        fn activate(&self, plan: &str) -> Result<(), String> {
            let mut st = self.state.borrow_mut();
            st.activations.push(plan.to_string());
            st.plan = plan.to_string();
            Ok(())
        }
    }

    fn temp_dir() -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("macdock-sw-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn mock_ui() -> (Rc<RefCell<MockState>>, WindowsUi, PathBuf) {
        let dir = temp_dir();
        let mut values = HashMap::new();
        for battery in [false, true] {
            values.insert((CPU, battery), Some(99));
            values.insert((LID, battery), Some(1));
            values.insert((SAVER, battery), Some(20));
            values.insert((DIM, battery), Some(60));
            values.insert((DISPLAY, battery), Some(300));
            values.insert((SLEEP, battery), Some(0));
            values.insert((EXTENSIONS, false), Some(1));
        }
        let state = Rc::new(RefCell::new(MockState {
            plan: PLAN.to_string(),
            values,
            unavailable: HashMap::from([(
                (SAVER, false),
                "El umbral automático solo se aplica con batería.".to_string(),
            )]),
            lid_actions: 7,
            ..Default::default()
        }));
        let tuning = WindowsTuning::new(
            &dir,
            MockBackend {
                state: state.clone(),
            },
        );
        let mut ui = WindowsUi::with_tuning(tuning);
        ui.refresh();
        (state, ui, dir)
    }

    fn item_rect(ui: &WindowsUi, pred: impl Fn(&ItemKind) -> bool) -> RectF {
        let layout = build_layout(ui, 210.0, 670.0, 1.0);
        layout
            .items
            .iter()
            .find(|i| pred(&i.kind))
            .map(|i| i.rect)
            .expect("item no encontrado")
    }

    #[test]
    fn windows_ui_reads_plan_and_draws_sections() {
        let (_state, mut ui, dir) = mock_ui();
        assert!(ui.loaded);
        assert_eq!(ui.states.len(), 7);
        assert!(ui.plan_label.starts_with("Plan activo: "));
        assert!(ui.plan_label.len() > "Plan activo: ".len());
        // Con batería (inicial) todo está disponible; Saver se vuelve no
        // disponible al cambiar a corriente (solo DC).
        assert!(ui.states[SAVER].unavailable.is_none());
        assert_eq!(ui.drafts[CPU], Some(99));
        assert_eq!(ui.drafts[LID], Some(1));
        assert_eq!(ui.drafts[EXTENSIONS], Some(1));
        assert_eq!(ui.drafts[SAVER], Some(20));

        let layout = build_layout(&ui, 210.0, 670.0, 1.0);
        assert!(layout.content_h > 800.0);
        assert_eq!(layout.cards.len(), 3);
        let links = layout
            .items
            .iter()
            .filter(|i| matches!(i.kind, ItemKind::Link { .. }))
            .count();
        assert_eq!(links, 12);
        let applies = layout
            .items
            .iter()
            .filter(|i| matches!(i.kind, ItemKind::Apply { .. }))
            .count();
        assert_eq!(applies, 7);
        assert!(max_scroll(&ui, 670.0, 600, 1.0) > 0.0);

        // Cambio a corriente: Saver no disponible y sin borrador.
        ui.set_battery(false);
        assert!(!ui.battery);
        assert!(ui.states[SAVER].unavailable.is_some());
        assert_eq!(ui.drafts[SAVER], None);
        let layout = build_layout(&ui, 210.0, 670.0, 1.0);
        let applies = layout
            .items
            .iter()
            .filter(|i| matches!(i.kind, ItemKind::Apply { .. }))
            .count();
        assert_eq!(applies, 6);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn windows_ui_click_editors_apply_restore_and_links() {
        let (state, mut ui, dir) = mock_ui();
        // + en Procesador: 99 → 100.
        let cpu_box = item_rect(&ui, |k| matches!(k, ItemKind::Numeric { id } if *id == CPU));
        let plus = plus_rect(cpu_box, 1.0);
        let hit = hit_test(
            &ui,
            plus.x + 2.0,
            plus.y + 2.0 + TOP - ui.scroll,
            210.0,
            670.0,
            600,
            1.0,
        );
        assert_eq!(hit, Some(WindowsHit::NumericStep(CPU, 1)));
        ui.click(hit.unwrap());
        assert_eq!(ui.drafts[CPU], Some(100));
        ui.click(WindowsHit::NumericStep(CPU, -1));
        assert_eq!(ui.drafts[CPU], Some(99));

        // Edición por teclado: foco, dígitos y Enter.
        ui.click(WindowsHit::NumericFocus(CPU));
        assert_eq!(ui.focus, Some(CPU));
        ui.backspace();
        ui.backspace();
        ui.type_char('5');
        ui.type_char('0');
        assert_eq!(ui.edit_text, "50");
        ui.commit_edit();
        assert_eq!(ui.focus, None);
        assert_eq!(ui.drafts[CPU], Some(50));
        ui.step_focused(1); // sin foco: no cambia nada
        assert_eq!(ui.drafts[CPU], Some(50));

        // Aplicar escribe, activa y confirma; crea respaldo y botón Restaurar.
        ui.click(WindowsHit::Apply(CPU));
        assert_eq!(state.borrow().writes.last(), Some(&(CPU, true, Some(50))));
        assert_eq!(state.borrow().activations, vec![PLAN.to_string()]);
        assert_eq!(ui.status, "Valor confirmado por Windows.");
        assert_eq!(ui.states[CPU].value, Some(50));
        assert!(ui.states[CPU].can_restore);
        let backup = std::fs::read_to_string(dir.join("windows-settings-backup.tsv")).unwrap();
        assert_eq!(
            parse_backup(&backup).unwrap(),
            vec![(backup_key(PLAN, CPU, true), Some(99))]
        );
        item_rect(&ui, |k| matches!(k, ItemKind::Restore { id } if *id == CPU));

        // Restaurar pide confirmación; Cancelar no escribe, Sí restaura.
        ui.click(WindowsHit::Restore(CPU));
        assert_eq!(ui.confirm_restore, Some(CPU));
        let writes = state.borrow().writes.len();
        ui.confirm_restore_pending(false);
        assert_eq!(ui.confirm_restore, None);
        assert_eq!(state.borrow().writes.len(), writes);
        ui.click(WindowsHit::Restore(CPU));
        ui.confirm_restore_pending(true);
        assert_eq!(ui.status, "Valor original restaurado.");
        assert_eq!(ui.states[CPU].value, Some(99));
        assert!(!ui.states[CPU].can_restore);

        // Ciclo de elecciones: tapa 1→2→0 y extensiones 1→0.
        ui.click(WindowsHit::ChoiceCycle(LID));
        assert_eq!(ui.drafts[LID], Some(2));
        ui.click(WindowsHit::ChoiceCycle(LID));
        assert_eq!(ui.drafts[LID], Some(0));
        ui.click(WindowsHit::ChoiceCycle(EXTENSIONS));
        assert_eq!(ui.drafts[EXTENSIONS], Some(0));

        // Enlace válido y fallback a la página general.
        let mut opened: Vec<String> = Vec::new();
        ui.click_link(2, &mut |u: &str| {
            opened.push(u.to_string());
            true
        });
        assert_eq!(opened, vec!["ms-settings:sound"]);
        assert_eq!(
            ui.link_status,
            "Abre Configuración. EDRIONYX no cambia estos ajustes por su cuenta."
        );
        let mut calls: Vec<String> = Vec::new();
        ui.click_link(5, &mut |u: &str| {
            calls.push(u.to_string());
            calls.len() > 1
        });
        assert_eq!(calls, vec!["ms-settings:personalization", "ms-settings:"]);
        assert_eq!(
            ui.link_status,
            "Se abrió la página general de Configuración."
        );
        let mut calls: Vec<String> = Vec::new();
        ui.click_link(0, &mut |u: &str| {
            calls.push(u.to_string());
            false
        });
        assert_eq!(ui.link_status, "No se pudo abrir Configuración de Windows.");

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn read_only_values_cannot_write_or_open_an_editor() {
        let (backend, mut ui, _) = mock_ui();
        ui.read_only = true;
        let layout = build_layout(&ui, 210.0, 670.0, 1.0);
        assert!(layout
            .items
            .iter()
            .any(|item| matches!(&item.kind, ItemKind::Label(value) if value == "99 %")));
        assert!(!layout.items.iter().any(|item| matches!(
            item.kind,
            ItemKind::Numeric { .. } | ItemKind::Apply { .. } | ItemKind::Restore { .. }
        )));
        ui.click(WindowsHit::NumericFocus(CPU));
        ui.click(WindowsHit::Apply(CPU));
        ui.click(WindowsHit::Restore(CPU));
        assert!(ui.focus.is_none() && ui.confirm_restore.is_none());
        assert!(backend.borrow().writes.is_empty());
    }

    #[test]
    fn windows_ui_scroll_hit_test_and_missing_choice_value() {
        let (state, mut ui, dir) = mock_ui();
        // Valor de tapa actual fuera de acciones ofrecidas: borrador nulo.
        state.borrow_mut().lid_actions = 7;
        for battery in [false, true] {
            state.borrow_mut().values.insert((LID, battery), Some(3));
        }
        // 3 no se ofrece en el ciclo (solo 0..2), así que el borrador queda nulo.
        ui.refresh();
        assert_eq!(ui.drafts[LID], None);
        // Aplicar con borrador nulo se rechaza con el texto del juez.
        ui.click(WindowsHit::Apply(LID));
        assert_eq!(ui.status, "Windows no admite el valor seleccionado.");

        // Con scroll, el último enlace se puede alcanzar con hit_test.
        let layout = build_layout(&ui, 210.0, 670.0, 1.0);
        let link = layout
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Link { idx: 11 }))
            .unwrap()
            .rect;
        let max = max_scroll(&ui, 670.0, 600, 1.0);
        ui.scroll = ((link.y - (TOP + 200.0)).max(0.0)).min(max);
        let py = link.y - ui.scroll + TOP + 5.0;
        let hit = hit_test(&ui, link.x + 5.0, py, 210.0, 670.0, 600, 1.0);
        assert_eq!(hit, Some(WindowsHit::Link(11)));

        // Formato de la pregunta de restauración del juez.
        assert_eq!(
            format!("¿Restaurar el valor original de «{}»?", OPTIONS[CPU].title),
            "¿Restaurar el valor original de «Procesador máximo»?"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
