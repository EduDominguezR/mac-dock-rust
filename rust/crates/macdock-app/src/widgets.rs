mod appearance;
mod battery;
mod calendar;
mod clock;

use macdock_battery::PeripheralEntry;
use macdock_core::widgets::{ClockOptions, Widget, WidgetOptions};
use macdock_core::Config;
use macdock_native::gdiplus::RectF;
use macdock_native::window::LayeredWindow;
use macdock_native::{win32, Hwnd, MonitorRaw, Point, Rect};
use macdock_render::canvas::Canvas;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const INPUT: usize = 1;
const TICK: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Placement {
    pub origin: Option<(i32, i32)>,
    pub size: i32,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            origin: None,
            size: 100,
        }
    }
}

impl Placement {
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let x = parts.next()?.parse::<i32>().ok()?;
        let y = parts.next()?.parse::<i32>().ok()?;
        let size = parts.next()?.parse::<i32>().ok()?.clamp(80, 160);
        Some(Self {
            origin: Some((x, y)),
            size,
        })
    }

    pub(crate) fn save(self, path: &Path) {
        if let Some((x, y)) = self.origin {
            let temporary = path.with_extension("tmp");
            if std::fs::write(&temporary, format!("{x} {y} {}\n", self.size)).is_ok() {
                let _ = std::fs::rename(temporary, path);
            }
        }
    }
}

fn base_size(kind: Widget) -> (i32, i32) {
    match kind {
        Widget::Clock => (256, 188),
        Widget::Calendar => calendar::SIZE,
        Widget::Battery => battery::SIZE,
    }
}

pub(crate) fn nearest_monitor(monitors: &[MonitorRaw], x: i32, y: i32) -> Option<&MonitorRaw> {
    monitors.iter().min_by_key(|m| {
        {
            let dx = f64::from(x)
                - f64::from(x.clamp(
                    m.bounds.left,
                    m.bounds.right.saturating_sub(1).max(m.bounds.left),
                ));
            let dy = f64::from(y)
                - f64::from(y.clamp(
                    m.bounds.top,
                    m.bounds.bottom.saturating_sub(1).max(m.bounds.top),
                ));
            dx * dx + dy * dy
        }
        .to_bits()
    })
}

fn settle_axis(
    value: i32,
    start: i32,
    end: i32,
    size: i32,
    gap: i32,
    neighbors: impl Iterator<Item = (i32, i32)>,
) -> i32 {
    let last = end - size;
    [start + gap, last - gap]
        .into_iter()
        .chain(neighbors.flat_map(|(a, b)| [a - size - gap, b + gap, a, b - size]))
        .filter(|target| (start..=last).contains(target))
        .filter(|target| value.abs_diff(*target) <= (gap * 2) as u32)
        .min_by_key(|target| value.abs_diff(*target))
        .unwrap_or(value)
        .clamp(start, last)
}

fn place(
    kind: Widget,
    pref: Placement,
    monitors: &[MonitorRaw],
    pointer: Option<Point>,
    neighbors: &[Rect],
) -> Option<(Rect, f32)> {
    let monitor = pointer
        .map(|p| (p.x, p.y))
        .or(pref.origin)
        .and_then(|(x, y)| nearest_monitor(monitors, x, y))
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())?;
    let area = monitor.work;
    let scale = monitor.dpi_x as f32 / 96.0;
    let gap = (12.0 * scale).round() as i32;
    let (base_w, base_h) = base_size(kind);
    let zoom = (scale * pref.size as f32 / 100.0)
        .min((area.right - area.left) as f32 / base_w as f32)
        .min((area.bottom - area.top) as f32 / base_h as f32);
    if zoom <= 0.0 {
        return None;
    }
    let width = (base_w as f32 * zoom).floor().max(1.0) as i32;
    let height = (base_h as f32 * zoom).floor().max(1.0) as i32;
    let (x, y) = pref
        .origin
        .unwrap_or_else(|| default_origin(area, width, height, scale, neighbors));
    let x = x.clamp(area.left, area.right - width);
    let y = y.clamp(area.top, area.bottom - height);
    let x = settle_axis(
        x,
        area.left,
        area.right,
        width,
        gap,
        neighbors
            .iter()
            .filter(|n| y < n.bottom && y + height > n.top)
            .map(|n| (n.left, n.right)),
    );
    let y = settle_axis(
        y,
        area.top,
        area.bottom,
        height,
        gap,
        neighbors
            .iter()
            .filter(|n| x < n.right && x + width > n.left)
            .map(|n| (n.top, n.bottom)),
    );
    Some((
        Rect {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        },
        zoom,
    ))
}

pub(crate) fn default_origin(
    area: Rect,
    width: i32,
    height: i32,
    scale: f32,
    neighbors: &[Rect],
) -> (i32, i32) {
    let gap = (12.0 * scale).round() as i32;
    let mut x = area.left + gap;
    let top = area.top + (48.0 * scale).round() as i32;
    let bottom = area.bottom - (96.0 * scale).round() as i32;
    let mut y = top;
    for _ in 0..=neighbors.len() {
        let Some(hit) = neighbors.iter().find(|n| {
            x < n.right + gap
                && x + width + gap > n.left
                && y < n.bottom + gap
                && y + height + gap > n.top
        }) else {
            break;
        };
        y = hit.bottom + gap;
        if y + height > bottom {
            x = hit.right + gap;
            y = top;
        }
    }
    (
        x.clamp(area.left, (area.right - width).max(area.left)),
        y.clamp(area.top, (area.bottom - height).max(area.top)),
    )
}

enum Input {
    Press(Point),
    Menu(Point),
    Hover(f32, f32),
    Leave,
    Scroll(i16),
    Display,
    Visibility,
}

struct WidgetWindow {
    window: LayeredWindow,
    input: Rc<RefCell<Vec<Input>>>,
    kind: Widget,
    options: WidgetOptions,
    glass: appearance::Glass,
    glass_due: Option<std::time::Instant>,
    light: bool,
    clock: ClockOptions,
    calendar: calendar::Calendar,
    batteries: Vec<PeripheralEntry>,
    system_battery: Cell<Option<(i32, bool, bool)>>,
    battery_offset: usize,
    path: PathBuf,
    placement: Placement,
    rect: Rect,
    zoom: f32,
    drag: Option<Drag>,
    visible: bool,
    above: bool,
}

#[derive(Clone, Copy)]
struct Drag {
    start: Point,
    dx: i32,
    dy: i32,
    moved: bool,
}

impl WidgetWindow {
    fn new(kind: Widget, options: WidgetOptions, dir: &Path, neighbors: &[Rect]) -> Option<Self> {
        let path = layout_path(dir, kind);
        let placement = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| Placement::parse(&text))
            .unwrap_or_default();
        let (rect, zoom) = place(
            kind,
            placement,
            &macdock_native::monitors(),
            None,
            neighbors,
        )?;
        let input = Rc::new(RefCell::new(Vec::new()));
        let queue = Rc::clone(&input);
        let window = LayeredWindow::create_desktop(
            "MacDockWidget",
            &format!("{} de EDRIONYX", kind.label()),
            rect,
            Box::new(move |hwnd, msg, w, l| {
                let event = match msg {
                    0x0010 => return Some(0),
                    0x0021 => return Some(3), // MA_NOACTIVATE
                    0x0201 => Input::Press(macdock_native::cursor_pos()),
                    0x0205 => Input::Menu(macdock_native::cursor_pos()),
                    0x0200 if kind == Widget::Calendar => {
                        macdock_native::window::track_mouse_leave(hwnd);
                        Input::Hover(
                            ((l & 0xffff) as i16) as f32,
                            (((l >> 16) & 0xffff) as i16) as f32,
                        )
                    }
                    0x02A3 if kind == Widget::Calendar => Input::Leave,
                    0x020A if kind == Widget::Battery => Input::Scroll((w >> 16) as i16),
                    0x007E | 0x001A | 0x001E | 0x02E0 | 0x031A => Input::Display,
                    0x0018 => Input::Visibility,
                    _ => return None,
                };
                queue.borrow_mut().push(event);
                schedule(hwnd, INPUT, 10);
                Some(0)
            }),
        )?;
        Some(Self {
            window,
            input,
            kind,
            options,
            glass: appearance::Glass::default(),
            glass_due: None,
            light: theme_light(options),
            clock: ClockOptions::default(),
            calendar: calendar::Calendar::default(),
            batteries: Vec::new(),
            system_battery: Cell::new(None),
            battery_offset: 0,
            path,
            placement,
            rect,
            zoom,
            drag: None,
            visible: false,
            above: false,
        })
    }

    fn show(&mut self, show: bool) {
        if self.visible == show {
            return;
        }
        self.visible = show;
        let hwnd = self.window.hwnd();
        if show {
            self.light = theme_light(self.options);
            self.draw_frame();
            self.window.place_desktop(self.above, true);
            self.refresh_glass();
        } else {
            win32::show_window(hwnd, 0);
            self.stop_updates();
        }
    }

    fn sync_batteries(&mut self, entries: &[PeripheralEntry]) {
        self.batteries.clear();
        self.batteries.extend_from_slice(entries);
        self.battery_offset = self
            .battery_offset
            .min(entries.len().saturating_sub(battery::ROWS));
    }

    fn is_shown(&self) -> bool {
        self.visible && win32::is_window_visible(self.window.hwnd())
    }

    fn stop_updates(&mut self) {
        self.drag = None;
        self.input.borrow_mut().clear();
        for id in [INPUT, TICK] {
            win32::kill_timer(self.window.hwnd(), id);
        }
        self.glass = appearance::Glass::default();
        self.glass_due = None;
    }

    fn position(&mut self, pointer: Option<Point>, neighbors: &[Rect]) {
        let Some((rect, zoom)) = place(
            self.kind,
            self.placement,
            &macdock_native::monitors(),
            pointer,
            neighbors,
        ) else {
            return;
        };
        let size = (rect.right - rect.left, rect.bottom - rect.top);
        if size
            != (
                self.rect.right - self.rect.left,
                self.rect.bottom - self.rect.top,
            )
        {
            let Some(surface) =
                macdock_native::LayeredSurface::create(self.window.hwnd(), size.0, size.1)
            else {
                return;
            };
            self.window.surface = Some(surface);
        }
        self.rect = rect;
        self.zoom = zoom;
    }

    fn resize(&mut self, size: i32, neighbors: &[Rect]) {
        self.placement.origin = Some((self.rect.left, self.rect.top));
        self.placement.size = size.clamp(80, 160);
        self.position(None, neighbors);
        self.placement.origin = Some((self.rect.left, self.rect.top));
        self.placement.save(&self.path);
    }

    fn draw(&self) {
        if self.is_shown() {
            self.draw_frame();
        }
    }

    fn draw_frame(&self) {
        #[cfg(feature = "cpu-diagnostics")]
        let _cpu = macdock_native::cpu_diagnostics::Span::enter(
            macdock_native::cpu_diagnostics::Zone::WidgetPaint,
        );
        let Some(canvas) = self.window.dc().and_then(Canvas::from_hdc) else {
            return;
        };
        let width = self.rect.right - self.rect.left;
        let height = self.rect.bottom - self.rect.top;
        let light = self.light;
        let fg = if light { 0xFF181818 } else { 0xFFFAFAFA };
        canvas.clear(0, width, height);
        self.glass
            .background(&canvas, width, height, self.zoom, self.options, light);
        let accent = if self.options.accent {
            if light {
                0xFF103774
            } else {
                0xFFC6DEFF
            }
        } else {
            fg
        };
        match self.kind {
            Widget::Clock => {
                let time = clock::LocalTime::now();
                clock::draw(&canvas, self.zoom, self.clock, time, fg, accent);
                if self.drag.is_none() {
                    schedule(
                        self.window.hwnd(),
                        TICK,
                        clock::next_tick(time, self.clock.seconds),
                    );
                }
            }
            Widget::Calendar => {
                let time = clock::LocalTime::now();
                self.calendar.draw(&canvas, self.zoom, time, fg, accent);
                if self.drag.is_none() {
                    schedule(self.window.hwnd(), TICK, clock::until_midnight(time));
                }
            }
            Widget::Battery => {
                let now = crate::anim_engine::now_ms();
                if !crate::game_mode::effects().pause_updates {
                    self.system_battery
                        .set(macdock_native::sys::system_battery());
                }
                battery::draw(
                    &canvas,
                    self.zoom,
                    &self.batteries,
                    self.battery_offset,
                    now,
                    fg,
                    self.system_battery.get(),
                );
                if self.drag.is_none() {
                    if let Some(delay) = battery::next_update(&self.batteries, now) {
                        schedule(self.window.hwnd(), TICK, delay);
                    } else {
                        win32::kill_timer(self.window.hwnd(), TICK);
                    }
                }
            }
        }
        drop(canvas);
        self.window.present(self.rect.left, self.rect.top, 255);
    }

    fn refresh_glass(&mut self) {
        self.glass_due = None;
        if crate::game_mode::effects().static_glass {
            self.glass = appearance::Glass::default();
            self.draw();
            return;
        }
        if crate::game_mode::effects().pause_updates {
            return;
        }
        if self.is_shown() && self.drag.is_none() {
            let hwnd = self.window.hwnd();
            let (changed, delay) = self.glass.update(hwnd, self.rect, self.options, self.light);
            self.glass_due = delay.map(|ms| {
                std::time::Instant::now() + std::time::Duration::from_millis(u64::from(ms))
            });
            if changed {
                self.draw();
            }
        }
    }

    fn reset_glass(&mut self) {
        self.glass = appearance::Glass::default();
        self.refresh_glass();
    }
}

fn theme_light(options: WidgetOptions) -> bool {
    match options.theme {
        1 => true,
        2 => false,
        _ => macdock_native::registry::system_uses_light_theme(),
    }
}

#[derive(Default)]
struct Host {
    windows: [Option<WidgetWindow>; 3],
    hidden: bool,
}

thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host::default());
}

#[cfg(feature = "test-harness")]
thread_local! {
    static HIDDEN_SKIPS: Cell<u64> = const { Cell::new(0) };
}

#[cfg(all(test, feature = "test-harness"))]
pub fn hidden_skip_count() -> u64 {
    HIDDEN_SKIPS.with(Cell::get)
}

fn hidden_skip() {
    #[cfg(feature = "test-harness")]
    HIDDEN_SKIPS.with(|count| count.set(count.get().saturating_add(1)));
}

impl Host {
    fn neighbors(&self, kind: Widget) -> Vec<Rect> {
        self.windows
            .iter()
            .flatten()
            .filter(|w| w.kind != kind)
            .map(|w| w.rect)
            .collect()
    }
}

pub fn apply(cfg: &Config, data_dir: &str, entries: &[PeripheralEntry]) {
    HOST.with_borrow_mut(|host| {
        for kind in Widget::ALL {
            let index = kind.index();
            let options = cfg.widgets[index];
            if !options.enabled {
                host.windows[index] = None;
                continue;
            }
            if host.windows[index].is_none() {
                host.windows[index] =
                    WidgetWindow::new(kind, options, Path::new(data_dir), &host.neighbors(kind));
            }
            if let Some(widget) = &mut host.windows[index] {
                let style_changed = widget.options != options;
                let mut changed =
                    style_changed || (kind == Widget::Clock && widget.clock != cfg.widget_clock);
                widget.options = options;
                if style_changed {
                    widget.light = theme_light(options);
                    if options.glass == crate::glass_engine::GlassMode::Static {
                        win32::set_window_display_affinity(widget.window.hwnd(), 0);
                    }
                    widget.reset_glass();
                }
                widget.clock = cfg.widget_clock;
                if widget.above != cfg.widgets_above {
                    widget.above = cfg.widgets_above;
                    if widget.visible {
                        widget.window.place_desktop(widget.above, false);
                    }
                }
                if kind == Widget::Battery && widget.batteries != entries {
                    widget.sync_batteries(entries);
                    changed = true;
                }
                widget.show(!host.hidden);
                if changed {
                    widget.draw();
                }
            }
        }
    });
}

pub(crate) fn reassert_desktop() {
    HOST.with_borrow(|host| {
        for widget in host
            .windows
            .iter()
            .flatten()
            .filter(|widget| widget.visible && !widget.above)
        {
            widget.window.place_desktop(false, true);
        }
    });
}

pub(crate) fn refresh_visible_glass() {
    HOST.with_borrow_mut(|host| {
        if host.hidden {
            hidden_skip();
            return;
        }
        for widget in host.windows.iter_mut().flatten() {
            if widget.options.glass == crate::glass_engine::GlassMode::Live {
                widget.refresh_glass();
            }
        }
    });
}

pub(crate) fn tick_glass() -> Option<u64> {
    #[cfg(feature = "cpu-diagnostics")]
    let _cpu = macdock_native::cpu_diagnostics::Span::enter(
        macdock_native::cpu_diagnostics::Zone::Widgets,
    );
    let now = std::time::Instant::now();
    HOST.with_borrow_mut(|host| {
        if host.hidden {
            hidden_skip();
            return None;
        }
        host.windows
            .iter_mut()
            .flatten()
            .filter_map(|widget| {
                if widget.glass_due.is_some_and(|due| due <= now) {
                    widget.refresh_glass();
                }
                widget
                    .glass_due
                    .map(|due| (due.saturating_duration_since(now).as_millis() as u64).max(1))
            })
            .min()
    })
}

pub(crate) fn update_game_mode() {
    let paused = crate::game_mode::effects().pause_updates;
    HOST.with_borrow_mut(|host| {
        if host.hidden {
            hidden_skip();
            return;
        }
        for widget in host.windows.iter_mut().flatten() {
            if paused {
                for id in [INPUT, TICK] {
                    win32::kill_timer(widget.window.hwnd(), id);
                }
            } else {
                widget.draw();
            }
            widget.refresh_glass();
        }
    });
}

pub(crate) fn desktop_rects() -> Vec<Rect> {
    HOST.with_borrow(|host| {
        host.windows
            .iter()
            .flatten()
            .map(|widget| widget.rect)
            .collect()
    })
}

pub fn battery_visible() -> bool {
    HOST.with_borrow(|host| {
        host.windows[Widget::Battery.index()]
            .as_ref()
            .is_some_and(WidgetWindow::is_shown)
    })
}

pub fn update_batteries(entries: &[PeripheralEntry]) {
    HOST.with_borrow_mut(|host| {
        if host.hidden {
            hidden_skip();
            return;
        }
        if let Some(widget) = &mut host.windows[Widget::Battery.index()] {
            widget.sync_batteries(entries);
            widget.draw();
        }
    });
}

fn box_at(s: f32, x: f32, y: f32, w: f32, h: f32) -> RectF {
    RectF {
        x: x * s,
        y: y * s,
        width: w * s,
        height: h * s,
    }
}

pub fn hide(hidden: bool, batteries: &[PeripheralEntry]) {
    HOST.with_borrow_mut(|host| {
        let reappearing = host.hidden && !hidden;
        host.hidden = hidden;
        for kind in Widget::ALL {
            let neighbors = host.neighbors(kind);
            if let Some(window) = &mut host.windows[kind.index()] {
                if reappearing {
                    if kind == Widget::Battery {
                        window.sync_batteries(batteries);
                    }
                    window.position(None, &neighbors);
                }
                window.show(!hidden);
            }
        }
    });
}

pub fn close() {
    HOST.with_borrow_mut(|host| *host = Host::default());
}

fn layout_path(dir: &Path, kind: Widget) -> PathBuf {
    dir.join(format!("widget-{}.layout", kind.key()))
}

pub fn reset_layout(data_dir: &str) {
    for kind in Widget::ALL {
        let path = layout_path(Path::new(data_dir), kind);
        if let Err(err) = std::fs::remove_file(&path) {
            if err.kind() != std::io::ErrorKind::NotFound {
                crate::log_error(
                    data_dir,
                    &format!("No se pudo restablecer {}: {err}", path.display()),
                );
            }
        }
    }
}

fn schedule(hwnd: Hwnd, id: usize, interval: u32) {
    if !crate::game_mode::effects().pause_updates {
        win32::set_timer_callback(hwnd, id, interval, timer);
    }
}

extern "system" fn timer(hwnd: Hwnd, _: u32, id: usize, _: u32) {
    HOST.with(|host| {
        if let Ok(mut host) = host.try_borrow_mut() {
            win32::kill_timer(hwnd, id);
            tick(&mut host, hwnd);
        }
    });
}

fn tick(host: &mut Host, hwnd: Hwnd) {
    let Some(kind) = host
        .windows
        .iter()
        .flatten()
        .find(|w| w.window.hwnd() == hwnd)
        .map(|w| w.kind)
    else {
        return;
    };
    if !host.windows[kind.index()].as_ref().unwrap().is_shown() {
        host.windows[kind.index()].as_mut().unwrap().stop_updates();
        return;
    }
    let neighbors = host.neighbors(kind);
    let widget = host.windows[kind.index()].as_mut().unwrap();
    let old_rect = widget.rect;
    let old_light = widget.light;
    let mut resample = false;
    let inputs = std::mem::take(&mut *widget.input.borrow_mut());
    for input in inputs {
        match input {
            Input::Press(point) => {
                widget.drag = Some(Drag {
                    start: point,
                    dx: point.x - widget.rect.left,
                    dy: point.y - widget.rect.top,
                    moved: false,
                });
            }
            Input::Hover(x, y) => {
                if kind == Widget::Calendar {
                    let now = clock::LocalTime::now();
                    let day = widget
                        .calendar
                        .hover_at(x / widget.zoom, y / widget.zoom, now);
                    widget.calendar.set_hover(day, now);
                }
            }
            Input::Leave => {
                if kind == Widget::Calendar {
                    widget.calendar.set_hover(None, clock::LocalTime::now());
                }
            }
            Input::Menu(point) => {
                let mut items = vec![
                    ("Más pequeño", 1),
                    ("Más grande", 2),
                    ("Restablecer posición y tamaño", 3),
                ];
                if kind == Widget::Calendar {
                    items.extend([("Mes anterior", 4), ("Hoy", 5), ("Mes siguiente", 6)]);
                }
                let capacity = if kind == Widget::Battery {
                    battery::capacity(macdock_native::sys::system_battery())
                } else {
                    battery::ROWS
                };
                if kind == Widget::Battery && widget.batteries.len() > capacity {
                    items.extend([("Periféricos anteriores", 7), ("Periféricos siguientes", 8)]);
                }
                match win32::popup_menu(hwnd, point, items) {
                    1 => widget.resize(widget.placement.size - 20, &neighbors),
                    2 => widget.resize(widget.placement.size + 20, &neighbors),
                    3 => {
                        widget.placement = Placement::default();
                        let _ = std::fs::remove_file(&widget.path);
                        widget.position(None, &neighbors);
                    }
                    selected @ 4..=6 => {
                        use calendar::Action::*;
                        let action = match selected {
                            4 => Previous,
                            5 => Today,
                            _ => Next,
                        };
                        widget.calendar.apply(action, clock::LocalTime::now());
                    }
                    7 => widget.battery_offset = widget.battery_offset.saturating_sub(capacity),
                    8 => {
                        widget.battery_offset = (widget.battery_offset + capacity)
                            .min(widget.batteries.len().saturating_sub(capacity))
                    }
                    _ => {}
                }
            }
            Input::Display => {
                widget.light = theme_light(widget.options);
                widget.position(None, &neighbors);
                widget.window.place_desktop(widget.above, false);
            }
            Input::Visibility => widget.refresh_glass(),
            Input::Scroll(delta) => {
                let steps = (i32::from(delta) / 120).abs().max(1) as usize;
                let capacity = battery::capacity(macdock_native::sys::system_battery());
                widget.battery_offset = if delta > 0 {
                    widget.battery_offset.saturating_sub(steps)
                } else {
                    (widget.battery_offset + steps)
                        .min(widget.batteries.len().saturating_sub(capacity))
                };
            }
        }
    }
    if let Some(mut drag) = widget.drag {
        let p = macdock_native::cursor_pos();
        drag.moved |= p.x.abs_diff(drag.start.x).max(p.y.abs_diff(drag.start.y)) >= 4;
        if drag.moved {
            widget.placement.origin = Some((p.x - drag.dx, p.y - drag.dy));
            widget.position(Some(p), &neighbors);
        }
        if win32::key_down(1) {
            widget.drag = Some(drag);
            schedule(hwnd, TICK, 16);
        } else {
            widget.drag = None;
            widget.window.place_desktop(widget.above, false);
            if drag.moved {
                widget.placement.origin = Some((widget.rect.left, widget.rect.top));
                widget.placement.save(&widget.path);
                resample = true;
            } else if kind == Widget::Calendar {
                let now = clock::LocalTime::now();
                if let Some(action) = widget.calendar.hit(
                    drag.dx as f32 / widget.zoom,
                    drag.dy as f32 / widget.zoom,
                    now,
                ) {
                    widget.calendar.apply(action, now);
                }
            }
        }
    }
    if widget.drag.is_none() && (resample || old_light != widget.light || old_rect != widget.rect) {
        widget.reset_glass();
    }
    widget.draw();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "cpu-diagnostics")]
    #[test]
    fn reused_canvas_matches_nine_widget_frames() {
        use macdock_native::{capture, LayeredSurface};
        use std::time::Instant;

        let time = clock::fixed();
        let mut reference_ns = 0;
        let mut reused_ns = 0;
        for (index, kind) in Widget::ALL.into_iter().enumerate() {
            let (w, h) = base_size(kind);
            let old = LayeredSurface::create(0, w, h).unwrap();
            let new = LayeredSurface::create(0, w, h).unwrap();
            let reused = Canvas::from_hdc(new.dc()).unwrap();
            for frame in 0..3 {
                let glass = appearance::Glass::test_background(0xff12_3772 + frame * 0x24_1803);
                let light = frame != 1;
                let fg = if light { 0xff18_1818 } else { 0xfffa_fafa };
                let mut entry = PeripheralEntry::new("fixture");
                entry.name = "Batería de prueba".into();
                entry.connected = true;
                entry.percent = Some(17 + frame as i32 * 20);
                let draw = |canvas: &Canvas| {
                    canvas.clear(0, w, h);
                    glass.background(canvas, w, h, 1.0, WidgetOptions::default(), light);
                    match kind {
                        Widget::Clock => {
                            clock::draw(canvas, 1.0, ClockOptions::default(), time, fg, fg)
                        }
                        Widget::Calendar => {
                            calendar::Calendar::default().draw(canvas, 1.0, time, fg, fg)
                        }
                        Widget::Battery => {
                            battery::draw(canvas, 1.0, std::slice::from_ref(&entry), 0, 0, fg, None)
                        }
                    }
                };
                let start = Instant::now();
                let fresh = Canvas::from_hdc(old.dc()).unwrap();
                draw(&fresh);
                drop(fresh);
                reference_ns += start.elapsed().as_nanos();
                let start = Instant::now();
                draw(&reused);
                reused.graphics().flush();
                reused_ns += start.elapsed().as_nanos();
                let old_pixels = capture::bitmap_to_argb(old.dib_handle()).unwrap().2;
                let new_pixels = capture::bitmap_to_argb(new.dib_handle()).unwrap().2;
                assert!(
                    old_pixels == new_pixels,
                    "widget {index}, fotograma {frame}"
                );
            }
        }
        println!("Canvas: 9 fotogramas, pared nueva={reference_ns} ns, reutilizada={reused_ns} ns");
    }

    #[test]
    fn hidden_widgets_suspend_their_updates() {
        #[cfg(feature = "test-harness")]
        let before = hidden_skip_count();
        HOST.with_borrow_mut(|host| host.hidden = true);
        assert_eq!(tick_glass(), None);
        refresh_visible_glass();
        update_game_mode();
        update_batteries(&[]);
        #[cfg(feature = "test-harness")]
        assert_eq!(hidden_skip_count() - before, 4);
        HOST.with_borrow_mut(|host| host.hidden = false);
    }

    #[test]
    fn reappearing_battery_uses_the_hub_snapshot_instead_of_the_hidden_copy() {
        let dir = std::env::temp_dir();
        let mut widget = WidgetWindow::new(Widget::Battery, WidgetOptions::default(), &dir, &[])
            .expect("ventana propia de Baterías");
        let mut sample = PeripheralEntry::new("v31-bateria-prueba");
        sample.name = "Batería de prueba".into();
        sample.connected = true;
        let now = crate::anim_engine::now_ms();
        sample.last_seen_ms = now - macdock_battery::FRESH_MS - 1;
        sample.percent = Some(19);
        sample.charging = Some(false);
        widget.sync_batteries(std::slice::from_ref(&sample));
        HOST.with_borrow_mut(|host| {
            host.hidden = true;
            host.windows[Widget::Battery.index()] = Some(widget);
        });
        sample.percent = Some(68);
        sample.charging = Some(true);
        sample.last_seen_ms = now;
        update_batteries(std::slice::from_ref(&sample));
        let read = || {
            HOST.with_borrow(|host| {
                let sample = &host.windows[Widget::Battery.index()]
                    .as_ref()
                    .unwrap()
                    .batteries[0];
                (sample.percent, sample.charging, sample.bucket(now))
            })
        };
        assert_eq!(read(), (Some(19), Some(false), 1));
        hide(false, &[sample]);
        assert_eq!(read(), (Some(68), Some(true), 0));
        close();
    }

    #[test]
    fn placement_clamps_to_negative_monitor_and_snaps_with_spacing() {
        let work = Rect {
            left: -1600,
            top: 0,
            right: 0,
            bottom: 900,
        };
        let monitors = [MonitorRaw {
            bounds: work,
            work,
            primary: true,
            dpi_x: 120,
        }];
        let pref = Placement::parse("-1608 8 100").unwrap();
        let (rect, zoom) = place(Widget::Clock, pref, &monitors, None, &[]).unwrap();
        assert_eq!((rect.left, rect.top, zoom), (-1585, 15, 1.25));
        let neighbor = Rect {
            left: -1585,
            top: 15,
            right: -1265,
            bottom: 250,
        };
        let pref = Placement::parse("-1255 15 100").unwrap();
        let (rect, _) = place(Widget::Calendar, pref, &monitors, None, &[neighbor]).unwrap();
        assert_eq!(rect.left, -1250);
        assert_eq!(Placement::parse("12 34 900").unwrap().size, 160);
        assert!(Placement::parse("12 invalid 100").is_none());
    }

    #[test]
    fn removed_monitor_falls_back_to_available_work_area() {
        let work = Rect {
            left: 0,
            top: 30,
            right: 1024,
            bottom: 720,
        };
        let monitors = [MonitorRaw {
            bounds: work,
            work,
            primary: true,
            dpi_x: 96,
        }];
        let pref = Placement::parse("-1400 81 120").unwrap();
        let (rect, _) = place(Widget::Calendar, pref, &monitors, None, &[]).unwrap();
        assert!(rect.left >= work.left && rect.top >= work.top);
        assert!(rect.right <= work.right && rect.bottom <= work.bottom);
    }

    #[test]
    fn desktop_origin_stacks_left_and_wraps_above_dock() {
        let area = Rect {
            left: -1600,
            top: 0,
            right: 0,
            bottom: 900,
        };
        assert_eq!(default_origin(area, 264, 306, 1.0, &[]), (-1588, 48));
        let first = Rect {
            left: -1588,
            top: 48,
            right: -1324,
            bottom: 354,
        };
        assert_eq!(default_origin(area, 264, 306, 1.0, &[first]), (-1588, 366));
        let second = Rect {
            left: -1588,
            top: 366,
            right: -1324,
            bottom: 672,
        };
        assert_eq!(
            default_origin(area, 264, 306, 1.0, &[first, second]),
            (-1312, 48)
        );
        assert_eq!(default_origin(area, 330, 382, 1.25, &[]), (-1585, 60));
    }

    #[test]
    fn content_renders_offscreen_for_each_kind_theme_and_scale() {
        use macdock_native::{capture, LayeredSurface};

        let time = clock::LocalTime::now();
        let now_ms = 10_000;
        let entries = [PeripheralEntry {
            name: "Ratón".into(),
            percent: Some(60),
            connected: true,
            last_seen_ms: now_ms,
            ..PeripheralEntry::new("fixture")
        }];
        let options = WidgetOptions {
            opacity: 80,
            shadow: false,
            ..WidgetOptions::default()
        };
        for kind in Widget::ALL {
            for (light, fg) in [(true, 0xFF181818), (false, 0xFFFAFAFA)] {
                for s in [1.0, 1.25, 1.5] {
                    let (w, h) = base_size(kind);
                    let (w, h) = ((w as f32 * s) as i32, (h as f32 * s) as i32);
                    let surface = LayeredSurface::create(0, w, h).unwrap();
                    {
                        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                        canvas.clear(0, w, h);
                        appearance::Glass::default().background(&canvas, w, h, s, options, light);
                    }
                    let (_, _, background) = capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    assert_eq!(background[0] >> 24, 0);
                    {
                        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                        match kind {
                            Widget::Clock => {
                                clock::draw(&canvas, s, ClockOptions::default(), time, fg, fg)
                            }
                            Widget::Calendar => {
                                calendar::Calendar::default().draw(&canvas, s, time, fg, fg)
                            }
                            Widget::Battery => {
                                battery::draw(&canvas, s, &entries, 0, now_ms, fg, None)
                            }
                        }
                    }
                    let (_, _, content) = capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    assert!(
                        content
                            .iter()
                            .zip(background)
                            .filter(|(a, b)| **a != *b)
                            .count()
                            > 80
                    );
                    assert_eq!(content[0] >> 24, 0);
                }
            }
        }
    }

    #[test]
    fn widgets_offscreen_matrix_covers_scales_themes_and_states() {
        use macdock_native::{capture, LayeredSurface};

        let time = clock::fixed();
        let now_ms = 1_800_000;
        let mut entries = vec![
            PeripheralEntry {
                name: "Rat?n".into(),
                percent: Some(60),
                charging: Some(true),
                last_seen_ms: now_ms,
                connected: true,
                ..PeripheralEntry::new("mouse")
            },
            PeripheralEntry {
                name: "Teclado".into(),
                percent: Some(40),
                charging: None,
                last_seen_ms: now_ms,
                connected: true,
                ..PeripheralEntry::new("keyboard")
            },
            PeripheralEntry {
                name: "Auriculares".into(),
                percent: Some(20),
                charging: Some(false),
                last_seen_ms: now_ms,
                connected: true,
                ..PeripheralEntry::new("headset")
            },
            PeripheralEntry {
                name: "Mando".into(),
                percent: Some(10),
                charging: Some(true),
                last_seen_ms: now_ms - 600_000,
                connected: false,
                ..PeripheralEntry::new("gamepad")
            },
            PeripheralEntry {
                name: "Reloj".into(),
                percent: Some(5),
                charging: None,
                last_seen_ms: now_ms - 1_900_000,
                connected: true,
                ..PeripheralEntry::new("watch")
            },
        ];
        entries[0].device_type = "Rat?n".into();
        let options = WidgetOptions {
            opacity: 90,
            ..WidgetOptions::default()
        };
        let out_dir = std::env::var_os("MACDOCK_TEST_WIDGET_DIR").map(PathBuf::from);
        if let Some(dir) = &out_dir {
            let allowed = std::env::temp_dir().join("opencode");
            assert!(
                dir.starts_with(&allowed),
                "las capturas solo pueden guardarse bajo %TEMP%\\opencode"
            );
            std::fs::create_dir_all(dir).unwrap();
        }
        type StateDraw = (&'static str, Box<dyn Fn(&Canvas)>);
        let mut manifest = String::from("referencia=ausente (fidelidad PENDIENTE)\n");
        let mut rendered = 0usize;
        for light in [true, false] {
            let (theme, fg) = if light {
                ("claro", 0xFF181818)
            } else {
                ("oscuro", 0xFFFAFAFA)
            };
            let accent = if light { 0xFF103774 } else { 0xFFC6DEFF };
            for s in [1.0f32, 1.25, 1.5] {
                for kind in Widget::ALL {
                    let states: Vec<StateDraw> = match kind {
                        Widget::Clock => [
                            (
                                "digital",
                                ClockOptions {
                                    analog: false,
                                    twelve_hour: false,
                                    seconds: false,
                                    date: true,
                                },
                            ),
                            (
                                "digital-12h-seg",
                                ClockOptions {
                                    analog: false,
                                    twelve_hour: true,
                                    seconds: true,
                                    date: true,
                                },
                            ),
                            (
                                "analogica",
                                ClockOptions {
                                    analog: true,
                                    twelve_hour: false,
                                    seconds: false,
                                    date: true,
                                },
                            ),
                            (
                                "analogica-seg",
                                ClockOptions {
                                    analog: true,
                                    twelve_hour: true,
                                    seconds: true,
                                    date: false,
                                },
                            ),
                        ]
                        .into_iter()
                        .map(|(name, opt)| {
                            let draw = move |canvas: &Canvas| {
                                clock::draw(canvas, s, opt, time, fg, accent)
                            };
                            (name, Box::new(draw) as Box<dyn Fn(&Canvas)>)
                        })
                        .collect(),
                        Widget::Calendar => {
                            let plain = calendar::Calendar::default();
                            let mut hovered = calendar::Calendar::default();
                            hovered.set_hover(Some(15), time);
                            let mut selected = calendar::Calendar::default();
                            selected.apply(calendar::Action::Day(20), time);
                            [("mes", plain), ("hover", hovered), ("seleccion", selected)]
                                .into_iter()
                                .map(|(name, cal)| {
                                    let draw = move |canvas: &Canvas| {
                                        cal.draw(canvas, s, time, fg, accent)
                                    };
                                    (name, Box::new(draw) as Box<dyn Fn(&Canvas)>)
                                })
                                .collect()
                        }
                        Widget::Battery => {
                            let all = entries.clone();
                            let first = entries[..4].to_vec();
                            [
                                ("vacio", Vec::new(), None, 0usize),
                                ("estados", first, Some((85, true, true)), 0),
                                ("sin-sistema", all[..4].to_vec(), None, 0),
                                ("scroll", all, Some((40, false, true)), 1),
                            ]
                            .into_iter()
                            .map(|(name, list, system, offset)| {
                                let draw = move |canvas: &Canvas| {
                                    battery::draw(canvas, s, &list, offset, now_ms, fg, system)
                                };
                                (name, Box::new(draw) as Box<dyn Fn(&Canvas)>)
                            })
                            .collect()
                        }
                    };
                    let (base_w, base_h) = base_size(kind);
                    let (w, h) = ((base_w as f32 * s) as i32, (base_h as f32 * s) as i32);
                    let surface = LayeredSurface::create(0, w, h).unwrap();
                    {
                        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                        canvas.clear(0, w, h);
                        appearance::Glass::default().background(&canvas, w, h, s, options, light);
                    }
                    let (_, _, background) = capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    // Cada estado se pinta sobre su propio fondo limpio.
                    for (state, draw) in states {
                        let surface = LayeredSurface::create(0, w, h).unwrap();
                        {
                            let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                            canvas.clear(0, w, h);
                            appearance::Glass::default()
                                .background(&canvas, w, h, s, options, light);
                        }
                        {
                            let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                            draw(&canvas);
                        }
                        let (_, _, pixels) = capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                        let changed = pixels
                            .iter()
                            .zip(&background)
                            .filter(|(a, b)| a != b)
                            .count();
                        assert!(changed > 80, "{kind:?} {state} sin contenido");
                        assert_eq!(pixels[0] >> 24, 0);
                        if let Some(dir) = &out_dir {
                            let name = format!(
                                "{}-{theme}-{}-{state}.bmp",
                                kind.key(),
                                (s * 100.0) as i32
                            );
                            let bmp = capture::encode_bmp_argb(w, h, &pixels);
                            std::fs::write(dir.join(&name), bmp).unwrap();
                            manifest.push_str(&format!("{name} {w}x{h} cambiados={changed}\n"));
                        }
                        rendered += 1;
                    }
                }
            }
        }
        assert_eq!(rendered, 66);
        if let Some(dir) = &out_dir {
            std::fs::write(dir.join("manifiesto.txt"), manifest).unwrap();
        }
    }
}
