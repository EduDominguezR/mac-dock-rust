use macdock_finder::model::extension_of;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};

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
    let attrs = macdock_native::win32::file_attributes(path)?;
    icon_for_attributes(
        path,
        attrs,
        || macdock_native::shell_com::shell_icon(path, size.min(128), 4),
        macdock_native::shell_com::shell_type_icon,
    )
}

fn icon_for_attributes<T>(
    path: &str,
    attrs: u32,
    local: impl FnOnce() -> Option<T>,
    by_type: impl FnOnce(&str, bool) -> Option<T>,
) -> Option<T> {
    if attrs & (OFFLINE_OR_RECALL | REPARSE_POINT) == 0 {
        return local();
    }
    let directory = attrs & 0x10 != 0;
    let extension = if directory { "" } else { extension_of(path) };
    by_type(extension, directory)
}

pub(super) const ICON_CACHE_MAX: usize = 256;
const IMAGE_WORK_MAX: usize = 32;
static IMAGE_WORK: AtomicUsize = AtomicUsize::new(0);

pub(super) struct ImagePermit;

impl ImagePermit {
    pub(super) fn available() -> bool {
        IMAGE_WORK.load(Ordering::Relaxed) < IMAGE_WORK_MAX
    }

    pub(super) fn acquire() -> Option<Self> {
        IMAGE_WORK
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                (count < IMAGE_WORK_MAX).then_some(count + 1)
            })
            .ok()
            .map(|_| Self)
    }
}

impl Drop for ImagePermit {
    fn drop(&mut self) {
        IMAGE_WORK.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(super) enum IconMsg {
    Done {
        gen: u64,
        path: String,
        image: Option<PixelImage>,
        _permit: ImagePermit,
    },
}

pub(super) enum GalleryImage {
    Thumb(PixelImage),
    Icon(PixelImage),
    Unavailable,
    Blocked(&'static str),
}

pub(super) struct GalleryMsg {
    pub(super) gen: u64,
    pub(super) path: String,
    pub(super) image: GalleryImage,
    pub(super) _permit: ImagePermit,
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

    #[test]
    fn placeholder_fixture_does_not_read_the_temporary_file() {
        let path =
            std::env::temp_dir().join(format!("macdock-marcador-{}.txt", std::process::id()));
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(b"contenido local de prueba").unwrap();
        drop(file);
        let reads = std::cell::Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            std::fs::read(&path).unwrap()
        };
        for attrs in [0x1000, 0x40000, 0x400000, 0x400] {
            assert_eq!(preview_if_local(Some(attrs), read), None);
        }
        assert_eq!(reads.get(), 0);
        assert_eq!(
            preview_if_local(Some(0x80), read).unwrap(),
            b"contenido local de prueba"
        );
        assert_eq!(reads.get(), 1);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn offline_icons_only_pass_type_and_directory_to_shell() {
        for (attrs, expected) in [(0x401000, (".pdf", false)), (0x410, ("", true))] {
            assert_eq!(
                icon_for_attributes(
                    r"C:\OneDrive\documento.pdf",
                    attrs,
                    || panic!("No se debe consultar la ruta del marcador"),
                    |extension, directory| {
                        assert_eq!((extension, directory), expected);
                        Some(1)
                    }
                ),
                Some(1)
            );
        }
    }

    #[test]
    fn shell_returns_type_icons_without_a_source_file() {
        let surface = macdock_native::LayeredSurface::create(0, 16, 16).unwrap();
        let _canvas = macdock_render::canvas::Canvas::from_hdc(surface.dc()).unwrap();
        for (extension, directory) in [(".txt", false), ("", true)] {
            let (width, height, pixels) =
                macdock_native::shell_com::shell_type_icon(extension, directory).unwrap();
            assert!(width > 0 && height > 0);
            assert_eq!(pixels.len(), (width * height) as usize);
            assert!(pixels.iter().any(|pixel| pixel >> 24 != 0));
        }
    }

    #[test]
    fn image_queue_has_a_process_wide_limit() {
        let mut permits: Vec<_> = (0..IMAGE_WORK_MAX)
            .map(|_| ImagePermit::acquire().unwrap())
            .collect();
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(tx
            .send(IconMsg::Done {
                gen: 0,
                path: String::new(),
                image: None,
                _permit: permits.pop().unwrap(),
            })
            .is_ok());
        assert!(ImagePermit::acquire().is_none());
        drop(rx.recv().unwrap());
        assert!(ImagePermit::acquire().is_some());
    }
}
