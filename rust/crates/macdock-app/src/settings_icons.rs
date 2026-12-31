use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_render::canvas::Canvas;
use std::cell::OnceCell;

macro_rules! badge {
    ($label:literal, $file:literal) => {
        (
            $label,
            [
                include_bytes!(concat!("../assets/settings/", $file, "-18.png")) as &[u8],
                include_bytes!(concat!("../assets/settings/", $file, "-36.png")) as &[u8],
            ],
        )
    };
}

pub(super) const BADGES: [(&str, [&[u8]; 2]); 17] = [
    badge!("General", "general"),
    badge!("Dock", "dock"),
    badge!("Barra superior", "menu-bar"),
    badge!("Isla dinámica", "island"),
    badge!("Animaciones", "animation"),
    badge!("Apariencia", "appearance"),
    badge!("Spotlight y Finder", "search"),
    badge!("Almacenamiento", "storage"),
    badge!("Windows y energía", "power"),
    badge!("Avanzado", "advanced"),
    badge!("Centro de Control", "control-center"),
    badge!("Lanzador", "launcher"),
    badge!("Volumen por aplicación", "app-volume"),
    badge!("Liquid Glass", "glass"),
    badge!("Reproductor", "player"),
    badge!("Widgets", "widgets"),
    badge!("Periféricos", "peripherals"),
];

pub(super) fn badge_index(section: &str) -> Option<usize> {
    let label = if section == "Sistema" {
        "Windows y energía"
    } else {
        section
    };
    BADGES.iter().position(|(name, _)| *name == label)
}

#[derive(Default)]
pub(super) struct SidebarIcons {
    images: [[OnceCell<Option<BitmapImage>>; 2]; BADGES.len()],
}

impl SidebarIcons {
    pub(super) fn draw(&self, canvas: &Canvas, name: &str, dst: RectF) {
        let Some(index) = badge_index(name) else {
            return;
        };
        let variant = usize::from(dst.width > 18.0);
        let image = self.images[index][variant]
            .get_or_init(|| BitmapImage::from_image_bytes(BADGES[index].1[variant]));
        if let Some(image) = image {
            canvas.draw_image_rect_f(image, dst);
        }
    }
}
