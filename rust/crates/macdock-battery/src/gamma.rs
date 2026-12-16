//! Rampas gamma de `Saver.cs` (`DisplayBrightness`): validación de la
//! tabla original, serialización base64 (1536 B: R, G, B × 256 × u16 LE)
//! y generación de la tabla atenuada. El marcador `gamma.marker` v2 se
//! escribe/restaura con `macdock-native::write_marker_file`; aplicar la
//! gamma a pantallas reales queda fuera de las pruebas.

pub use macdock_native::sys::{base64_decode, base64_encode};

/// Una rampa: tres canales de 256 entradas u16.
pub type Ramp = ([u16; 256], [u16; 256], [u16; 256]);

/// `RampLooksValid`: último valor > 0 en los tres canales y rojo creciente.
pub fn ramp_looks_valid(ramp: &Ramp) -> bool {
    ramp.0[255] > 0 && ramp.1[255] > 0 && ramp.2[255] > 0 && ramp.0[255] > ramp.0[0]
}

/// `ToB64` de Saver (1536 bytes, R a los 0, G a los 512, B a los 1024).
pub fn ramp_to_base64(ramp: &Ramp) -> String {
    let mut bytes = vec![0u8; 1536];
    for i in 0..256 {
        let o = i * 2;
        bytes[o] = (ramp.0[i] & 0xFF) as u8;
        bytes[o + 1] = (ramp.0[i] >> 8) as u8;
        bytes[512 + o] = (ramp.1[i] & 0xFF) as u8;
        bytes[512 + o + 1] = (ramp.1[i] >> 8) as u8;
        bytes[1024 + o] = (ramp.2[i] & 0xFF) as u8;
        bytes[1024 + o + 1] = (ramp.2[i] >> 8) as u8;
    }
    base64_encode(&bytes)
}

/// `FromB64`: error si no son exactamente 1536 bytes (mensaje del original).
pub fn ramp_from_base64(text: &str) -> Result<Ramp, String> {
    let bytes = base64_decode(text)?;
    if bytes.len() != 1536 {
        return Err(format!("rampa de longitud {}", bytes.len()));
    }
    let mut ramp: Ramp = ([0; 256], [0; 256], [0; 256]);
    for i in 0..256 {
        let o = i * 2;
        ramp.0[i] = u16::from_le_bytes([bytes[o], bytes[o + 1]]);
        ramp.1[i] = u16::from_le_bytes([bytes[512 + o], bytes[512 + o + 1]]);
        ramp.2[i] = u16::from_le_bytes([bytes[1024 + o], bytes[1024 + o + 1]]);
    }
    Ok(ramp)
}

/// `Clamp(val)` de Saver: mínimo 0,10.
pub fn clamp_gamma(value: f32) -> f32 {
    value.clamp(0.10, 1.0)
}

/// Tabla atenuada de `ApplyGamma`: factor 0.45+0.55*clamp, lineal
/// `round(i*256*factor)` con redondeo al par (Math.Round), ≤65535.
pub fn scaled_ramp(value: f32) -> Ramp {
    let factor = 0.45 + 0.55 * clamp_gamma(value) as f64;
    let mut channel = [0u16; 256];
    for (i, v) in channel.iter_mut().enumerate() {
        let scaled = (i as f64 * 256.0 * factor).round_ties_even();
        *v = scaled.clamp(0.0, 65535.0) as u16;
    }
    (channel, channel, channel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_decode("Zm9v").unwrap(), b"foo");
        assert!(base64_decode("Zg=").is_err());
    }

    #[test]
    fn ramp_roundtrip_and_validity() {
        let ramp = scaled_ramp(1.0);
        assert_eq!(ramp.0[255], (255.0f64 * 256.0).round_ties_even() as u16);
        assert!(ramp_looks_valid(&ramp));
        let encoded = ramp_to_base64(&ramp);
        assert_eq!(encoded.len(), 2048);
        assert_eq!(ramp_from_base64(&encoded).unwrap(), ramp);
        assert!(
            ramp_from_base64("Zm9v").is_err(),
            "longitud distinta de 1536"
        );
        let flat: Ramp = ([0; 256], [0; 256], [0; 256]);
        assert!(!ramp_looks_valid(&flat));
    }

    #[test]
    fn scaled_ramp_math() {
        assert_eq!(clamp_gamma(0.0), 0.10);
        assert_eq!(clamp_gamma(5.0), 1.0);
        // factor con val=1 -> 1.0; val=0.1 -> 0.45+0.055=0.505
        let dim = scaled_ramp(0.0);
        assert_eq!(dim.0[0], 0);
        assert_eq!(
            dim.0[255],
            ((255.0f64 * 256.0 * 0.505).round_ties_even()) as u16
        );
        assert_eq!(dim.0, dim.1);
        assert_eq!(dim.1, dim.2);
    }
}
