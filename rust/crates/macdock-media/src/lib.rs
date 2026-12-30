//! Multimedia: `MediaMonitor.Track` (`MediaMonitor.cs`), parser LRC y
//! caché de `Lyrics.cs`, y caché/validación de clima de
//! `IslandWeather.cs`. La red (HTTPS) no existe en `std`: entra por los
//! traits `LyricsFetcher`/`WeatherFetcher` (pendiente WinHTTP en native).

pub mod json;
pub mod lyrics;
pub mod sha256;
pub mod volume;
pub mod weather;

pub use lyrics::{Line, LyricWord, LyricsFetcher, MAX_LRC_BYTES};
pub use weather::{CacheWeather, WeatherFetcher};

/// `MediaMonitor.Track`. El `Bitmap Art` pasa a ser un identificador de
/// recurso (`art`), porque la identidad (ReferenceEquals) es lo que usa
/// `SamePausedTrack` y la reutilización en `Apply`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub key: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub playing: bool,
    pub art: Option<u64>,
    pub position: f64,
    pub position_stamp: i64,
}

impl Track {
    pub fn new() -> Self {
        Track {
            position: -1.0,
            ..Default::default()
        }
    }
}

/// `MediaMonitor.SamePausedTrack`.
pub fn same_paused_track(previous: Option<&Track>, next: &Track) -> bool {
    let Some(previous) = previous else {
        return false;
    };
    !previous.playing
        && !next.playing
        && previous.key == next.key
        && previous.title == next.title
        && previous.artist == next.artist
        && previous.art == next.art
        && previous.position == next.position
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_paused_rules() {
        let mut a = Track::new();
        a.title = Some("T".into());
        a.artist = Some("A".into());
        a.art = Some(7);
        a.position = 12.5;
        let mut b = a.clone();
        assert!(same_paused_track(Some(&a), &b));
        b.playing = true;
        assert!(!same_paused_track(Some(&a), &b));
        let mut b = a.clone();
        b.position = 13.0;
        assert!(!same_paused_track(Some(&a), &b));
        assert!(!same_paused_track(None, &a));
    }
}
