/// Caja del pulgar dentro de una pista vertical; `None` si todo cabe.
pub(super) fn scroll_thumb(
    track_y: f32,
    track_h: f32,
    total: usize,
    visible: usize,
    scroll: usize,
    min_thumb: f32,
) -> Option<(f32, f32)> {
    if total <= visible || track_h <= 0.0 {
        return None;
    }
    let th = (track_h * visible as f32 / total as f32).clamp(min_thumb.min(track_h), track_h);
    let max = (total - visible) as f32;
    let ty = track_y + (track_h - th) * (scroll.min(total - visible) as f32 / max);
    Some((ty, th))
}

/// Índice de desplazamiento al arrastrar el pulgar hasta `py`.
pub(super) fn scroll_from_thumb(
    track_y: f32,
    track_h: f32,
    thumb_h: f32,
    total: usize,
    visible: usize,
    py: f32,
) -> usize {
    let max = total.saturating_sub(visible);
    if max == 0 || track_h <= thumb_h {
        return 0;
    }
    let rel = ((py - track_y) / (track_h - thumb_h)).clamp(0.0, 1.0);
    (rel * max as f32).round() as usize
}
