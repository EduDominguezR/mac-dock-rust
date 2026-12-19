use macdock_finder::model::extension_of;
use std::collections::{HashMap, VecDeque};

pub(super) type PixelImage = (i32, i32, Vec<u32>);

pub(super) fn media_thumbnail_eligible(path: &str) -> bool {
    let ext = extension_of(path).to_lowercase();
    const THUMBS: [&str; 12] = [
        ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp", ".mp4", ".mov", ".mkv", ".avi", ".pdf",
        ".heic",
    ];
    THUMBS.contains(&ext.as_str())
}

pub(super) fn finder_thumbnail(path: &str, size: i32) -> Option<PixelImage> {
    macdock_native::shell_com::shell_icon(path, size, 8)
}

pub(super) fn finder_icon_image(path: &str, size: i32) -> Option<PixelImage> {
    macdock_native::shell_com::shell_icon(path, size.min(128), 4)
}

pub(super) const ICON_CACHE_MAX: usize = 256;

pub(super) enum IconMsg {
    Done {
        gen: u64,
        path: String,
        image: Option<PixelImage>,
    },
}

pub(super) enum GalleryImage {
    Thumb(PixelImage),
    Icon(PixelImage),
    Unavailable,
}

pub(super) struct GalleryMsg {
    pub(super) gen: u64,
    pub(super) path: String,
    pub(super) image: GalleryImage,
}

pub(super) fn cache_put_icon(
    map: &mut HashMap<String, Option<PixelImage>>,
    order: &mut VecDeque<String>,
    path: String,
    image: Option<PixelImage>,
) -> bool {
    if !map.contains_key(&path) {
        order.push_back(path.clone());
    }
    map.insert(path, image);
    let mut evicted = false;
    while map.len() > ICON_CACHE_MAX {
        let Some(old) = order.pop_front() else {
            break;
        };
        if map.remove(&old).is_some() {
            evicted = true;
        }
    }
    evicted
}
