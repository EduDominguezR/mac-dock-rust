use macdock_battery::PeripheralEntry;
use macdock_native::{gdiplus::RectF, sys};
use macdock_render::canvas::Canvas;
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Wifi,
    Bluetooth,
    Audio,
    Peripherals,
}

impl Kind {
    const ALL: [Self; 4] = [Self::Wifi, Self::Bluetooth, Self::Audio, Self::Peripherals];

    fn label(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::Audio => "Salidas",
            Self::Peripherals => "Periféricos",
        }
    }

    fn settings(self) -> Option<&'static str> {
        match self {
            Self::Wifi => Some("ms-settings:network-wifi"),
            Self::Bluetooth => Some("ms-settings:bluetooth"),
            Self::Audio => Some("ms-settings:sound"),
            Self::Peripherals => None,
        }
    }
}

#[derive(Clone)]
enum Select {
    Wifi { adapter: String, profile: String },
    Audio(String),
}

impl Select {
    fn execute(self) -> bool {
        match self {
            Self::Wifi { adapter, profile } => sys::wifi_connect(&adapter, &profile),
            Self::Audio(id) => sys::set_default_audio_output(&id),
        }
    }
}

struct Row {
    title: String,
    description: String,
    select: Option<Select>,
}

impl Row {
    fn peripheral(entry: &PeripheralEntry, now: i64) -> Self {
        let status = entry.status_text(now, true);
        let description = if entry.connected {
            status
        } else {
            format!("Desconectado · {status}")
        };
        Self {
            title: if entry.name.is_empty() {
                entry.id.clone()
            } else {
                entry.name.clone()
            },
            description,
            select: None,
        }
    }
}

fn load(kind: Kind) -> Result<Vec<Row>, &'static str> {
    let rows = match kind {
        Kind::Wifi => sys::wifi_profiles()
            .map_err(|_| "Windows no pudo enumerar las redes Wi-Fi")?
            .into_iter()
            .map(|network| {
                let saved = network.profile_name.is_some();
                let description = match (network.connected, saved) {
                    (true, _) => format!("Conectada · Señal {} %", network.signal),
                    (_, true) => format!("Guardada · Señal {} %", network.signal),
                    _ => format!("Sin perfil · Señal {} %", network.signal),
                };
                let select = network
                    .profile_name
                    .filter(|_| !network.connected)
                    .map(|profile| Select::Wifi {
                        adapter: network.adapter,
                        profile,
                    });
                Row {
                    title: network.name,
                    description,
                    select,
                }
            })
            .collect(),
        Kind::Bluetooth => {
            let paired = sys::paired_bluetooth_devices();
            let nearby = sys::nearby_bluetooth_devices();
            if paired.is_empty() && nearby.is_err() {
                return Err("Windows no pudo consultar Bluetooth");
            }
            paired
                .into_iter()
                .map(|device| Row {
                    title: device.name,
                    description: if device.connected {
                        "Conectado"
                    } else {
                        "Emparejado, desconectado"
                    }
                    .into(),
                    select: None,
                })
                .chain(nearby.unwrap_or_default().into_iter().map(|device| Row {
                    title: device.name,
                    description: "Cercano · Emparejar en Configuración".into(),
                    select: None,
                }))
                .collect()
        }
        Kind::Audio => sys::audio_outputs()
            .into_iter()
            .map(|device| Row {
                title: device.name,
                description: if device.default {
                    "Predeterminada"
                } else {
                    "Seleccionar salida"
                }
                .into(),
                select: (!device.default).then_some(Select::Audio(device.id)),
            })
            .collect(),
        Kind::Peripherals => vec![],
    };
    Ok(rows)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hit {
    Back,
    Tab(usize),
    Row(usize),
    Reload,
    Settings,
    Apps,
}

type Reply = (Result<Vec<Row>, &'static str>, bool);

pub(crate) struct Drawer {
    kind: Kind,
    rows: Vec<Row>,
    pending: Option<(Instant, mpsc::Receiver<Reply>)>,
    status: Option<&'static str>,
    scroll: usize,
    cursor: usize,
    keyboard: bool,
}

impl Drawer {
    pub(crate) fn new(kind: Kind, peripherals: &[PeripheralEntry]) -> Self {
        let mut drawer = Self {
            kind,
            rows: vec![],
            pending: None,
            status: None,
            scroll: 0,
            cursor: 0,
            keyboard: false,
        };
        drawer.reload(peripherals, None);
        drawer
    }

    fn reload(&mut self, peripherals: &[PeripheralEntry], command: Option<Select>) {
        self.status = None;
        if self.kind == Kind::Peripherals {
            let now = crate::anim_engine::now_ms();
            self.rows = peripherals
                .iter()
                .map(|p| Row::peripheral(p, now))
                .collect();
        } else {
            let kind = self.kind;
            let rx = crate::ui_worker::submit(move || {
                let applied = command.is_none_or(Select::execute);
                (load(kind), applied)
            });
            self.pending = Some((Instant::now() + Duration::from_secs(3), rx));
        }
    }

    pub(crate) fn pending(&self) -> bool {
        self.pending.is_some()
    }

    pub(crate) fn poll(&mut self) -> bool {
        let Some((deadline, rx)) = &self.pending else {
            return false;
        };
        match rx.try_recv() {
            Ok((Ok(rows), applied)) => {
                self.rows = rows;
                if !applied {
                    self.status = Some("Windows no pudo aplicar el cambio");
                }
            }
            Ok((Err(error), _)) => {
                self.rows.clear();
                self.status = Some(error);
            }
            Err(mpsc::TryRecvError::Empty) if Instant::now() < *deadline => return false,
            Err(mpsc::TryRecvError::Empty) => self.status = Some("No disponible"),
            Err(mpsc::TryRecvError::Disconnected) => {
                self.status = Some("No se pudo completar la consulta")
            }
        }
        self.scroll = 0;
        self.cursor = 0;
        self.pending = None;
        true
    }

    fn visible(h: f32) -> usize {
        (((h - 128.0) / 40.0) as usize).max(1)
    }

    pub(crate) fn scroll(&mut self, step: i32, height: f32) {
        self.scroll = self
            .scroll
            .saturating_add_signed(step as isize)
            .min(self.rows.len().saturating_sub(Self::visible(height)));
    }

    fn controls(&self, height: f32, mixer: bool) -> Vec<Hit> {
        let mut keys = vec![
            Hit::Back,
            Hit::Tab(0),
            Hit::Tab(1),
            Hit::Tab(2),
            Hit::Tab(3),
        ];
        keys.extend(
            self.rows
                .iter()
                .enumerate()
                .skip(self.scroll)
                .take(Self::visible(height))
                .filter_map(|(i, row)| {
                    (row.select.is_some() && !self.pending()).then_some(Hit::Row(i))
                }),
        );
        keys.push(Hit::Reload);
        if self.kind.settings().is_some() {
            keys.push(Hit::Settings);
        }
        if mixer && self.kind == Kind::Audio {
            keys.push(Hit::Apps);
        }
        keys
    }

    pub(crate) fn key(
        &mut self,
        key: usize,
        backwards: bool,
        height: f32,
        mixer: bool,
    ) -> Option<Hit> {
        if key == 27 {
            return Some(Hit::Back);
        }
        let controls = self.controls(height, mixer);
        if key == 9 {
            self.cursor = if !self.keyboard {
                if backwards {
                    controls.len() - 1
                } else {
                    0
                }
            } else if backwards {
                (self.cursor + controls.len() - 1) % controls.len()
            } else {
                (self.cursor + 1) % controls.len()
            };
            self.keyboard = true;
        } else if matches!(key, 0x26 | 0x28 | 0x21 | 0x22) {
            let sign = if matches!(key, 0x26 | 0x21) { -1 } else { 1 };
            self.scroll(
                sign * if matches!(key, 0x21 | 0x22) {
                    Self::visible(height) as i32
                } else {
                    1
                },
                height,
            );
        } else if matches!(key, 13 | 32) && self.keyboard {
            return controls.get(self.cursor).copied();
        }
        None
    }

    fn rect(&self, hit: Hit, width: f32, height: f32, scale: f32) -> RectF {
        let (x, y, w, h) = match hit {
            Hit::Back => (12.0, 8.0, 66.0, 28.0),
            Hit::Tab(index) => {
                let w = (width - 24.0) / 4.0;
                (12.0 + index as f32 * w, 41.0, w - 2.0, 29.0)
            }
            Hit::Row(index) => (
                12.0,
                78.0 + index.saturating_sub(self.scroll) as f32 * 40.0,
                width - 24.0,
                38.0,
            ),
            Hit::Reload => (12.0, height - 34.0, 69.0, 26.0),
            Hit::Settings => (85.0, height - 34.0, 94.0, 26.0),
            Hit::Apps => (183.0, height - 34.0, (width - 195.0).max(20.0), 26.0),
        };
        RectF {
            x: x * scale,
            y: y * scale,
            width: w * scale,
            height: h * scale,
        }
    }

    pub(crate) fn hit(&self, x: f32, y: f32, width: f32, height: f32, mixer: bool) -> Option<Hit> {
        self.controls(height, mixer).into_iter().find(|hit| {
            let r = self.rect(*hit, width, height, 1.0);
            x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
        })
    }

    pub(crate) fn activate(&mut self, hit: Hit, peripherals: &[PeripheralEntry]) {
        match hit {
            Hit::Tab(index) if Kind::ALL[index] != self.kind => {
                *self = Self::new(Kind::ALL[index], peripherals)
            }
            Hit::Reload if !self.pending() => self.reload(peripherals, None),
            Hit::Row(index) if !self.pending() => {
                if let Some(command) = self.rows.get(index).and_then(|row| row.select.clone()) {
                    self.reload(peripherals, Some(command));
                }
            }
            Hit::Settings => {
                if let Some(uri) = self.kind.settings() {
                    let _ = macdock_native::shell_execute_open(std::path::Path::new(uri));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn draw(
        &self,
        canvas: &Canvas,
        size: (i32, i32),
        scale: f32,
        light: bool,
        mixer: bool,
    ) {
        let (w, h) = (size.0 as f32 / scale, size.1 as f32 / scale);
        let pal = crate::mixer::palette(light);
        canvas.clear(pal.bg, size.0, size.1);
        let text = |label: &str, r, s, color, centered, strong: bool| {
            canvas.draw_text_named_default(
                label,
                if strong { "Inter SemiBold" } else { "Inter" },
                s * scale,
                r,
                color,
                centered,
                true,
                true,
            );
        };
        let label = |hit| match hit {
            Hit::Back => "‹ Atrás",
            Hit::Tab(i) => Kind::ALL[i].label(),
            Hit::Reload if self.status.is_some() => "Reintentar",
            Hit::Reload => "Actualizar",
            Hit::Settings => "Configuración",
            Hit::Apps => "Aplicaciones",
            Hit::Row(_) => "",
        };
        let controls = self.controls(h, mixer);
        let focus = self
            .keyboard
            .then(|| controls.get(self.cursor).copied())
            .flatten();
        for hit in controls
            .into_iter()
            .filter(|hit| !matches!(hit, Hit::Row(_)))
        {
            let r = self.rect(hit, w, h, scale);
            let active = matches!(hit, Hit::Tab(index) if Kind::ALL[index] == self.kind);
            let radius = r.height / 2.0;
            canvas.fill_rounded_rect(if active { pal.fill } else { pal.hover }, r, radius);
            if focus == Some(hit) {
                canvas.stroke_rounded_rect(pal.focus, (1.5 * scale).max(1.0), r, radius);
            }
            text(
                label(hit),
                r,
                12.0,
                if active { pal.bg } else { pal.ink },
                true,
                active,
            );
        }
        if self.rows.len() > Self::visible(h) {
            let progress = format!(
                "{}–{} de {}",
                self.scroll + 1,
                (self.scroll + Self::visible(h)).min(self.rows.len()),
                self.rows.len()
            );
            text(
                &progress,
                RectF {
                    x: (w - 106.0) * scale,
                    y: 8.0 * scale,
                    width: 94.0 * scale,
                    height: 28.0 * scale,
                },
                11.5,
                pal.sub,
                true,
                false,
            );
        }
        for (index, entry) in self
            .rows
            .iter()
            .enumerate()
            .skip(self.scroll)
            .take(Self::visible(h))
        {
            let r = self.rect(Hit::Row(index), w, h, scale);
            if focus == Some(Hit::Row(index)) {
                let radius = 10.0 * scale;
                canvas.fill_rounded_rect(pal.hover, r, radius);
                canvas.stroke_rounded_rect(pal.focus, (1.5 * scale).max(1.0), r, radius);
            }
            text(
                &entry.title,
                RectF {
                    x: r.x + 6.0 * scale,
                    y: r.y,
                    height: 19.0 * scale,
                    width: r.width - 12.0 * scale,
                },
                13.5,
                pal.ink,
                false,
                true,
            );
            text(
                &entry.description,
                RectF {
                    x: r.x + 6.0 * scale,
                    y: r.y + 19.0 * scale,
                    height: 17.0 * scale,
                    width: r.width - 12.0 * scale,
                },
                11.5,
                if entry.select.is_some() && !self.pending() {
                    pal.ink
                } else {
                    pal.sub
                },
                false,
                false,
            );
        }
        let status = if self.pending() {
            Some("Consultando Windows…")
        } else {
            self.status.or_else(|| {
                self.rows
                    .is_empty()
                    .then_some("No hay dispositivos o redes disponibles")
            })
        };
        if let Some(status) = status {
            let y = if self.rows.is_empty() { 84.0 } else { h - 56.0 };
            text(
                status,
                RectF {
                    x: 12.0 * scale,
                    y: y * scale,
                    width: (w - 24.0) * scale,
                    height: 20.0 * scale,
                },
                11.5,
                pal.sub,
                false,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_query_expires_and_discards_late_reply() {
        let mut drawer = Drawer::new(Kind::Peripherals, &[]);
        let (tx, rx) = mpsc::channel();
        drawer.pending = Some((Instant::now(), rx));
        assert!(drawer.poll());
        assert!(!drawer.pending());
        assert_eq!(drawer.status, Some("No disponible"));
        assert!(tx.send((Ok(Vec::new()), true)).is_err());
        assert!(drawer.controls(420.0, false).contains(&Hit::Reload));
    }

    #[test]
    fn peripherals_drawer_keeps_no_reading_and_scrolls_without_actions() {
        let entries: Vec<_> = (0..12)
            .map(|i| PeripheralEntry::new(&format!("p{i}")))
            .collect();
        let mut drawer = Drawer::new(Kind::Peripherals, &entries);
        assert!(drawer.rows[0].description.starts_with("Desconectado"));
        assert_eq!(drawer.hit(16.0, 86.0, 320.0, 420.0, false), None);
        drawer.scroll(40, 420.0);
        assert_eq!(drawer.scroll, 12 - Drawer::visible(420.0));
        assert_eq!(drawer.key(27, false, 420.0, false), Some(Hit::Back));
    }
}
