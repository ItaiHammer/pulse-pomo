use rune::Tx;
use std::time::Duration;

// mods
use super::timing::{get_elapsed, is_running};
use crate::audio::{BLOCK_COMPLETE_SFX, play_sfx};
use crate::state::State;

pub fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    if is_running(s) {
        tx.wake_after(Duration::from_millis(250));
    }

    let elapsed: u64 = get_elapsed(s).as_secs();
    let changed: bool = elapsed != s.last_displayed_second;

    // audio check for block complete
    if s.last_displayed_second < s.duration_seconds && elapsed >= s.duration_seconds {
        play_sfx(s, BLOCK_COMPLETE_SFX);
    }

    s.last_displayed_second = elapsed;

    // rune doesn't animate polling updates by default
    // enable animations when the time changes
    if changed {
        tx.animated();
    }

    return changed;
}
