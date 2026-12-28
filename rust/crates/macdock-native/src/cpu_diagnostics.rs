use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

#[repr(usize)]
#[derive(Clone, Copy)]
pub enum Zone {
    Probe,
    Capture,
    Crop,
    Compose,
    Blur,
    DockPaint,
    Present,
    Widgets,
    WidgetPaint,
    WidgetAffinity,
    Messages,
}

struct Counts {
    calls: AtomicU64,
    wall_ns: AtomicU64,
    kernel: AtomicU64,
    user: AtomicU64,
    cycles: AtomicU64,
}

static COUNTS: [Counts; 11] = [const {
    Counts {
        calls: AtomicU64::new(0),
        wall_ns: AtomicU64::new(0),
        kernel: AtomicU64::new(0),
        user: AtomicU64::new(0),
        cycles: AtomicU64::new(0),
    }
}; 11];

static NAMES: Mutex<Vec<(u32, String, Option<i32>)>> = Mutex::new(Vec::new());

pub(crate) fn name_thread(name: &str, result: Option<i32>) {
    if let Ok(mut names) = NAMES.lock() {
        names.push((crate::window::current_thread_id(), name.into(), result));
    }
}

extern "system" {
    fn GetThreadTimes(
        thread: isize,
        created: *mut [u32; 2],
        exited: *mut [u32; 2],
        kernel: *mut [u32; 2],
        user: *mut [u32; 2],
    ) -> i32;
    fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
}

fn ticks(time: [u32; 2]) -> u64 {
    u64::from(time[1]) << 32 | u64::from(time[0])
}

fn cpu() -> [u64; 3] {
    let (mut created, mut exited, mut kernel, mut user) = ([0; 2], [0; 2], [0; 2], [0; 2]);
    let mut cycles = 0;
    unsafe {
        GetThreadTimes(-2, &mut created, &mut exited, &mut kernel, &mut user);
        QueryThreadCycleTime(-2, &mut cycles);
    }
    [ticks(kernel), ticks(user), cycles]
}

pub struct Span {
    zone: Zone,
    wall: Instant,
    cpu: [u64; 3],
}

impl Span {
    pub fn enter(zone: Zone) -> Self {
        Self {
            zone,
            wall: Instant::now(),
            cpu: cpu(),
        }
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        let [kernel, user, cycles] = cpu();
        let counts = &COUNTS[self.zone as usize];
        counts.calls.fetch_add(1, Relaxed);
        counts
            .wall_ns
            .fetch_add(self.wall.elapsed().as_nanos() as u64, Relaxed);
        counts
            .kernel
            .fetch_add(kernel.saturating_sub(self.cpu[0]), Relaxed);
        counts
            .user
            .fetch_add(user.saturating_sub(self.cpu[1]), Relaxed);
        counts
            .cycles
            .fetch_add(cycles.saturating_sub(self.cpu[2]), Relaxed);
    }
}

pub fn write_snapshot(dir: &str, final_sample: bool) -> std::io::Result<()> {
    use std::io::Write;
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let ms = START.get_or_init(Instant::now).elapsed().as_millis();
    let path = std::path::Path::new(dir).join("cpu-v32.csv");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    if file.metadata()?.len() == 0 {
        writeln!(
            file,
            "ms,final,zona,llamadas,pared_ns,kernel_100ns,usuario_100ns,ciclos"
        )?;
    }
    let [kernel, user, cycles] = cpu();
    writeln!(
        file,
        "{ms},{final_sample},total_dock,0,0,{kernel},{user},{cycles}"
    )?;
    if let Some((kernel, user)) = crate::win32::current_process_cpu() {
        writeln!(
            file,
            "{ms},{final_sample},total_proceso,0,0,{kernel},{user},0"
        )?;
    }
    for (name, counts) in [
        "sonda",
        "captura",
        "recorte",
        "composicion",
        "desenfoque",
        "pintura_dock",
        "presentacion",
        "widgets",
        "pintura_widget",
        "afinidad_widget",
        "mensajes",
    ]
    .into_iter()
    .zip(&COUNTS)
    {
        writeln!(
            file,
            "{ms},{final_sample},{name},{},{},{},{},{}",
            counts.calls.load(Relaxed),
            counts.wall_ns.load(Relaxed),
            counts.kernel.load(Relaxed),
            counts.user.load(Relaxed),
            counts.cycles.load(Relaxed)
        )?;
    }
    if final_sample {
        let mut threads =
            std::fs::File::create(std::path::Path::new(dir).join("hilos-propios-v32.csv"))?;
        writeln!(threads, "TID,Nombre,HRESULT")?;
        if let Ok(names) = NAMES.lock() {
            for (id, name, result) in &*names {
                let status = result.map_or_else(String::new, |code| format!("{code:#010x}"));
                writeln!(threads, "{id},{name},{status}")?;
            }
        }
    }
    Ok(())
}
