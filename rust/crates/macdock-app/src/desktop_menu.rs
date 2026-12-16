//! Menú contextual del escritorio (`DesktopMenuAt`, Dock.cs:973):
//! opciones propias estilo Mac (nueva carpeta, Finder, pila,
//! iconos, fondo, Ordenar por/Actualizar por comando) y al final el
//! menú real de Windows (`DesktopShellMenu`) listo para invocar.
//! Los submenús se abren en un segundo menú al elegir el padre.

use crate::context_menu::{run_context_menu, CtxItem};
use macdock_native::shell_menu::{DesktopShellMenu, ShellMenuItem};
use macdock_native::win32;

/// Lo que el bucle del Dock debe hacer tras el menú.
#[derive(Clone, Debug, PartialEq)]
pub enum DesktopOutcome {
    /// Abrir el Finder en esa ruta (escritorio).
    OpenFinderAt(String),
    /// Alternar la pila del Dock (ítem Stack si lo hay).
    ToggleStack,
}

#[derive(Clone)]
enum DesktopAction {
    NewFolder,
    OpenFinder,
    ToggleStack,
    ToggleIcons,
    Background,
    SortMenu,
    Sort(u32),
    Refresh,
    ShellLeaf(u32),
    ShellSubmenu(Vec<ShellMenuItem>),
}

struct Row {
    item: CtxItem,
    action: Option<DesktopAction>,
}

fn simple(label: &str, action: DesktopAction) -> Row {
    Row {
        item: CtxItem::new(label),
        action: Some(action),
    }
}

fn sep_row() -> Row {
    Row {
        item: CtxItem::sep(),
        action: None,
    }
}

/// Copia de un nivel del menú real de Windows a filas propias
/// (hojas con su ID; padres con sus hijos para el segundo nivel).
fn shell_rows(items: &[ShellMenuItem]) -> Vec<Row> {
    items
        .iter()
        .map(|it| match it {
            ShellMenuItem::Separator => sep_row(),
            ShellMenuItem::Entry(entry) => {
                let mut item = CtxItem::new(&entry.text);
                item.enabled = entry.enabled;
                item.checked = entry.checked;
                let action = if entry.children.is_empty() {
                    entry.id.map(DesktopAction::ShellLeaf)
                } else {
                    Some(DesktopAction::ShellSubmenu(entry.children.clone()))
                };
                Row { item, action }
            }
        })
        .collect()
}

fn sort_rows() -> Vec<Row> {
    [
        "Nombre",
        "Tamaño",
        "Tipo de elemento",
        "Fecha de modificación",
    ]
    .iter()
    .enumerate()
    .map(|(i, name)| simple(name, DesktopAction::Sort(0x7602 + i as u32)))
    .collect()
}

fn build_rows(shell: Option<&[ShellMenuItem]>, icons_visible: bool, has_stack: bool) -> Vec<Row> {
    let mut rows = vec![
        simple("Nueva carpeta", DesktopAction::NewFolder),
        simple("Abrir el escritorio en Finder", DesktopAction::OpenFinder),
    ];
    if has_stack {
        rows.push(simple(
            "Ver lo que hay en el escritorio (pila)",
            DesktopAction::ToggleStack,
        ));
    }
    rows.push(simple(
        if icons_visible {
            "Ocultar iconos del escritorio"
        } else {
            "Mostrar iconos del escritorio"
        },
        DesktopAction::ToggleIcons,
    ));
    rows.push(simple(
        "Cambiar fondo de pantalla...",
        DesktopAction::Background,
    ));
    rows.push(sep_row());
    rows.push(simple("Ordenar por", DesktopAction::SortMenu));
    rows.push(simple("Actualizar", DesktopAction::Refresh));
    rows.push(sep_row());
    if let Some(items) = shell {
        rows.extend(shell_rows(items));
    }
    while matches!(rows.last(), Some(r) if r.item.separator) {
        rows.pop();
    }
    rows
}

fn create_new_folder(desktop: &std::path::Path) {
    for i in 0..100 {
        let name = if i == 0 {
            "Nueva carpeta".to_string()
        } else {
            format!("Nueva carpeta ({i})")
        };
        if std::fs::create_dir(desktop.join(&name)).is_ok() {
            return;
        }
    }
}

/// Muestra el menú y resuelve submenús (Ordenar por y los del shell)
/// abriendo niveles sucesivos hasta una hoja.
fn pick(x: i32, y: i32, light: bool, rows: &[Row]) -> Option<DesktopAction> {
    let items: Vec<CtxItem> = rows.iter().map(|r| r.item.clone()).collect();
    let choice = run_context_menu(x, y, &items, light)?;
    match rows.get(choice)?.action.clone()? {
        DesktopAction::ShellSubmenu(children) => pick(x, y, light, &shell_rows(&children)),
        DesktopAction::SortMenu => pick(x, y, light, &sort_rows()),
        action => Some(action),
    }
}

/// Menú del escritorio en (`x`, `y`) de pantalla; `owner` es el HWND
/// del Dock (dueño del menú real de Windows). Devuelve lo que el
/// bucle del Dock debe abrir, si la elección lo requiere.
pub fn run_desktop_menu(
    x: i32,
    y: i32,
    owner: macdock_native::Hwnd,
    light: bool,
    has_stack: bool,
) -> Option<DesktopOutcome> {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let desktop = macdock_native::desktop_folder()?;
    let desktop_s = desktop.to_string_lossy().into_owned();
    let shell = DesktopShellMenu::read(owner);
    let shell_items: Option<Vec<ShellMenuItem>> = shell.as_ref().map(|(_, items)| items.clone());
    let rows = build_rows(
        shell_items.as_deref(),
        win32::desktop_icons_visible(),
        has_stack,
    );
    let action = pick(x, y, light, &rows)?;
    match action {
        DesktopAction::NewFolder => {
            create_new_folder(&desktop);
            Some(DesktopOutcome::OpenFinderAt(desktop_s))
        }
        DesktopAction::OpenFinder => Some(DesktopOutcome::OpenFinderAt(desktop_s)),
        DesktopAction::ToggleStack => Some(DesktopOutcome::ToggleStack),
        DesktopAction::ToggleIcons => {
            win32::toggle_desktop_icons();
            None
        }
        DesktopAction::Background => {
            macdock_native::shell_execute_open(std::path::Path::new(
                "ms-settings:personalization-background",
            ));
            None
        }
        DesktopAction::Sort(cmd) => {
            win32::send_desktop_command(cmd as usize);
            None
        }
        DesktopAction::Refresh => {
            win32::send_desktop_command(0x7103);
            None
        }
        DesktopAction::ShellLeaf(id) => {
            if let Some((menu, _)) = &shell {
                menu.invoke(id);
            }
            None
        }
        DesktopAction::ShellSubmenu(_) | DesktopAction::SortMenu => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str, id: Option<u32>, children: Vec<ShellMenuItem>) -> ShellMenuItem {
        ShellMenuItem::Entry(macdock_native::shell_menu::ShellMenuEntry {
            text: text.to_string(),
            enabled: true,
            checked: false,
            id,
            children,
        })
    }

    #[test]
    fn build_rows_structure_and_shell_mapping() {
        let shell = vec![
            ShellMenuItem::Separator,
            entry("Pegar", Some(11), vec![]),
            entry("Nuevo", None, vec![entry("Carpeta", Some(21), vec![])]),
            ShellMenuItem::Separator,
        ];
        let rows = build_rows(Some(&shell), true, true);
        assert_eq!(rows[0].item.label, "Nueva carpeta");
        assert_eq!(rows[1].item.label, "Abrir el escritorio en Finder");
        assert_eq!(rows[2].item.label, "Ver lo que hay en el escritorio (pila)");
        assert_eq!(rows[3].item.label, "Ocultar iconos del escritorio");
        assert_eq!(rows[4].item.label, "Cambiar fondo de pantalla...");
        assert!(rows[5].item.separator);
        assert_eq!(rows[6].item.label, "Ordenar por");
        assert_eq!(rows[7].item.label, "Actualizar");
        assert!(rows[8].item.separator);
        // El separador inicial del shell se conserva tras el nuestro;
        // el final se recorta (como el juez al cerrar el menú).
        assert!(rows[9].item.separator);
        assert_eq!(rows[10].item.label, "Pegar");
        assert!(matches!(
            rows[10].action,
            Some(DesktopAction::ShellLeaf(11))
        ));
        assert!(matches!(
            rows[11].action,
            Some(DesktopAction::ShellSubmenu(_))
        ));
        assert!(matches!(rows.last(), Some(r) if !r.item.separator));

        // Sin pila y con iconos ocultos: ni fila de pila ni separador final.
        let rows = build_rows(None, false, false);
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[2].item.label, "Mostrar iconos del escritorio");

        // Ordenar por: comandos 0x7602..
        let sorts = sort_rows();
        assert!(matches!(sorts[0].action, Some(DesktopAction::Sort(0x7602))));
        assert!(matches!(sorts[3].action, Some(DesktopAction::Sort(0x7605))));
    }
}
