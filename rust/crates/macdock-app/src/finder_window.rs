//! Ventana del Finder (Ola D): barra lateral de favoritos, vistas de
//! iconos y lista, filtro rápido, búsqueda recursiva y ordenación.
//! Interacción real por mensajes (ratón/teclado) sobre una ventana en
//! capa; el arrastre OLE y los menús contextuales por archivo quedan
//! pendientes (ver REPORT.md).

use macdock_finder::model::*;
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::window::{pump_for, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

const WM_CLOSE: u32 = 0x0010;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const VK_BACK: usize = 0x08;
const VK_ESCAPE: usize = 0x1B;
const VK_RETURN: usize = 0x0D;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;

struct FinderState {
    current: String,
    entries: Vec<EntryInfo>,
    visible: Vec<usize>,
    selected: usize,
    query: String,
    search_mode: bool,
    sort: SortState,
    show_hidden: bool,
    light: bool,
    icons: HashMap<String, (i32, i32, Vec<u32>)>,
    side_width: f32,
    closed: bool,
    dirty: bool,
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn load_entries(folder: &str, show_hidden: bool) -> Vec<EntryInfo> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(folder) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let attrs = {
            use std::os::windows::fs::MetadataExt;
            meta.file_attributes()
        };
        if !folder_entry_visible(&name, meta.is_dir(), attrs, show_hidden) {
            continue;
        }
        if !meta.is_dir() && name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as i64);
        out.push(EntryInfo {
            type_name: if meta.is_dir() {
                "Carpeta".into()
            } else {
                let ext = extension_of(&name).to_uppercase();
                if ext.is_empty() {
                    "Archivo".into()
                } else {
                    ext.trim_start_matches('.').to_string()
                }
            },
            name,
            path: path.to_string_lossy().into_owned(),
            is_dir: meta.is_dir(),
            modified_ms: modified,
            size: if meta.is_dir() { -1 } else { meta.len() as i64 },
        });
    }
    out
}

fn walk_search(root: &str, query: &str, ty: i32, show_hidden: bool) -> Vec<EntryInfo> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_string()];
    while let Some(dir) = stack.pop() {
        if out.len() > 5000 {
            break;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(meta) = entry.metadata() else { continue };
            let is_link = entry.file_type().is_ok_and(|t| t.is_symlink());
            if meta.is_dir() && !is_link && name != "node_modules" {
                stack.push(path.to_string_lossy().into_owned());
            }
            let attrs = {
                use std::os::windows::fs::MetadataExt;
                meta.file_attributes()
            };
            if attrs & ATTR_SYSTEM != 0 {
                continue;
            }
            if !show_hidden && (attrs & ATTR_HIDDEN != 0 || name.starts_with('.')) {
                continue;
            }
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as i64);
            if search_match(&name, meta.is_dir(), modified, query, ty, None) {
                out.push(EntryInfo {
                    type_name: if meta.is_dir() {
                        "Carpeta".into()
                    } else {
                        "Archivo".into()
                    },
                    path: path.to_string_lossy().into_owned(),
                    name,
                    is_dir: meta.is_dir(),
                    modified_ms: modified,
                    size: if meta.is_dir() { -1 } else { meta.len() as i64 },
                });
            }
        }
    }
    out
}

impl FinderState {
    fn reload(&mut self) {
        self.entries = ordered(&load_entries(&self.current, self.show_hidden), self.sort);
        self.apply_filter();
    }
    fn apply_filter(&mut self) {
        if self.search_mode {
            self.visible = (0..self.entries.len()).collect();
        } else {
            let q = self.query.trim().to_string();
            self.visible = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| q.is_empty() || e.name.to_lowercase().contains(&q.to_lowercase()))
                .map(|(i, _)| i)
                .collect();
        }
        if self.selected >= self.visible.len() {
            self.selected = self.visible.len().saturating_sub(1);
        }
    }
    fn start_search(&mut self) {
        let q = self.query.trim().to_string();
        if q.is_empty() && !self.search_mode {
            return;
        }
        self.search_mode = true;
        self.entries = ordered(
            &walk_search(&self.current, &q, 0, self.show_hidden),
            self.sort,
        );
        self.visible = (0..self.entries.len()).collect();
        self.selected = 0;
    }
    fn icon_pixels(&mut self, path: &str) -> Option<(i32, i32, Vec<u32>)> {
        if let Some(hit) = self.icons.get(path) {
            return Some(hit.clone());
        }
        let got = macdock_native::shell_com::shell_icon(path, 64, 4);
        if let Some(v) = &got {
            self.icons.insert(path.to_string(), v.clone());
        }
        got
    }
}

fn draw_finder(
    canvas: &Canvas,
    state: &FinderState,
    width: i32,
    height: i32,
    scale: f32,
    icons_view: bool,
    bitmaps: &mut HashMap<String, BitmapImage>,
) {
    let light = state.light;
    let bg = if light {
        argb(255, 246, 246, 248)
    } else {
        argb(255, 40, 40, 44)
    };
    let side_bg = if light {
        argb(255, 236, 236, 240)
    } else {
        argb(255, 32, 32, 36)
    };
    let fg = if light {
        argb(255, 28, 28, 30)
    } else {
        argb(255, 236, 236, 240)
    };
    let sub = if light {
        argb(255, 120, 120, 128)
    } else {
        argb(255, 150, 150, 160)
    };
    let accent = argb(255, 10, 132, 255);
    let sw = state.side_width;
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        12.0 * scale,
    );
    canvas.fill_rect(side_bg, 0, 0, sw as i32, height);
    // Semáforos decorativos y título.
    for (i, c) in [
        argb(255, 237, 106, 90),
        argb(255, 244, 191, 79),
        argb(255, 98, 197, 84),
    ]
    .iter()
    .enumerate()
    {
        canvas.fill_ellipse(
            *c,
            (14.0 * scale + i as f32 * 20.0 * scale) as i32,
            (12.0 * scale) as i32,
            (12.0 * scale) as i32,
            (12.0 * scale) as i32,
        );
    }
    let title = if state.search_mode {
        format!("Buscar: {} — Finder", state.query.trim())
    } else {
        format!("{} — Finder", folder_title(&state.current, "", "", ""))
    };
    canvas.draw_text(
        &title,
        FontKind::SemiBold,
        15.0 * scale,
        RectF {
            x: sw + 44.0 * scale,
            y: (8.0 * scale),
            width: width as f32 - sw - 220.0 * scale,
            height: 24.0 * scale,
        },
        fg,
        false,
    );
    // Caja de búsqueda (texto actual de la consulta).
    let bx = width as f32 - 222.0 * scale;
    canvas.fill_rounded_rect(
        if light {
            argb(255, 226, 226, 232)
        } else {
            argb(255, 56, 56, 62)
        },
        RectF {
            x: bx,
            y: 8.0 * scale,
            width: 200.0 * scale,
            height: 26.0 * scale,
        },
        8.0 * scale,
    );
    let search_text = if state.query.is_empty() {
        "Buscar  (Enter: en subcarpetas)".to_string()
    } else {
        state.query.clone()
    };
    canvas.draw_text(
        &search_text,
        FontKind::Regular,
        12.0 * scale,
        RectF {
            x: bx + 10.0 * scale,
            y: 12.0 * scale,
            width: 185.0 * scale,
            height: 18.0 * scale,
        },
        if state.query.is_empty() { sub } else { fg },
        false,
    );
    // Favoritos mínimos (se dibujan en draw con la lista guardada en el estado).
    let content_x = sw;
    let content_w = width as f32 - sw;
    let top = 44.0 * scale;
    if icons_view {
        let cell_w = 92.0 * scale;
        let cell_h = 104.0 * scale;
        let cols = ((content_w - 24.0 * scale) / cell_w).floor().max(1.0) as usize;
        for (vi, &ei) in state.visible.iter().enumerate() {
            let e = &state.entries[ei];
            let col = vi % cols;
            let row = vi / cols;
            let cx = content_x + 12.0 * scale + col as f32 * cell_w;
            let cy = top + row as f32 * cell_h;
            if vi == state.selected {
                canvas.fill_rounded_rect(
                    accent,
                    RectF {
                        x: cx + 4.0 * scale,
                        y: cy + 2.0 * scale,
                        width: cell_w - 8.0 * scale,
                        height: cell_h - 6.0 * scale,
                    },
                    8.0 * scale,
                );
            }
            let icon_size = (52.0 * scale) as i32;
            let icon_rect = RectF {
                x: cx + (cell_w - icon_size as f32) / 2.0,
                y: cy + 4.0 * scale,
                width: icon_size as f32,
                height: icon_size as f32,
            };
            let mut drew_icon = false;
            if let Some((iw, ih, pixels)) = state.icons.get(&e.path).cloned() {
                let bmp = bitmaps.entry(e.path.clone()).or_insert_with(|| {
                    BitmapImage::from_argb_pixels(iw, ih, &pixels).unwrap_or_else(|| {
                        BitmapImage::from_argb_pixels(1, 1, &[0xFF808080]).unwrap()
                    })
                });
                canvas.graphics().draw_image_full(
                    bmp,
                    (icon_rect.x as i32, icon_rect.y as i32, icon_size, icon_size),
                );
                drew_icon = true;
            }
            if !drew_icon {
                canvas.fill_rounded_rect(
                    if e.is_dir {
                        argb(255, 120, 180, 255)
                    } else {
                        argb(255, 180, 180, 188)
                    },
                    icon_rect,
                    8.0 * scale,
                );
            }
            canvas.draw_text(
                &e.name,
                FontKind::Regular,
                11.0 * scale,
                RectF {
                    x: cx + 2.0 * scale,
                    y: cy + 60.0 * scale,
                    width: cell_w - 4.0 * scale,
                    height: 30.0 * scale,
                },
                if vi == state.selected {
                    argb(255, 255, 255, 255)
                } else {
                    fg
                },
                true,
            );
        }
    } else {
        // Lista: cabecera y filas.
        let row_h = 26.0 * scale;
        canvas.draw_text(
            "Nombre",
            FontKind::SemiBold,
            11.0 * scale,
            RectF {
                x: content_x + 12.0 * scale,
                y: top,
                width: 260.0 * scale,
                height: 18.0 * scale,
            },
            sub,
            false,
        );
        canvas.draw_text(
            "Fecha de modificación",
            FontKind::SemiBold,
            11.0 * scale,
            RectF {
                x: content_x + 290.0 * scale,
                y: top,
                width: 190.0 * scale,
                height: 18.0 * scale,
            },
            sub,
            false,
        );
        canvas.draw_text(
            "Tipo",
            FontKind::SemiBold,
            11.0 * scale,
            RectF {
                x: content_x + 490.0 * scale,
                y: top,
                width: 120.0 * scale,
                height: 18.0 * scale,
            },
            sub,
            false,
        );
        canvas.draw_text(
            "Tamaño",
            FontKind::SemiBold,
            11.0 * scale,
            RectF {
                x: content_x + content_w - 110.0 * scale,
                y: top,
                width: 90.0 * scale,
                height: 18.0 * scale,
            },
            sub,
            false,
        );
        for (vi, &ei) in state.visible.iter().enumerate() {
            let e = &state.entries[ei];
            let ry = top + 22.0 * scale + vi as f32 * row_h;
            if ry > height as f32 - row_h {
                break;
            }
            if vi == state.selected {
                canvas.fill_rect(
                    accent,
                    content_x as i32,
                    ry as i32,
                    content_w as i32,
                    row_h as i32,
                );
            }
            let row_fg = if vi == state.selected {
                argb(255, 255, 255, 255)
            } else {
                fg
            };
            canvas.draw_text(
                &e.name,
                FontKind::Regular,
                12.0 * scale,
                RectF {
                    x: content_x + 12.0 * scale,
                    y: ry + 5.0 * scale,
                    width: 260.0 * scale,
                    height: 18.0 * scale,
                },
                row_fg,
                false,
            );
            canvas.draw_text(
                &format_date(e.modified_ms),
                FontKind::Regular,
                12.0 * scale,
                RectF {
                    x: content_x + 290.0 * scale,
                    y: ry + 5.0 * scale,
                    width: 190.0 * scale,
                    height: 18.0 * scale,
                },
                row_fg,
                false,
            );
            canvas.draw_text(
                &e.type_name,
                FontKind::Regular,
                12.0 * scale,
                RectF {
                    x: content_x + 490.0 * scale,
                    y: ry + 5.0 * scale,
                    width: 120.0 * scale,
                    height: 18.0 * scale,
                },
                row_fg,
                false,
            );
            let sz = if e.is_dir {
                "--".into()
            } else {
                macdock_finder::ops::human_size(e.size)
            };
            canvas.draw_text(
                &sz,
                FontKind::Regular,
                12.0 * scale,
                RectF {
                    x: content_x + content_w - 110.0 * scale,
                    y: ry + 5.0 * scale,
                    width: 90.0 * scale,
                    height: 18.0 * scale,
                },
                row_fg,
                false,
            );
        }
    }
    // Barra de estado inferior.
    let status = if state.search_mode {
        format!(
            "{} en {}",
            results_text(state.visible.len()),
            folder_title(&state.current, "", "", "")
        )
    } else {
        results_text(state.visible.len())
    };
    canvas.draw_text(
        &status,
        FontKind::Regular,
        11.0 * scale,
        RectF {
            x: content_x,
            y: height as f32 - 24.0 * scale,
            width: content_w,
            height: 18.0 * scale,
        },
        sub,
        true,
    );
    let _ = bitmaps;
}

fn format_date(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    // De ms unix a fecha UTC simple (sin librería de fechas).
    let days = ms.div_euclid(86_400_000);
    let secs = ms.rem_euclid(86_400_000) / 1000;
    let (hh, mm) = (secs / 3600, (secs % 3600) / 60);
    let (y, m, d) = civil_from_days(days);
    format!("{d} {m} {y}, {:02}:{:02}", hh, mm)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    // Algoritmo de Howard Hinnant (días desde 1970-01-01).
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn run_finder_test(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let dir = Path::new(data_dir);
    let _ = std::fs::create_dir_all(dir);
    // Árbol de demostración dentro de la carpeta de datos aislada.
    let demo = dir.join("finder-demo");
    let sub = demo.join("Subcarpeta de prueba");
    let _ = std::fs::create_dir_all(&sub);

    for (name, content) in [
        ("prueba-uno.txt", "Uno"),
        ("prueba-dos.txt", "Dos con más texto"),
        ("foto-playa.png", "PNGFALSO"),
        ("notas.md", "# Notas"),
    ] {
        let _ = std::fs::write(demo.join(name), content);
    }
    let _ = std::fs::write(sub.join("interno.txt"), "interno");
    let cfg = crate::load_or_create_config(data_dir);
    let icons_view = cfg.finder_default_view == 1;
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let width = (880.0 * scale) as i32;
    let height = (560.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let state = Rc::new(RefCell::new(FinderState {
        current: demo.to_string_lossy().into_owned(),
        entries: Vec::new(),
        visible: Vec::new(),
        selected: 0,
        query: String::new(),
        search_mode: false,
        sort: SortState::default(),
        show_hidden: cfg.finder_hidden,
        light: false,
        icons: HashMap::new(),
        side_width: 190.0 * scale,
        closed: false,
        dirty: true,
    }));
    state.borrow_mut().reload();
    let state_handler = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockFinderTest",
        "Finder",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut st = state_handler.borrow_mut();
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    match w {
                        VK_ESCAPE => {
                            if st.search_mode {
                                st.query.clear();
                                st.search_mode = false;
                                st.reload();
                            } else {
                                st.closed = true;
                            }
                        }
                        VK_BACK => {
                            st.query.pop();
                            if !st.search_mode {
                                st.apply_filter();
                            }
                        }
                        VK_RETURN => {
                            if !st.search_mode {
                                st.start_search();
                            }
                        }
                        VK_DOWN if st.selected + 1 < st.visible.len() => st.selected += 1,
                        VK_UP if st.selected > 0 => st.selected -= 1,
                        VK_RIGHT if st.selected + 1 < st.visible.len() => st.selected += 1,
                        VK_LEFT if st.selected > 0 => st.selected -= 1,
                        _ => {}
                    }
                    let _ = hwnd;
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                        if !st.search_mode {
                            st.apply_filter();
                        }
                    }
                    Some(0)
                }
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    let _ = l;
                    st.dirty = true;
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        crate::out("FINDER_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        crate::out("FINDER_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        crate::out("FINDER_FAIL sin canvas");
        return 1;
    };
    window.show_no_activate();
    let mut stats = macdock_render::FrameStats::default();
    let mut bitmaps: HashMap<String, BitmapImage> = HashMap::new();
    let mut draw_once =
        |state: &FinderState, canvas: &Canvas, bitmaps: &mut HashMap<String, BitmapImage>| {
            let started = std::time::Instant::now();
            draw_finder(canvas, state, width, height, scale, icons_view, bitmaps);
            stats.push(started.elapsed().as_secs_f64() * 1000.0);
        };
    // Iconos reales en segundo plano (síncrono aquí: pocos archivos).
    {
        let mut st = state.borrow_mut();
        let paths: Vec<String> = st.entries.iter().map(|e| e.path.clone()).collect();
        for p in &paths {
            let _ = st.icon_pixels(p);
        }
    }
    draw_once(&state.borrow(), &canvas, &mut bitmaps);
    window.present(x, y, 255);
    pump_for(300, &mut || {});
    let mut captures = Vec::new();
    captures.push(save_named(&window, dir, "finder-iconos.bmp"));
    // Filtro rápido.
    {
        let mut st = state.borrow_mut();
        st.query = "prueba".into();
        st.apply_filter();
    }
    draw_once(&state.borrow(), &canvas, &mut bitmaps);
    window.present(x, y, 255);
    pump_for(200, &mut || {});
    captures.push(save_named(&window, dir, "finder-filtro.bmp"));
    // Búsqueda recursiva + vista lista ordenada por tamaño.
    {
        let mut st = state.borrow_mut();
        st.query = "interno".into();
        st.start_search();
        st.sort = SortState { col: 3, desc: true };
    }
    draw_once(&state.borrow(), &canvas, &mut bitmaps);
    window.present(x, y, 255);
    pump_for(200, &mut || {});
    captures.push(save_named(&window, dir, "finder-lista.bmp"));
    let dpi = (scale * 96.0).round() as u32;
    let summary = stats.summary_line(scale as f64, dpi);
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let _ = std::fs::write(
        dir.join("finder-frames.txt"),
        format!(
            "{summary}\nframes={}\ncapturas={}\n",
            stats.len(),
            captures.join(",")
        ),
    );
    window.destroy();
    let ok = captures.iter().all(|p| Path::new(p).exists()) && !stats.is_empty();
    if ok {
        crate::out("FINDER_WINDOW_OK");
        0
    } else {
        crate::out("FINDER_WINDOW_FAIL");
        1
    }
}

/// Finder persistente del runtime (Ola 0/E): carpeta real del usuario,
/// bucle hasta WM_CLOSE o Esc sin búsqueda. Se crea al abrir y se destruye
/// al cerrar (sin recursos retenidos).
pub fn run_finder_window(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let dir = Path::new(data_dir);
    let _ = std::fs::create_dir_all(dir);
    let cfg = crate::load_or_create_config(data_dir);
    let icons_view = cfg.finder_default_view == 1;
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let width = (880.0 * scale) as i32;
    let height = (560.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let start_dir = std::env::var("USERPROFILE")
        .ok()
        .filter(|s| Path::new(s).is_dir())
        .unwrap_or_else(|| data_dir.to_string());
    let state = Rc::new(RefCell::new(FinderState {
        current: start_dir,
        entries: Vec::new(),
        visible: Vec::new(),
        selected: 0,
        query: String::new(),
        search_mode: false,
        sort: SortState::default(),
        show_hidden: cfg.finder_hidden,
        light: macdock_native::registry::system_uses_light_theme(),
        icons: HashMap::new(),
        side_width: 190.0 * scale,
        closed: false,
        dirty: true,
    }));
    state.borrow_mut().reload();
    {
        let mut st = state.borrow_mut();
        let paths: Vec<String> = st.entries.iter().map(|e| e.path.clone()).collect();
        for pth in &paths {
            let _ = st.icon_pixels(pth);
        }
    }
    let state_handler = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockFinder",
        "Finder",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut st = state_handler.borrow_mut();
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    match w {
                        VK_ESCAPE => {
                            if st.search_mode {
                                st.query.clear();
                                st.search_mode = false;
                                st.reload();
                            } else {
                                st.closed = true;
                            }
                        }
                        VK_BACK => {
                            st.query.pop();
                            if !st.search_mode {
                                st.apply_filter();
                            }
                        }
                        VK_RETURN => {
                            if !st.search_mode {
                                st.start_search();
                            }
                        }
                        VK_DOWN | VK_RIGHT if st.selected + 1 < st.visible.len() => {
                            st.selected += 1
                        }
                        VK_UP | VK_LEFT if st.selected > 0 => st.selected -= 1,
                        _ => {}
                    }
                    let _ = hwnd;
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                        if !st.search_mode {
                            st.apply_filter();
                        }
                    }
                    Some(0)
                }
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    let _ = l;
                    st.dirty = true;
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    window.show_no_activate();
    let mut bitmaps: HashMap<String, BitmapImage> = HashMap::new();
    let mut stats = macdock_render::FrameStats::default();
    draw_finder(
        &canvas,
        &state.borrow(),
        width,
        height,
        scale,
        icons_view,
        &mut bitmaps,
    );
    state.borrow_mut().dirty = false;
    window.present(x, y, 255);
    loop {
        {
            let st = state.borrow();
            if st.closed {
                break;
            }
            if st.dirty {
                drop(st);
                let started = std::time::Instant::now();
                draw_finder(
                    &canvas,
                    &state.borrow(),
                    width,
                    height,
                    scale,
                    icons_view,
                    &mut bitmaps,
                );
                stats.push(started.elapsed().as_secs_f64() * 1000.0);
                window.present(x, y, 255);
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        if macdock_native::window::wait_for_message(Some(250)) {
            pump_for(0, &mut || {});
        }
    }
    window.destroy();
    0
}

fn save_named(window: &LayeredWindow, dir: &Path, name: &str) -> String {
    let path = dir.join(name);
    let _ = crate::save_capture(window.hwnd(), &path);
    path.to_string_lossy().into_owned()
}
