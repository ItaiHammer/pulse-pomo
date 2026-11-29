use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source};
use std::io::Cursor;
use std::sync::LazyLock;

pub const DEFAULT_SFX_VOLUME: f32 = 1.0; // default
static AUDIO_DEVICE: LazyLock<MixerDeviceSink> =
    LazyLock::new(|| DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device"));

// block complete sfx
const BLOCK_COMPLETE: &[u8] = include_bytes!("./assets/audio/block-complete.wav");

pub fn play_block_complete() {
    let audio_data = Cursor::new(BLOCK_COMPLETE);
    let source = Decoder::new(audio_data).expect("Failed to decode audio");
    AUDIO_DEVICE.mixer().add(source.amplify(DEFAULT_SFX_VOLUME));
}
