//! `IslandWeather.cs`: caché `clima.txt`
//! (`ticks|ciudad|temperatura|código`, ≤512 B, fresca 30 min) y la
//! validación de la respuesta de Open-Meteo. La red HTTPS entra por
//! `WeatherFetcher` (pendiente WinHTTP en `native`).

use std::path::{Path, PathBuf};

/// Ticks de .NET en el epoch Unix (100 ns desde 0001-01-01).
pub const UNIX_EPOCH_TICKS: i64 = 621_355_968_000_000_000;
pub const TICKS_PER_MINUTE: i64 = 600_000_000;

pub fn ticks_from_unix_ms(ms: i64) -> i64 {
    UNIX_EPOCH_TICKS + ms * 10_000
}

pub fn now_ticks() -> i64 {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    ticks_from_unix_ms(ms)
}

pub trait WeatherFetcher {
    fn geocode(&self, city: &str) -> Option<(f64, f64)>;
    fn forecast(&self, latitude: f64, longitude: f64) -> Option<(f64, i32)>;
}

/// Fetcher real por WinHTTP a Open-Meteo con plazo total de 3,5 s
/// entre la geocodificación y el pronóstico, como `IslandWeather.Get`.
pub struct WinHttpWeatherFetcher {
    started: std::time::Instant,
}

impl Default for WinHttpWeatherFetcher {
    fn default() -> Self {
        Self::new()
    }
}

impl WinHttpWeatherFetcher {
    pub fn new() -> Self {
        WinHttpWeatherFetcher {
            started: std::time::Instant::now(),
        }
    }
    fn remaining_ms(&self) -> Option<i32> {
        let elapsed = self.started.elapsed().as_millis() as i64;
        let remaining = 3500 - elapsed;
        if remaining <= 0 {
            None
        } else {
            Some(remaining as i32)
        }
    }
    fn get_json(&self, url: &str) -> Option<crate::json::Json> {
        let timeout = self.remaining_ms()?;
        let (status, body) = macdock_native::winhttp::get(url, timeout, 32 * 1024)?;
        if status != 200 {
            return None;
        }
        if self.started.elapsed().as_millis() >= 3500 {
            return None;
        }
        crate::json::parse(&String::from_utf8_lossy(&body))
    }
}

impl WeatherFetcher for WinHttpWeatherFetcher {
    fn geocode(&self, city: &str) -> Option<(f64, f64)> {
        let data = self.get_json(&geocode_url(city))?;
        let first = data.get("results")?.as_array()?.first()?;
        Some((
            first.get("latitude")?.as_num()?,
            first.get("longitude")?.as_num()?,
        ))
    }
    fn forecast(&self, latitude: f64, longitude: f64) -> Option<(f64, i32)> {
        let data = self.get_json(&forecast_url(latitude, longitude))?;
        let current = data.get("current")?;
        let temperature = current.get("temperature_2m")?.as_num()?;
        let code = current.get("weather_code")?.as_num()?;
        Some((temperature, code as i32))
    }
}

pub struct NoFetcher;
impl WeatherFetcher for NoFetcher {
    fn geocode(&self, _city: &str) -> Option<(f64, f64)> {
        None
    }
    fn forecast(&self, _lat: f64, _lon: f64) -> Option<(f64, i32)> {
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CacheWeather {
    pub temperature: i32,
    pub code: i32,
}

/// Uri.EscapeDataString reimplementado (sin escapes para A-Za-z0-9-_.~).
pub fn escape_data_string(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn geocode_url(city: &str) -> String {
    format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=es&format=json",
        escape_data_string(city)
    )
}

fn fmt_coord(v: f64) -> String {
    // "0.####" invariante.
    let s = format!("{v:.4}");
    let t = s.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() || t == "-" {
        "0".to_string()
    } else {
        t.to_string()
    }
}

pub fn forecast_url(latitude: f64, longitude: f64) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code",
        fmt_coord(latitude),
        fmt_coord(longitude)
    )
}

/// Lee `clima.txt` (≤512 B): `ticks|ciudad|temp|código`.
pub fn read_cache(path: &Path) -> Option<(String, i32, i32, i64)> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > 512 {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    let parts: Vec<&str> = text.split('|').collect();
    if parts.len() != 4 {
        return None;
    }
    let stamp: i64 = parts[0].trim().parse().ok()?;
    let temperature: i32 = parts[2].trim().parse().ok()?;
    let code: i32 = parts[3].trim().parse().ok()?;
    if !(-100..=100).contains(&temperature) || !(0..=99).contains(&code) {
        return None;
    }
    Some((parts[1].to_string(), temperature, code, stamp))
}

pub fn write_cache(path: &Path, city: &str, temperature: i32, code: i32, now_ticks: i64) {
    let text = format!("{now_ticks}|{city}|{temperature}|{code}");
    let _ = std::fs::write(path, text);
}

/// `IslandWeather.TryLoad` con el transporte inyectado y reloj inyectado.
pub fn try_load(
    cache_path: &Path,
    city: &str,
    now_ticks: i64,
    fetcher: &dyn WeatherFetcher,
) -> Option<CacheWeather> {
    let city = city.trim();
    if city.is_empty() {
        return None;
    }
    if let Some((cached_city, temp, code, stamp)) = read_cache(cache_path) {
        if cached_city.eq_ignore_ascii_case(city)
            && stamp <= now_ticks
            && stamp > now_ticks - TICKS_PER_MINUTE * 30
        {
            return Some(CacheWeather {
                temperature: temp,
                code,
            });
        }
    }
    let weather = fetch_weather(city, fetcher)?;
    write_cache(
        cache_path,
        city,
        weather.temperature,
        weather.code,
        now_ticks,
    );
    Some(weather)
}

pub fn fetch_weather(city: &str, fetcher: &dyn WeatherFetcher) -> Option<CacheWeather> {
    let (lat, lon) = fetcher.geocode(city)?;
    if !(lat.abs() <= 90.0 && lon.abs() <= 180.0) {
        return None;
    }
    let (temperature_f, code) = fetcher.forecast(lat, lon)?;
    // Como en C#: NaN también se rechaza (partial_cmp sin resultado).
    if matches!(
        temperature_f.abs().partial_cmp(&100.0),
        None | Some(std::cmp::Ordering::Greater)
    ) || !(0..=99).contains(&code)
    {
        return None;
    }
    // Math.Round en .NET: ties-to-even.
    let temperature = temperature_f.round_ties_even() as i32;
    Some(CacheWeather { temperature, code })
}

pub fn cache_path(data_dir: &Path) -> PathBuf {
    data_dir.join("clima.txt")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;
    impl WeatherFetcher for Fake {
        fn geocode(&self, city: &str) -> Option<(f64, f64)> {
            if city == "Madrid" {
                Some((40.4168, -3.7038))
            } else {
                None
            }
        }
        fn forecast(&self, _lat: f64, _lon: f64) -> Option<(f64, i32)> {
            Some((21.5, 2))
        }
    }

    #[test]
    fn urls() {
        assert!(geocode_url("São Paulo").contains("name=S%C3%A3o%20Paulo"));
        assert_eq!(
            forecast_url(40.4168, -3.7038),
            "https://api.open-meteo.com/v1/forecast?latitude=40.4168&longitude=-3.7038&current=temperature_2m,weather_code"
        );
    }

    #[test]
    fn fetch_validate_and_cache() {
        let dir = std::env::temp_dir().join(format!("macdock-weather-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = cache_path(&dir);
        let now = ticks_from_unix_ms(1_700_000_000_000);
        let w = try_load(&path, "Madrid", now, &Fake).expect("clima");
        assert_eq!(w.temperature, 22, "21.5 redondea al par");
        assert_eq!(w.code, 2);
        // Caché fresca: sin fetcher también carga.
        let w2 = try_load(&path, "madrid", now + TICKS_PER_MINUTE * 10, &NoFetcher).expect("caché");
        assert_eq!(w2, w);
        // Caducada (>30 min): NoFetcher -> None.
        assert!(try_load(&path, "Madrid", now + TICKS_PER_MINUTE * 31, &NoFetcher).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_cache_rejects_garbage() {
        let dir =
            std::env::temp_dir().join(format!("macdock-weather-test2-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = cache_path(&dir);
        std::fs::write(&path, "no|vale|para|nada").unwrap();
        assert!(read_cache(&path).is_none());
        std::fs::write(&path, "123|Madrid|999|2").unwrap();
        assert!(read_cache(&path).is_none(), "temperatura fuera de rango");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
