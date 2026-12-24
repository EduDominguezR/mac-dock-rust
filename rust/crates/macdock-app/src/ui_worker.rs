//! Ola S: trabajador único reutilizable para el trabajo síncrono
//! pesado (catálogo del Lanzador, lecturas del Centro) y registro de
//! pasos lentos del hilo de UI. La UI nunca espera al trabajador:
//! sondea su canal sin bloquear y pinta esqueleto/datos en caché.

use std::sync::mpsc;
use std::sync::OnceLock;
use std::time::Duration;

type Task = Box<dyn FnOnce() + Send + 'static>;

fn sender() -> &'static mpsc::Sender<Task> {
    static SENDER: OnceLock<mpsc::Sender<Task>> = OnceLock::new();
    SENDER.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Task>();
        std::thread::Builder::new()
            .name("macdock-ui-worker".into())
            .spawn(move || {
                macdock_native::win32::describe_current_worker("macdock-ui-worker");
                while let Ok(task) = rx.recv() {
                    // Un pánico en una tarea no mata al trabajador.
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
                }
            })
            .expect("hilo trabajador");
        tx
    })
}

/// Envía `f` al trabajador único y devuelve el receptor del resultado.
/// La UI sondea con `try_recv`; jamás bloquea esperando.
pub fn submit<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> mpsc::Receiver<T> {
    let (tx, rx) = mpsc::channel::<T>();
    let task: Task = Box::new(move || {
        let _ = tx.send(f());
    });
    let _ = sender().send(task);
    rx
}

/// ¿Venció el plazo desde el envío de una tarea? (plazo de la UI
/// ante un proveedor lento: a los 3 s se muestra «no disponible»).
pub fn expired(start: std::time::Instant, timeout: Duration) -> bool {
    start.elapsed() >= timeout
}

/// Línea de registro para un paso que supera el umbral (100 ms), o
/// None si el paso fue rápido o el registro está apagado.
pub fn stall_line(label: &str, elapsed: Duration, enabled: bool) -> Option<String> {
    let ms = elapsed.as_millis();
    if enabled && ms > 100 {
        Some(format!("stall paso={label} {ms} ms"))
    } else {
        None
    }
}

/// Registra el paso en `error.log` (dedup y rotación de `log_error`)
/// solo si supera 100 ms y el diagnóstico está activo.
pub fn maybe_log_stall(data_dir: &str, enabled: bool, label: &str, elapsed: Duration) {
    if let Some(line) = stall_line(label, elapsed, enabled) {
        crate::log_error(data_dir, &line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stall_line_threshold_and_gate() {
        assert!(stall_line("dock", Duration::from_millis(100), true).is_none());
        assert_eq!(
            stall_line("dock", Duration::from_millis(101), true).as_deref(),
            Some("stall paso=dock 101 ms")
        );
        assert!(stall_line("dock", Duration::from_millis(5000), false).is_none());
    }

    #[test]
    fn slow_provider_never_blocks_poll() {
        // Doble de proveedor lento: el sondeo de la UI regresa al
        // instante con Empty aunque la tarea siga en el trabajador.
        let rx = submit(move || {
            std::thread::sleep(Duration::from_millis(400));
            42u32
        });
        let t0 = std::time::Instant::now();
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Empty));
        assert!(t0.elapsed() < Duration::from_millis(100));
        // El resultado llega cuando la tarea termina.
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(42));
    }

    #[test]
    fn expired_after_three_seconds() {
        // Proveedor simulado de 10 s: la UI decide con el reloj, sin
        // esperar a la tarea; el sondeo regresa enseguida.
        let start = std::time::Instant::now()
            .checked_sub(Duration::from_secs(10))
            .unwrap();
        assert!(expired(start, Duration::from_secs(3)));
        assert!(!expired(std::time::Instant::now(), Duration::from_secs(3)));
        let rx = submit(move || {
            std::thread::sleep(Duration::from_millis(300));
            7u32
        });
        let t0 = std::time::Instant::now();
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Empty));
        assert!(t0.elapsed() < Duration::from_millis(100));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(7));
    }

    #[test]
    fn sixty_submit_poll_cycles_complete() {
        // 60 ciclos enviar/sondear/descartar sin fugas de canal: cada
        // tarea entrega su valor y el receptor se suelta al cerrar.
        for i in 0..60u32 {
            let rx = submit(move || i);
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            loop {
                match rx.try_recv() {
                    Ok(v) => {
                        assert_eq!(v, i);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        assert!(std::time::Instant::now() < deadline, "ciclo {i} colgado");
                        std::thread::yield_now();
                    }
                    Err(mpsc::TryRecvError::Disconnected) => panic!("ciclo {i} desconectado"),
                }
            }
        }
    }

    #[test]
    fn stale_generation_result_is_droppable() {
        // Patrón de generación: un resultado viejo no debe aplicarse;
        // el consumidor lo descarta comparando su etiqueta.
        let rx_old = submit(move || {
            std::thread::sleep(Duration::from_millis(150));
            (1u64, 10u32)
        });
        let rx_new = submit(move || (2u64, 20u32));
        let mut applied: Option<u32> = None;
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut pending = vec![rx_old, rx_new];
        while !pending.is_empty() {
            assert!(std::time::Instant::now() < deadline);
            let mut i = 0;
            while i < pending.len() {
                match pending[i].try_recv() {
                    Ok((gen, val)) => {
                        if gen == 2 {
                            applied = Some(val);
                        }
                        pending.remove(i);
                    }
                    Err(mpsc::TryRecvError::Empty) => i += 1,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        pending.remove(i);
                    }
                }
            }
            std::thread::yield_now();
        }
        assert_eq!(applied, Some(20));
    }
}
