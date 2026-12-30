//! Estado puro del cuadro de periféricos (`PeripheralPopup` en
//! PeripheralBattery.cs): filas visibles según el área, selección que
//! sigue al dispositivo, `EnsureVisible`, rueda y teclado
//! (arriba/abajo/AvPag/RePag/Inicio/Fin/Esc/Intro). Sin dibujo.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupKey {
    Escape,
    Enter,
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAction {
    None,
    Close,
}

/// `RowsThatFit`: (alto-16-Pad*2-HeaderH)/RowH con Pad/HeaderH/RowH redondeados.
pub fn rows_that_fit(area_height: i32, scale: f32) -> i32 {
    let round = |n: f32| (n * scale).round_ties_even() as i32;
    let pad = round(12.0);
    let header_h = round(36.0);
    let row_h = round(52.0).max(1);
    ((area_height - 16 - pad * 2 - header_h).max(0) / row_h).max(1)
}

#[derive(Clone, Debug)]
pub struct PopupListState {
    ids: Vec<String>,
    selected: i32,
    top: i32,
    fit: i32,
}

impl PopupListState {
    pub fn new(fit: i32) -> Self {
        // selectedIndex en C# es un int: empieza en 0.
        PopupListState {
            ids: Vec::new(),
            selected: 0,
            top: 0,
            fit,
        }
    }
    pub fn count(&self) -> i32 {
        self.ids.len() as i32
    }
    pub fn selected_index(&self) -> i32 {
        self.selected
    }
    pub fn scroll_top(&self) -> i32 {
        self.top
    }
    pub fn visible_rows(&self) -> i32 {
        self.count().min(self.fit)
    }
    pub fn last_top(&self) -> i32 {
        (self.count() - self.visible_rows()).max(0)
    }
    pub fn selected_id(&self) -> Option<&str> {
        if self.selected >= 0 && self.selected < self.count() {
            Some(&self.ids[self.selected as usize])
        } else {
            None
        }
    }

    pub fn ensure_visible(&mut self) {
        if self.selected < 0 || self.visible_rows() <= 0 {
            return;
        }
        if self.selected < self.top {
            self.top = self.selected;
        } else if self.selected >= self.top + self.visible_rows() {
            self.top = self.selected - self.visible_rows() + 1;
        }
        self.top = self.top.clamp(0, self.last_top());
    }

    /// `SetEntries`: la selección sigue al id (sin distinción de caso).
    pub fn set_entries(&mut self, ids: &[String]) {
        let keep = self.selected_id().map(|s| s.to_string());
        self.ids = ids.to_vec();
        if let Some(keep) = keep {
            for (i, id) in self.ids.iter().enumerate() {
                if id.eq_ignore_ascii_case(&keep) {
                    self.selected = i as i32;
                    break;
                }
            }
        }
        if self.selected >= self.count() {
            self.selected = (self.count() - 1).max(0);
        }
        self.top = self.top.min(self.last_top());
        self.ensure_visible();
    }

    /// `SelectEntry`: clic en un anillo abre con ese dispositivo elegido.
    pub fn select_entry(&mut self, id: &str) {
        for (i, entry) in self.ids.iter().enumerate() {
            if entry.eq_ignore_ascii_case(id) {
                self.selected = i as i32;
                self.ensure_visible();
                return;
            }
        }
    }

    /// `OnMouseWheel`: delta en unidades de 120 por muesca.
    pub fn wheel(&mut self, delta: i32) {
        self.top = (self.top - delta / 120).clamp(0, self.last_top());
    }

    /// `RowAt`: índice bajo el puntero o -1 (requiere geometría de filas).
    pub fn row_at(&self, y: i32, pad: i32, header_h: i32, row_h: i32) -> i32 {
        if row_h <= 0 || y < pad + header_h {
            return -1;
        }
        let index = self.top + (y - (pad + header_h)) / row_h;
        if index >= self.top && index < self.top + self.visible_rows() && index >= 0 {
            index
        } else {
            -1
        }
    }

    /// `OnKeyDown`: devuelve la acción y si la tecla quedó manejada.
    pub fn key(&mut self, key: PopupKey) -> (bool, PopupAction) {
        match key {
            PopupKey::Escape | PopupKey::Enter => (true, PopupAction::Close),
            PopupKey::Up if self.selected > 0 => {
                self.selected -= 1;
                self.ensure_visible();
                (true, PopupAction::None)
            }
            PopupKey::Down if self.selected + 1 < self.count() => {
                self.selected += 1;
                self.ensure_visible();
                (true, PopupAction::None)
            }
            PopupKey::PageUp => {
                self.selected = (self.selected - self.visible_rows()).max(0);
                self.ensure_visible();
                (true, PopupAction::None)
            }
            PopupKey::PageDown => {
                self.selected = (self.selected + self.visible_rows()).min(self.count() - 1);
                self.ensure_visible();
                (true, PopupAction::None)
            }
            PopupKey::Home => {
                self.selected = 0;
                self.ensure_visible();
                (true, PopupAction::None)
            }
            PopupKey::End => {
                self.selected = (self.count() - 1).max(0);
                self.ensure_visible();
                (true, PopupAction::None)
            }
            _ => (false, PopupAction::None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("dev{i}")).collect()
    }

    #[test]
    fn rows_fit_math() {
        // s=1: Pad12 Header36 Row52 -> (600-16-24-36)/52 = 524/52 = 10
        assert_eq!(rows_that_fit(600, 1.0), 10);
        assert_eq!(rows_that_fit(100, 1.0), 1, "mínimo 1");
    }

    #[test]
    fn navigation_and_scroll() {
        let mut st = PopupListState::new(3);
        st.set_entries(&ids(10));
        assert_eq!(st.selected_index(), 0);
        assert_eq!(st.visible_rows(), 3);
        assert_eq!(st.last_top(), 7);
        for _ in 0..5 {
            assert!(st.key(PopupKey::Down).0);
        }
        assert_eq!(st.selected_index(), 5);
        assert_eq!(st.scroll_top(), 3, "la selección queda visible abajo");
        assert!(st.key(PopupKey::PageDown).0);
        assert_eq!(st.selected_index(), 8);
        assert!(st.key(PopupKey::PageDown).0);
        assert_eq!(st.selected_index(), 9, "PageDown se topa al final");
        assert!(st.key(PopupKey::PageUp).0);
        assert_eq!(st.selected_index(), 6);
        assert!(st.key(PopupKey::Home).0);
        assert_eq!((st.selected_index(), st.scroll_top()), (0, 0));
        assert!(st.key(PopupKey::End).0);
        assert_eq!((st.selected_index(), st.scroll_top()), (9, 7));
        // Rueda: sube el top sin mover la selección.
        st.wheel(120);
        assert_eq!(st.scroll_top(), 6);
        st.wheel(-240);
        assert_eq!(st.scroll_top(), 7, "limitado por LastTop");
        assert_eq!(st.key(PopupKey::Escape), (true, PopupAction::Close));
        assert!(!st.key(PopupKey::Other).0);
    }

    #[test]
    fn selection_follows_device() {
        let mut st = PopupListState::new(3);
        st.set_entries(&ids(5));
        st.select_entry("DEV3");
        assert_eq!(st.selected_index(), 3);
        let mut reordered = ids(5);
        reordered.reverse();
        st.set_entries(&reordered);
        assert_eq!(st.selected_id(), Some("dev3"));
        assert_eq!(st.selected_index(), 1);
        st.set_entries(&ids(2));
        assert_eq!(st.selected_index(), 1, "se limita al nuevo tamaño");
        assert_eq!(st.row_at(0, 12, 36, 52), -1);
        assert_eq!(st.row_at(12 + 36 + 5, 12, 36, 52), st.scroll_top());
    }
}
