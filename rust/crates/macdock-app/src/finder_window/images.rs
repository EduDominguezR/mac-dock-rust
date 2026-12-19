use macdock_finder::model::extension_of;
use std::collections::{HashMap, VecDeque};

pub(super) type PixelImage = (i32, i32, Vec<u32>);

pub(super) const PREVIEW_CLOUD_UNAVAILABLE: &str = "Vista previa no disponible (nube)";
const OFFLINE_OR_RECALL: u32 = 0x1000 | 0x0004_0000 | 0x0040_0000;
const REPARSE_POINT: u32 = 0x0400;

fn preview_if_local<T>(attrs: Option<u32>, read: impl FnOnce() -> T) -> Option<T> {
    attrs
        .is_some_and(|attrs| attrs & (OFFLINE_OR_RECALL | REPARSE_POINT) == 0)
        .then(read)
}

pub(super) fn preview_blocked(path: &str) -> Option<&'static str> {
    let attrs = macdock_native::win32::file_attributes(path);
    if attrs.is_some_and(|attrs| attrs & OFFLINE_OR_RECALL != 0) {
        Some(PREVIEW_CLOUD_UNAVAILABLE)
    } else if preview_if_local(attrs, || ()).is_none() {
        Some("Vista previa no disponible")
    } else {
        None
    }
}

pub(super) fn media_thumbnail_eligible(path: &str) -> bool {
    let ext = extension_of(path).to_lowercase();
    const THUMBS: [&str; 12] = [
        ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp", ".mp4", ".mov", ".mkv", ".avi", ".pdf",
        ".heic",
    ];
    THUMBS.contains(&ext.as_str())
}

pub(super) fn finder_thumbnail(path: &str, size: i32) -> Option<PixelImage> {
    preview_if_local(macdock_native::win32::file_attributes(path), || {
        macdock_native::shell_com::shell_icon(path, size, 8)
    })
    .flatten()
}

pub(super) fn finder_icon_image(path: &str, size: i32) -> Option<PixelImage> {
    preview_if_local(macdock_native::win32::file_attributes(path), || {
        macdock_native::shell_com::shell_icon(path, size.min(128), 4)
    })
    .flatten()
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
    Blocked(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_never_reaches_content_provider() {
        for attrs in [
            None,
            Some(0x1000),
            Some(0x40000),
            Some(0x400000),
            Some(0x400),
        ] {
            assert!(
                preview_if_local(attrs, || panic!("El proveedor no debe abrir la ruta")).is_none()
            );
        }
        assert_eq!(preview_if_local(Some(0x80), || 7), Some(7));
    }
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
