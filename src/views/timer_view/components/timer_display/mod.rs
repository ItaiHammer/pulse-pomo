use rune::{El, col, el};

// mods
mod block_indicator;
mod orb;
mod timer_text;

pub use orb::OrbState;

use crate::state::State;
use block_indicator::block_indicator;
use orb::{ORB_SIZE, orb};
use timer_text::timer_text;

pub fn timer_display(s: &State) -> El {
    // overlay the timer on the orb
    let orb_container: El = el()
        .size(ORB_SIZE, ORB_SIZE)
        .center()
        .child(orb(s).absolute(0.0, 0.0))
        .child(timer_text(s));

    return col()
        .center()
        .gap(28.0)
        .child(block_indicator(s))
        .child(orb_container);
}
