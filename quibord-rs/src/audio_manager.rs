use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy)]
pub enum SoundType {
    Click,
    Error,
    Success,
}

pub struct AudioManager {
    _stream: Option<OutputStream>,
    _stream_handle: Option<rodio::OutputStreamHandle>,
    enabled: Arc<Mutex<bool>>,
    // We'll use Option<&'static [u8]> to allow embedding later
}

impl AudioManager {
    pub fn new() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };

        Self {
            _stream: stream,
            _stream_handle: stream_handle,
            enabled: Arc::new(Mutex::new(true)),
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if let Ok(mut e) = self.enabled.lock() {
            *e = enabled;
        }
    }

    pub fn play(&self, sound: SoundType) {
        if let Ok(enabled) = self.enabled.lock() {
            if !*enabled {
                return;
            }
        }

        let handle = match &self._stream_handle {
            Some(h) => h,
            None => return,
        };

        // Static sound data embedded in the binary
        let data: Option<&'static [u8]> = match sound {
            SoundType::Click => Some(include_bytes!("../assets/sounds/click.ogg")),
            SoundType::Error => Some(include_bytes!("../assets/sounds/error.ogg")),
            SoundType::Success => Some(include_bytes!("../assets/sounds/success.ogg")),
        };

        if let Some(bytes) = data {
            let cursor = Cursor::new(bytes);
            if let Ok(source) = Decoder::new(cursor) {
                if let Ok(sink) = Sink::try_new(handle) {
                    sink.append(source);
                    sink.detach();
                }
            }
        }
    }
}

impl Default for AudioManager {
    fn default() -> Self {
        Self::new()
    }
}
