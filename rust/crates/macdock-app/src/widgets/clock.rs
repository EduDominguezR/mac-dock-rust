use super::box_at;
use macdock_core::widgets::ClockOptions;
pub(super) use macdock_native::win32::SystemTime as LocalTime;
use macdock_render::canvas::{Canvas, FontKind};

#[cfg(test)]
pub(super) fn fixed() -> LocalTime {
    LocalTime {
        year: 2026,
        month: 12,
        day_of_week: 5,
        day: 18,
        hour: 15,
        minute: 30,
        second: 45,
        milliseconds: 250,
    }
}

pub(super) fn until_midnight(time: LocalTime) -> u32 {
    let seconds =
        u32::from(time.hour) * 3600 + u32::from(time.minute) * 60 + u32::from(time.second);
    ((86_400 - seconds) * 1000 - u32::from(time.milliseconds)).min(3_600_000)
}

fn time_text(time: LocalTime, options: ClockOptions) -> String {
    let format = match (options.twelve_hour, options.seconds) {
        (true, true) => "h:mm:ss tt",
        (true, false) => "h:mm tt",
        (false, true) => "HH:mm:ss",
        (false, false) => "HH:mm",
    };
    time.format_time(format)
        .unwrap_or_else(|| format!("{:02}:{:02}", time.hour, time.minute))
}

pub(super) fn next_tick(time: LocalTime, seconds: bool) -> u32 {
    let remaining = 1000 - u32::from(time.milliseconds);
    remaining
        + if seconds {
            0
        } else {
            1000 * (59 - u32::from(time.second))
        }
}

fn hand_fractions(time: LocalTime, seconds: bool) -> [f32; 3] {
    let second = time.second as f32 / 60.0;
    let minute = (time.minute as f32 + if seconds { second } else { 0.0 }) / 60.0;
    [(f32::from(time.hour % 12) + minute) / 12.0, minute, second]
}

pub(super) fn draw(
    canvas: &Canvas,
    s: f32,
    options: ClockOptions,
    time: LocalTime,
    fg: u32,
    accent: u32,
) {
    if options.analog {
        let (cx, cy) = (128.0 * s, if options.date { 78.0 * s } else { 85.0 * s });
        let point = |fraction: f32, radius: f32| {
            let (x, y) = (fraction * std::f32::consts::TAU).sin_cos();
            (
                (cx + x * radius * s).round() as i32,
                (cy - y * radius * s).round() as i32,
            )
        };
        let line = |fraction, from, to, width, color| {
            let (x1, y1) = point(fraction, from);
            let (x2, y2) = point(fraction, to);
            canvas.draw_line(color, width * s, x1, y1, x2, y2);
        };
        for i in 0..12 {
            line(
                i as f32 / 12.0,
                if i % 3 == 0 { 49.0 } else { 53.0 },
                58.0,
                2.0,
                fg,
            );
        }
        let [hour, minute, second] = hand_fractions(time, options.seconds);
        line(hour, 0.0, 31.0, 4.0, fg);
        line(minute, 0.0, 46.0, 3.0, fg);
        if options.seconds {
            line(second, 0.0, 52.0, 1.5, accent);
        }
        canvas.fill_ellipse_f(accent, cx - 3.0 * s, cy - 3.0 * s, 6.0 * s, 6.0 * s);
        canvas.draw_text(
            &time_text(time, options),
            FontKind::Medium,
            14.0 * s,
            box_at(
                s,
                16.0,
                if options.date { 138.0 } else { 148.0 },
                224.0,
                24.0,
            ),
            fg,
            true,
        );
    } else {
        let text = time_text(time, options);
        let text_size = (315.0 / text.chars().count().max(1) as f32).min(51.0);
        canvas.draw_text(
            &text,
            FontKind::SemiBold,
            text_size * s,
            box_at(s, 10.0, if options.date { 41.0 } else { 55.0 }, 236.0, 78.0),
            accent,
            true,
        );
    }
    if options.date {
        let date = time
            .date("ddd, d MMM yyyy")
            .unwrap_or_else(|| format!("{:02}/{:02}/{:04}", time.day, time.month, time.year));
        canvas.draw_text(
            &date,
            FontKind::Regular,
            14.0 * s,
            box_at(
                s,
                12.0,
                if options.analog { 161.0 } else { 116.0 },
                232.0,
                22.0,
            ),
            fg,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_update_and_hands_follow_second_or_minute_boundary() {
        let time = LocalTime {
            hour: 15,
            minute: 30,
            second: 45,
            milliseconds: 250,
            ..LocalTime::default()
        };
        assert_eq!(next_tick(time, true), 750);
        assert_eq!(next_tick(time, false), 14_750);
        assert_eq!(hand_fractions(time, false), [3.5 / 12.0, 0.5, 0.75]);
        assert!(hand_fractions(time, true)[1] > 0.5);
    }
}
