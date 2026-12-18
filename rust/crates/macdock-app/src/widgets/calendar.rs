use super::{box_at, clock::LocalTime};
use macdock_render::canvas::{Canvas, FontKind};

const TOP: f32 = 61.0;
const LEFT: f32 = 13.0;
const CELL_W: f32 = 38.0;
const CELL_H: f32 = 26.5;

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
    fn LCIDToLocaleName(lcid: u32, locale: *mut u16, capacity: i32, flags: u32) -> i32;
    fn GetLocaleInfoEx(locale: *const u16, kind: u32, value: *mut u16, capacity: i32) -> i32;
    fn GetCalendarInfoEx(
        locale: *const u16,
        calendar: u32,
        reserved: *const u16,
        kind: u32,
        value: *mut u16,
        capacity: i32,
        number: *mut u32,
    ) -> i32;
}

struct Locale {
    name: [u16; 85],
    first_day: u16,
}

impl Locale {
    fn windows() -> Self {
        let mut name = [0; 85];
        let mut first_day = 0u32;
        unsafe {
            LCIDToLocaleName(
                u32::from(GetUserDefaultUILanguage()),
                name.as_mut_ptr(),
                name.len() as i32,
                0,
            );
            // LOCALE_IFIRSTDAYOFWEEK | LOCALE_RETURN_NUMBER, 0 = lunes.
            GetLocaleInfoEx(
                std::ptr::null(),
                0x2000_100C,
                (&mut first_day as *mut u32).cast(),
                2,
            );
        }
        Self {
            name,
            first_day: (first_day % 7) as u16,
        }
    }

    fn name(&self, kind: u32) -> Option<String> {
        let locale = if self.name[0] == 0 {
            std::ptr::null()
        } else {
            self.name.as_ptr()
        };
        let mut name = [0; 85];
        let len = unsafe {
            GetCalendarInfoEx(
                locale,
                1,
                std::ptr::null(),
                kind,
                name.as_mut_ptr(),
                name.len() as i32,
                std::ptr::null_mut(),
            )
        };
        (len > 1).then(|| String::from_utf16_lossy(&name[..len as usize - 1]))
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Calendar {
    year: u16,
    month: u16,
    selected: u16,
    hover: Option<u16>,
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Previous,
    Today,
    Next,
    Day(u16),
}

fn days(year: u16, month: u16) -> u16 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn first_cell(year: u16, month: u16, first_day: u16) -> u16 {
    let prior = u32::from(year - 1);
    let year_days = prior * 365 + prior / 4 - prior / 100 + prior / 400;
    let previous_months: u32 = (1..month).map(|m| u32::from(days(year, m))).sum();
    ((year_days + previous_months + 7 - u32::from(first_day)) % 7) as u16
}

impl Calendar {
    fn view(self, now: LocalTime) -> Self {
        if self.year == 0 {
            Self {
                year: now.year,
                month: now.month,
                selected: now.day,
                hover: None,
            }
        } else {
            self
        }
    }

    pub(super) fn apply(&mut self, action: Action, now: LocalTime) {
        *self = self.view(now);
        self.hover = None;
        match action {
            Action::Today => *self = Self::default(),
            Action::Day(day) => self.selected = day,
            Action::Previous | Action::Next => {
                let step = if matches!(action, Action::Next) {
                    1
                } else {
                    -1
                };
                let month = (i32::from(self.year) * 12 + i32::from(self.month) - 1 + step)
                    .clamp(12, 9999 * 12 + 11);
                self.year = (month / 12) as u16;
                self.month = (month % 12 + 1) as u16;
                self.selected = self.selected.min(days(self.year, self.month));
            }
        }
    }

    fn day_at(self, x: f32, y: f32) -> Option<u16> {
        if !(TOP..TOP + 6.0 * CELL_H).contains(&y) || !(LEFT..LEFT + 7.0 * CELL_W).contains(&x) {
            return None;
        }
        let cell = ((y - TOP) / CELL_H) as u16 * 7 + ((x - LEFT) / CELL_W) as u16;
        let first = first_cell(self.year, self.month, Locale::windows().first_day);
        let day = cell.checked_sub(first)? + 1;
        (day <= days(self.year, self.month)).then_some(day)
    }

    pub(super) fn hover_at(self, x: f32, y: f32, now: LocalTime) -> Option<u16> {
        self.view(now).day_at(x, y)
    }

    pub(super) fn set_hover(&mut self, day: Option<u16>, now: LocalTime) {
        if self.year == 0 {
            *self = self.view(now);
        }
        self.hover = day;
    }

    pub(super) fn hit(self, x: f32, y: f32, now: LocalTime) -> Option<Action> {
        if (6.0..38.0).contains(&y) {
            return match x {
                12.0..48.0 => Some(Action::Previous),
                244.0..280.0 => Some(Action::Next),
                _ => None,
            };
        }
        if (220.0..246.0).contains(&y) && (106.0..186.0).contains(&x) {
            return Some(Action::Today);
        }
        self.view(now).day_at(x, y).map(Action::Day)
    }

    pub(super) fn draw(self, canvas: &Canvas, s: f32, now: LocalTime, fg: u32, accent: u32) {
        let view = self.view(now);
        let locale = Locale::windows();
        let month = locale
            .name(0x15 + u32::from(view.month - 1))
            .unwrap_or_else(|| view.month.to_string());
        let heading = format!("{month} {}", view.year);
        canvas.draw_text(
            &heading,
            FontKind::SemiBold,
            15.0 * s,
            box_at(s, 48.0, 6.0, 196.0, 32.0),
            fg,
            true,
        );
        for (label, x) in [("‹", 12.0), ("›", 244.0)] {
            canvas.draw_text(
                label,
                FontKind::SemiBold,
                23.0 * s,
                box_at(s, x, 6.0, 36.0, 32.0),
                accent,
                true,
            );
        }
        for col in 0..7u16 {
            let day = (col + locale.first_day) % 7;
            let name = locale
                .name(0x31 + u32::from(day))
                .unwrap_or_else(|| ["Lu", "Ma", "Mi", "Ju", "Vi", "Sá", "Do"][day as usize].into());
            canvas.draw_text(
                &name,
                FontKind::Medium,
                11.0 * s,
                box_at(s, LEFT + f32::from(col) * CELL_W, 39.0, CELL_W, 20.0),
                fg,
                true,
            );
        }
        let first = first_cell(view.year, view.month, locale.first_day);
        for day in 1..=days(view.year, view.month) {
            let cell = first + day - 1;
            let x = LEFT + f32::from(cell % 7) * CELL_W;
            let y = TOP + f32::from(cell / 7) * CELL_H;
            if view.selected == day {
                canvas.stroke_rounded_rect(
                    accent,
                    s,
                    box_at(s, x + 5.0, y + 1.0, CELL_W - 10.0, CELL_H - 2.0),
                    6.0 * s,
                );
            }
            let today = (view.year, view.month, day) == (now.year, now.month, now.day);
            if view.hover == Some(day) && view.selected != day && !today {
                canvas.fill_rounded_rect(
                    (accent & 0x00FF_FFFF) | 0x2200_0000,
                    box_at(s, x + 5.0, y + 1.0, CELL_W - 10.0, CELL_H - 2.0),
                    6.0 * s,
                );
            }
            canvas.draw_text(
                &day.to_string(),
                if today {
                    FontKind::SemiBold
                } else {
                    FontKind::Regular
                },
                13.0 * s,
                box_at(s, x, y - if today { 2.0 } else { 0.0 }, CELL_W, CELL_H),
                if today { accent } else { fg },
                true,
            );
            if today {
                canvas.fill_ellipse_f(
                    accent,
                    (x + CELL_W / 2.0 - 1.5) * s,
                    (y + CELL_H - 5.0) * s,
                    3.0 * s,
                    3.0 * s,
                );
            }
        }
        canvas.draw_text(
            "Hoy",
            FontKind::SemiBold,
            12.0 * s,
            box_at(s, 106.0, 220.0, 80.0, 26.0),
            accent,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_honors_week_start_leap_years_and_month_turns() {
        assert_eq!(first_cell(2026, 12, 0), 1);
        assert_eq!(first_cell(2026, 12, 6), 2);
        assert_eq!(days(2000, 2), 29);
        assert_eq!(days(1900, 2), 28);
        let mut view = Calendar {
            year: 2024,
            month: 1,
            selected: 31,
            hover: None,
        };
        view.apply(Action::Next, LocalTime::default());
        assert_eq!((view.year, view.month, view.selected), (2024, 2, 29));
        view.apply(Action::Day(12), LocalTime::default());
        view.apply(Action::Previous, LocalTime::default());
        view.apply(Action::Previous, LocalTime::default());
        assert_eq!((view.year, view.month, view.selected), (2023, 12, 12));
    }

    #[test]
    fn hover_tracks_valid_day_cells_only() {
        let now = LocalTime::fixed();
        let cal = Calendar::default().view(now);
        let first = first_cell(2026, 12, Locale::windows().first_day);
        let col = (first % 7) as f32;
        let row = (first / 7) as f32;
        let point = |c: f32, r: f32| (LEFT + (c + 0.5) * CELL_W, TOP + (r + 0.5) * CELL_H);
        assert_eq!(cal.day_at(point(col, row).0, point(col, row).1), Some(1));
        let (x, y) = point(col, row);
        assert_eq!(cal.hover_at(x, y, now), Some(1));
        assert_eq!(cal.hover_at(1.0, 1.0, now), None);
        assert_eq!(cal.hover_at(x, 250.0, now), None);
        let mut cal = Calendar::default();
        cal.set_hover(Some(15), now);
        assert_eq!(
            (cal.year, cal.month, cal.selected, cal.hover),
            (2026, 12, 18, Some(15))
        );
    }
}
