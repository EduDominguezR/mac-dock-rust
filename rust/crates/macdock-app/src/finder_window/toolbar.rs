use super::{FinderView, Rect4};

pub(super) const FINDER_VIEWS: [(FinderView, &str); 4] = [
    (FinderView::Icons, "\u{E80A}"),
    (FinderView::List, "\u{E8FD}"),
    (FinderView::Columns, "\u{F0E2}"),
    (FinderView::Gallery, "\u{EB9F}"),
];

pub(super) fn top_controls(width: i32, side: f32, s: f32) -> (Rect4, [Rect4; 4], Rect4) {
    let right = width as f32 - 14.0 * s;
    let search_width = (right - side - 236.0 * s).clamp(68.0 * s, 236.0 * s);
    let search = (right - search_width, 9.0 * s, search_width, 32.0 * s);
    let vx = search.0 - 124.0 * s;
    let views = std::array::from_fn(|i| (vx + i as f32 * 29.0 * s, 12.0 * s, 28.0 * s, 26.0 * s));
    let sort = (vx - 40.0 * s, 12.0 * s, 34.0 * s, 26.0 * s);
    (sort, views, search)
}
