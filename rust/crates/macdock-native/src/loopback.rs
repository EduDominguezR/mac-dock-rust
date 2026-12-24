use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::time::Duration;
use windows::core::GUID;
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};

pub const WAVE_POINTS: usize = 24;
pub type Waveform = [f32; WAVE_POINTS];

pub fn start() -> Option<Receiver<Waveform>> {
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("macdock-loopback".into())
        .spawn(move || {
            crate::win32::describe_current_worker("macdock-loopback");
            if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok() {
                capture(&tx);
                unsafe { CoUninitialize() };
            }
        })
        .ok()?;
    Some(rx)
}

#[derive(Clone, Copy)]
enum Encoding {
    Float,
    Pcm16,
    Pcm24,
    Pcm32,
}

impl Encoding {
    fn from_format(format: &WAVEFORMATEX, subtype: Option<GUID>) -> Option<Self> {
        const PCM: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
        const FLOAT: GUID = GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
        let tag = match (format.wFormatTag, subtype) {
            (0xfffe, Some(PCM)) => 1,
            (0xfffe, Some(FLOAT)) => 3,
            (tag, _) => tag,
        };
        match (tag, format.wBitsPerSample) {
            (3, 32) => Some(Self::Float),
            (1, 16) => Some(Self::Pcm16),
            (1, 24) => Some(Self::Pcm24),
            (1, 32) => Some(Self::Pcm32),
            _ => None,
        }
    }

    fn read(self, data: &[u8]) -> f32 {
        let value = match self {
            Self::Float => f32::from_le_bytes(data[..4].try_into().unwrap()),
            Self::Pcm16 => f32::from(i16::from_le_bytes([data[0], data[1]])) / 32768.0,
            Self::Pcm24 => i32::from_le_bytes([0, data[0], data[1], data[2]]) as f32 / 2147483648.0,
            Self::Pcm32 => i32::from_le_bytes(data[..4].try_into().unwrap()) as f32 / 2147483648.0,
        };
        if value.is_finite() {
            value.clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }
}

fn open() -> Option<(IAudioClient, IAudioCaptureClient, Encoding, usize)> {
    let endpoints: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
    let endpoint = unsafe { endpoints.GetDefaultAudioEndpoint(eRender, eMultimedia) }.ok()?;
    let client: IAudioClient = unsafe { endpoint.Activate(CLSCTX_ALL, None) }.ok()?;
    let format = unsafe { client.GetMixFormat() }.ok()?;
    if format.is_null() {
        return None;
    }
    // GetMixFormat devuelve WAVEFORMATEX y, si cbSize lo indica, su extensión.
    let (encoding, stride, initialized) = unsafe {
        let header = &*format;
        let subtype = (header.wFormatTag == 0xfffe && header.cbSize >= 22)
            .then(|| (*format.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat);
        let encoding = Encoding::from_format(header, subtype);
        let stride = usize::from(header.nBlockAlign);
        let initialized = encoding.is_some()
            && stride >= usize::from(header.wBitsPerSample / 8)
            && client
                .Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_LOOPBACK,
                    1_000_000,
                    0,
                    format,
                    None,
                )
                .is_ok();
        CoTaskMemFree(Some(format.cast()));
        (encoding, stride, initialized)
    };
    if !initialized {
        return None;
    }
    let capture = unsafe { client.GetService() }.ok()?;
    unsafe { client.Start() }.ok()?;
    Some((client, capture, encoding?, stride))
}

fn capture(tx: &SyncSender<Waveform>) -> Option<()> {
    let (client, capture, encoding, stride) = open()?;
    loop {
        let mut waveform = [0.0; WAVE_POINTS];
        // Acotar el trabajo si llegan paquetes mientras se vacía el búfer.
        for _ in 0..32 {
            if unsafe { capture.GetNextPacketSize() }.ok()? == 0 {
                break;
            }
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
            unsafe { capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None) }.ok()?;
            waveform.fill(0.0);
            if !data.is_null() && frames > 0 && flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 {
                // El puntero solo es válido hasta ReleaseBuffer; solo se copia la onda reducida.
                let frames = frames as usize;
                let bytes = unsafe { std::slice::from_raw_parts(data, frames * stride) };
                for (i, value) in waveform.iter_mut().enumerate() {
                    let offset = (i * frames / WAVE_POINTS) * stride;
                    *value = encoding.read(&bytes[offset..offset + stride]);
                }
            }
            unsafe { capture.ReleaseBuffer(frames) }.ok()?;
        }
        if matches!(tx.try_send(waveform), Err(TrySendError::Disconnected(_))) {
            break;
        }
        std::thread::sleep(Duration::from_millis(33));
    }
    unsafe { client.Stop() }.ok()
}

#[cfg(test)]
mod tests {
    use super::Encoding;

    #[test]
    fn decodes_signed_pcm_and_sanitizes_float() {
        assert_eq!(Encoding::Pcm16.read(&[0, 128]), -1.0);
        assert_eq!(Encoding::Pcm24.read(&[0, 0, 64]), 0.5);
        assert_eq!(Encoding::Pcm32.read(&[0, 0, 0, 192]), -0.5);
        assert_eq!(Encoding::Float.read(&f32::NAN.to_le_bytes()), 0.0);
    }
}
