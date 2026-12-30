use macdock_finder::model::{favorite_path, SideItem, FAVORITE_LIMIT, GLYPH_FOLDER};
use std::path::Path;

pub(super) fn can_add_favorite_in(items: &[SideItem], path: &str) -> bool {
    let Some(p) = favorite_path(path) else {
        return false;
    };
    items.iter().filter(|i| i.favorite).count() < FAVORITE_LIMIT
        && !items
            .iter()
            .any(|i| i.favorite && i.path.eq_ignore_ascii_case(&p))
}

fn save_favorites(data_dir: &str, items: &[SideItem]) -> bool {
    let dir = Path::new(data_dir);
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let mut text = String::new();
    for item in items.iter().filter(|i| i.favorite) {
        text.push_str(&item.path);
        text.push_str("\r\n");
    }
    let file = dir.join("favoritos.txt");
    let tmp = dir.join(format!("favoritos.txt.{}.tmp", std::process::id()));
    if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, &file).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    true
}

pub(super) fn add_favorite_list(items: &mut Vec<SideItem>, path: &str, data_dir: &str) -> bool {
    if !can_add_favorite_in(items, path) {
        return false;
    }
    let Some(p) = favorite_path(path) else {
        return false;
    };
    let title = Path::new(&p)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| p.clone());
    let count = items.iter().filter(|i| i.favorite).count();
    let pos = (1 + count).min(items.len());
    let mut next = items.clone();
    next.insert(
        pos,
        SideItem {
            title,
            path: p,
            glyph: GLYPH_FOLDER.to_string(),
            favorite: true,
            missing: false,
        },
    );
    if !save_favorites(data_dir, &next) {
        return false;
    }
    *items = next;
    true
}

pub(super) fn remove_favorite_list(
    items: &mut Vec<SideItem>,
    index: usize,
    data_dir: &str,
) -> bool {
    if !items.get(index).is_some_and(|i| i.favorite) {
        return false;
    }
    let mut next = items.clone();
    next.remove(index);
    if !save_favorites(data_dir, &next) {
        return false;
    }
    *items = next;
    true
}

pub(super) fn move_favorite_list(
    items: &mut Vec<SideItem>,
    from: usize,
    to: usize,
    data_dir: &str,
) -> bool {
    if from == 0
        || from == to
        || to == 0
        || from >= items.len()
        || to >= items.len()
        || !items[from].favorite
        || !items[to].favorite
    {
        return false;
    }
    let mut next = items.clone();
    let item = next.remove(from);
    next.insert(to, item);
    if !save_favorites(data_dir, &next) {
        return false;
    }
    *items = next;
    true
}
