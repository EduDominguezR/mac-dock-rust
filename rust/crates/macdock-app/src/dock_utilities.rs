//! Utilidades del Dock con la barra superior desactivada (B1):
//! `^` abre el desbordamiento nativo de iconos ocultos y el idioma del
//! teclado muestra la distribuci��n del hilo de la ventana en primer plano
//! y abre un menǧ de distribuciones instaladas.

use macdock_native::win32;
use std::cell::RefCell;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutInfo {
    pub hkl: isize,
    pub abbrev: String,
    pub name: String,
}

pub trait DockUtilitiesBackend {
    fn installed_layouts(&self) -> Vec<LayoutInfo>;
    fn foreground_window(&self) -> isize;
    fn layout_of_window(&self, hwnd: isize) -> isize;
    fn post_layout_change(&self, hwnd: isize, hkl: isize) -> bool;
}

/// Calcula la posición del flyout de iconos ocultos encima (o debajo si no
/// cabe arriba) de `anchor`, acotada al área de trabajo del monitor y
/// conservando el tamaño propio de la ventana.
#[cfg(test)]
pub fn overflow_position(
    flyout_rect: (i32, i32, i32, i32),
    dpi: u32,
    work: (i32, i32, i32, i32),
    anchor: (i32, i32),
) -> Option<(i32, i32)> {
    let (left, top, right, bottom) = flyout_rect;
    let w = right - left;
    let h = bottom - top;
    if w <= 0 || h <= 0 {
        return None;
    }
    let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
    let gap = (8.0 * scale).round() as i32;
    let (wl, wt, wr, wb) = work;
    let mut x = anchor.0 - w / 2;
    let mut y = anchor.1 - h - gap;
    x = x.clamp(wl + 4, (wr - w - 4).max(wl + 4));
    if y < wt + 4 {
        y = anchor.1 + gap;
    }
    y = y.clamp(wt + 4, (wb - h - 4).max(wt + 4));
    Some((x, y))
}

/// Busca la ventana visible de desbordamiento propiedad de `explorer.exe`.
#[cfg(feature = "test-harness")]
pub fn find_visible_overflow() -> Option<isize> {
    macdock_native::tray_worker::visible_overflows()
        .into_iter()
        .next()
}

#[cfg(feature = "test-harness")]
pub(crate) fn work_area_for_anchor(
    anchor: Option<(i32, i32)>,
    hwnd: isize,
) -> (i32, i32, i32, i32) {
    let monitors = macdock_native::monitors();
    if let Some((ax, ay)) = anchor {
        if let Some(m) = monitors.iter().find(|m| {
            ax >= m.bounds.left && ax < m.bounds.right && ay >= m.bounds.top && ay < m.bounds.bottom
        }) {
            return (m.work.left, m.work.top, m.work.right, m.work.bottom);
        }
    }
    if let Some(r) = win32::get_window_rect(hwnd) {
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        if let Some(m) = monitors.iter().find(|m| {
            cx >= m.bounds.left && cx < m.bounds.right && cy >= m.bounds.top && cy < m.bounds.bottom
        }) {
            return (m.work.left, m.work.top, m.work.right, m.work.bottom);
        }
    }
    let (wl, wt, ww, wh, _) = crate::primary_work();
    (wl, wt, wl + ww, wt + wh)
}

#[cfg(test)]
fn pending_placement(
    anchor: &mut Option<(i32, i32)>,
    visible: impl FnOnce() -> Option<isize>,
) -> Option<(isize, (i32, i32))> {
    anchor.as_ref()?;
    Some((visible()?, anchor.take()?))
}

/// Duración del saludo acotado (4 s en la primera invocación fría, 1,5 s después).
#[cfg(test)]
pub fn overflow_handshake_timeout(is_first_invoke: bool) -> std::time::Duration {
    if is_first_invoke {
        std::time::Duration::from_millis(4000)
    } else {
        std::time::Duration::from_millis(1500)
    }
}

pub struct RealUtilities;

impl DockUtilitiesBackend for RealUtilities {
    fn installed_layouts(&self) -> Vec<LayoutInfo> {
        win32::keyboard_layout_list()
            .into_iter()
            .map(|hkl| LayoutInfo {
                hkl,
                abbrev: win32::keyboard_layout_abbrev(hkl),
                name: macdock_native::shell_com::keyboard_layout_name(hkl)
                    .unwrap_or_else(|| win32::keyboard_layout_abbrev(hkl)),
            })
            .collect()
    }

    fn foreground_window(&self) -> isize {
        win32::foreground_window()
    }

    fn layout_of_window(&self, hwnd: isize) -> isize {
        if hwnd == 0 {
            return 0;
        }
        let tid = win32::window_thread_id(hwnd);
        if tid == 0 {
            0
        } else {
            win32::thread_keyboard_layout(tid)
        }
    }

    fn post_layout_change(&self, hwnd: isize, hkl: isize) -> bool {
        if hwnd == 0 || hkl == 0 {
            return false;
        }
        macdock_native::post_message(hwnd, 0x0050, 0, hkl)
    }
}

pub struct FakeUtilities {
    layouts: Vec<LayoutInfo>,
    foreground: isize,
    current_hkl: RefCell<isize>,
    switched: RefCell<Vec<(isize, isize)>>,
    overflow_calls: RefCell<usize>,
    overflow_ok: bool,
}

impl FakeUtilities {
    pub fn new(layouts: Vec<LayoutInfo>, foreground: isize, current_hkl: isize) -> Self {
        FakeUtilities {
            layouts,
            foreground,
            current_hkl: RefCell::new(current_hkl),
            switched: RefCell::new(Vec::new()),
            overflow_calls: RefCell::new(0),
            overflow_ok: true,
        }
    }

    pub fn switched(&self) -> Vec<(isize, isize)> {
        self.switched.borrow().clone()
    }

    pub fn overflow_calls(&self) -> usize {
        *self.overflow_calls.borrow()
    }
}

impl DockUtilitiesBackend for FakeUtilities {
    fn installed_layouts(&self) -> Vec<LayoutInfo> {
        self.layouts.clone()
    }

    fn foreground_window(&self) -> isize {
        self.foreground
    }

    fn layout_of_window(&self, hwnd: isize) -> isize {
        if hwnd == self.foreground {
            *self.current_hkl.borrow()
        } else {
            0
        }
    }

    fn post_layout_change(&self, hwnd: isize, hkl: isize) -> bool {
        if hwnd == 0 || hkl == 0 {
            return false;
        }
        self.switched.borrow_mut().push((hwnd, hkl));
        *self.current_hkl.borrow_mut() = hkl;
        true
    }
}

impl FakeUtilities {
    fn open_overflow(&self) -> bool {
        *self.overflow_calls.borrow_mut() += 1;
        self.overflow_ok
    }
}

pub fn new_backend() -> std::rc::Rc<dyn DockUtilitiesBackend> {
    #[cfg(feature = "test-harness")]
    if std::env::var("MACDOCK_TEST_DOCK_UTILS").as_deref() == Ok("falso") {
        return std::rc::Rc::new(FakeUtilities::new(
            vec![
                LayoutInfo {
                    hkl: 0x0409_0409,
                    abbrev: "EN".into(),
                    name: "Inglés (Estados Unidos)".into(),
                },
                LayoutInfo {
                    hkl: 0x0C0A_0C0A,
                    abbrev: "ES".into(),
                    name: "Español (España)".into(),
                },
            ],
            1,
            0x0409_0409,
        ));
    }
    std::rc::Rc::new(RealUtilities)
}

/// ��ndice de la distribuci��n activa comparando primero el HKL completo y
/// luego los 16 bits bajos (el idioma), como hace Windows al publicar el
/// teclado del hilo en primer plano.
pub fn pick_current(layouts: &[LayoutInfo], current_hkl: isize) -> Option<usize> {
    if current_hkl == 0 {
        return None;
    }
    layouts
        .iter()
        .position(|l| l.hkl == current_hkl)
        .or_else(|| {
            layouts
                .iter()
                .position(|l| (l.hkl as usize & 0xFFFF) == (current_hkl as usize & 0xFFFF))
        })
}

/// `^` solo existe con la barra superior apagada y su ajuste activo.
pub fn overflow_item_visible(enabled: bool, menu_bar: bool) -> bool {
    enabled && !menu_bar
}

/// El idioma necesita su ajuste y al menos dos distribuciones instaladas.
pub fn language_item_visible(enabled: bool, menu_bar: bool, installed: usize) -> bool {
    enabled && !menu_bar && installed >= 2
}

/// Etiqueta actual (abreviatura, texto de tooltip) para el hilo en primer plano.
pub fn current_label(backend: &dyn DockUtilitiesBackend) -> Option<(String, String)> {
    let layouts = backend.installed_layouts();
    if layouts.len() < 2 {
        return None;
    }
    let fg = backend.foreground_window();
    let hkl = backend.layout_of_window(fg);
    let idx = pick_current(&layouts, hkl)?;
    let layout = &layouts[idx];
    Some((
        layout.abbrev.clone(),
        format!("Idioma del teclado: {}", layout.name),
    ))
}

/// Filas del menǧ de distribuciones instaladas: `(nombre, es_actual)` y
/// los HKL en el mismo orden. `target_hwnd` es la ventana que ten��a el
/// primer plano al abrir el menǧ (la propia ventana del menǧ puede pasar
/// a primer plano y no debe recibir el cambio).
pub fn layout_menu_for(
    backend: &dyn DockUtilitiesBackend,
    target_hwnd: isize,
) -> (Vec<(String, bool)>, Vec<isize>) {
    let layouts = backend.installed_layouts();
    let current = backend.layout_of_window(target_hwnd);
    let selected = pick_current(&layouts, current);
    let targets = layouts.iter().map(|l| l.hkl).collect();
    let rows = layouts
        .iter()
        .enumerate()
        .map(|(i, l)| (l.name.clone(), Some(i) == selected))
        .collect();
    (rows, targets)
}

pub fn layout_menu(backend: &dyn DockUtilitiesBackend) -> (Vec<(String, bool)>, Vec<isize>) {
    let target = backend.foreground_window();
    layout_menu_for(backend, target)
}

/// Elige una distribuci��n: publica `WM_INPUTLANGCHANGEREQUEST` al hilo de
/// la ventana en primer plano.
pub fn choose_layout(backend: &dyn DockUtilitiesBackend, target_hkl: isize) -> bool {
    let fg = backend.foreground_window();
    backend.post_layout_change(fg, target_hkl)
}

/// Sonda de arnǸs (B1): recorre con proveedores falsos la etiqueta del
/// idioma, el menǧ de distribuciones instaladas y el desbordamiento, sin
/// sintetizar teclas ni tocar la bandeja real. Escribe `b1-utilidades.txt`.
#[cfg(feature = "test-harness")]
pub fn run_harness_probe(data_dir: &str) -> i32 {
    use std::fmt::Write as _;
    let mut lines = String::new();
    let mut ok = true;
    let f = FakeUtilities::new(
        vec![
            LayoutInfo {
                hkl: 0x0C0A_0C0A,
                abbrev: "ES".into(),
                name: "Español (España)".into(),
            },
            LayoutInfo {
                hkl: 0x0409_0409,
                abbrev: "EN".into(),
                name: "Inglés (Estados Unidos)".into(),
            },
        ],
        7,
        0x0C0A_0C0A,
    );
    let label = current_label(&f);
    let label_ok = label
        .as_ref()
        .is_some_and(|(a, n)| a == "ES" && n.contains("Español"));
    let (rows, targets) = layout_menu(&f);
    let menu_ok = rows.len() == 2
        && rows[0] == ("Español (España)".to_string(), true)
        && rows[1] == ("Inglés (Estados Unidos)".to_string(), false)
        && targets == vec![0x0C0A_0C0A, 0x0409_0409];
    let chosen = choose_layout(&f, targets[1]);
    let switched = f.switched();
    let switch_ok = chosen && switched == vec![(7, 0x0409_0409)];
    let (rows_after, _) = layout_menu(&f);
    let mark_ok = rows_after[1].1 && !rows_after[0].1;
    let overflow_ok = f.open_overflow() && f.overflow_calls() == 1;
    let visibility_ok = overflow_item_visible(true, false)
        && !overflow_item_visible(true, true)
        && language_item_visible(true, false, 2)
        && !language_item_visible(true, false, 1)
        && !language_item_visible(true, true, 2);
    ok &= label_ok && menu_ok && switch_ok && mark_ok && overflow_ok && visibility_ok;
    let _ = writeln!(
        lines,
        "etiqueta={} menu={} cambio={} marca={} desbordamiento={} visibilidad={} teclas_sinteticas=0 resultado={}",
        label_ok as i32,
        menu_ok as i32,
        switch_ok as i32,
        mark_ok as i32,
        overflow_ok as i32,
        visibility_ok as i32,
        if ok { "PASS" } else { "FAIL" }
    );
    if let Some((abbrev, name)) = label {
        let _ = writeln!(lines, "inicial={abbrev} {name}");
    }
    let _ = writeln!(lines, "llamadas_desbordamiento={}", f.overflow_calls());
    let _ = writeln!(lines, "cambios={:?}", f.switched());
    let path = std::path::Path::new(data_dir).join("b1-utilidades.txt");
    let _ = std::fs::write(path, lines);
    if ok {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake() -> FakeUtilities {
        FakeUtilities::new(
            vec![
                LayoutInfo {
                    hkl: 0x0409_0409,
                    abbrev: "EN".into(),
                    name: "Inglés (Estados Unidos)".into(),
                },
                LayoutInfo {
                    hkl: 0x0C0A_0C0A,
                    abbrev: "ES".into(),
                    name: "Español (España)".into(),
                },
            ],
            1,
            0x0409_0409,
        )
    }

    #[test]
    fn visibility_rules_preserve_menubar_on_and_single_layout() {
        assert!(!overflow_item_visible(true, true));
        assert!(overflow_item_visible(true, false));
        assert!(!overflow_item_visible(false, false));
        assert!(!language_item_visible(true, true, 3));
        assert!(!language_item_visible(true, false, 1));
        assert!(language_item_visible(true, false, 2));
        assert!(!language_item_visible(false, false, 2));
    }

    #[test]
    fn current_layout_matches_full_hkl_then_language_id() {
        let layouts = fake().installed_layouts();
        assert_eq!(pick_current(&layouts, 0x0C0A_0C0A), Some(1));
        assert_eq!(pick_current(&layouts, 0xFFFF_0C0A), Some(1));
        assert_eq!(pick_current(&layouts, 0), None);
    }

    #[test]
    fn label_uses_foreground_window_thread_layout() {
        let f = fake();
        assert_eq!(
            current_label(&f),
            Some((
                "EN".into(),
                "Idioma del teclado: Inglés (Estados Unidos)".into()
            ))
        );
        f.post_layout_change(1, 0x0C0A_0C0A);
        assert_eq!(current_label(&f).map(|(a, _)| a), Some("ES".into()));
    }

    #[test]
    fn menu_marks_current_and_choice_posts_to_foreground() {
        let f = fake();
        let (rows, targets) = layout_menu(&f);
        assert_eq!(
            rows,
            vec![
                ("Inglés (Estados Unidos)".to_string(), true),
                ("Español (España)".to_string(), false),
            ]
        );
        assert_eq!(targets, vec![0x0409_0409, 0x0C0A_0C0A]);
        assert!(choose_layout(&f, targets[1]));
        assert_eq!(f.switched(), vec![(1, 0x0C0A_0C0A)]);
        let (rows, _) = layout_menu(&f);
        assert!(rows[1].1 && !rows[0].1);
    }

    #[test]
    fn switching_overflow_and_ignoring_empty_requests() {
        let f = fake();
        assert!(!f.post_layout_change(0, 0x0C0A_0C0A));
        assert!(f.switched().is_empty());
        assert!(f.post_layout_change(f.foreground_window(), 0x0C0A_0C0A));
        assert_eq!(f.switched(), vec![(1, 0x0C0A_0C0A)]);
        assert!(f.open_overflow());
        assert_eq!(f.overflow_calls(), 1);
    }

    #[test]
    fn overflow_position_places_above_anchor_and_clamps_to_work_area() {
        // Ancla cerca del centro-abajo a 100 % DPI.
        let pos = overflow_position((0, 0, 200, 120), 96, (0, 0, 1920, 1040), (960, 1000));
        assert_eq!(pos, Some((860, 872)));
        // Ancla muy cerca del borde derecho -> se acota a la derecha.
        let right = overflow_position((0, 0, 200, 120), 96, (0, 0, 1920, 1040), (1910, 1000));
        assert_eq!(right, Some((1716, 872)));
        // Ancla cerca del borde superior -> cae debajo del ancla.
        let top = overflow_position((0, 0, 200, 120), 96, (0, 0, 1920, 1040), (960, 20));
        assert_eq!(top, Some((860, 28)));
        // DPI 150 % aumenta la separación.
        let dpi150 = overflow_position((0, 0, 300, 180), 144, (0, 0, 1920, 1040), (960, 1000));
        assert_eq!(dpi150, Some((810, 808)));
        // Monitor secundario con coordenadas negativas.
        let neg = overflow_position((0, 0, 200, 120), 96, (-1920, 0, 0, 1040), (-1900, 1000));
        assert_eq!(neg, Some((-1916, 872)));
        // Flyout vacío -> None.
        assert_eq!(
            overflow_position((10, 10, 10, 10), 96, (0, 0, 1920, 1040), (500, 500)),
            None
        );
    }

    #[test]
    fn handshake_timeout_is_longer_on_first_cold_invoke() {
        assert_eq!(
            overflow_handshake_timeout(true),
            std::time::Duration::from_millis(4000)
        );
        assert_eq!(
            overflow_handshake_timeout(false),
            std::time::Duration::from_millis(1500)
        );
    }

    #[test]
    fn late_overflow_keeps_its_anchor_until_a_visible_window_is_found() {
        let mut anchor = None;
        for round in 0..300 {
            assert_eq!(
                pending_placement(&mut anchor, || panic!("unexpected lookup")),
                None
            );
            let point = (-1800 + round, 950);
            anchor = Some(point);
            assert_eq!(pending_placement(&mut anchor, || None), None);
            assert_eq!(anchor, Some(point));
            assert_eq!(
                pending_placement(&mut anchor, || Some(21)),
                Some((21, point))
            );
        }
    }

    #[test]
    fn overflow_stays_in_negative_work_area_at_each_scale() {
        let work = (-1920, -120, 0, 920);
        for dpi in [96, 120, 144, 192] {
            let width = 2 * dpi as i32;
            let height = dpi as i32;
            for anchor in [(-1919, -119), (-1919, 918), (-1, 919)] {
                let (x, y) = overflow_position((0, 0, width, height), dpi, work, anchor).unwrap();
                assert!(x >= work.0 && x + width <= work.2);
                assert!(y >= work.1 && y + height <= work.3);
                if anchor.1 == 919 {
                    assert!(y + height < anchor.1);
                }
            }
        }
    }
}
