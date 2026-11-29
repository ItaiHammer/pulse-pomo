use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source};
use std::io::Cursor;
use std::sync::LazyLock;

// mods
use crate::state::State;

pub const DEFAULT_MUTED: bool = false;
pub const DEFAULT_VOLUME: f32 = 1.0;
pub const DEFAULT_SFX_VOLUME: f32 = 1.0;
static AUDIO_DEVICE: LazyLock<MixerDeviceSink> =
    LazyLock::new(|| DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device"));

// block complete sfx
pub const BLOCK_COMPLETE_SFX: &[u8] = include_bytes!("./assets/audio/block-complete.wav");

pub fn toggle_mute(s: &mut State) {
    s.is_muted = !s.is_muted;
}

pub fn play_sfx(s: &State, sfx: &'static [u8]) {
    // don't play audio if muted
    if s.is_muted {
        return;
    }

    let audio_data = Cursor::new(sfx);
    let source = Decoder::new(audio_data).expect("Failed to decode audio");

    AUDIO_DEVICE
        .mixer()
        .add(source.amplify(s.volume * s.sfx_volume));
}
