use rune::{El, el, row};

// mods
use crate::state::State;

pub fn block_dots(s: &State) -> El {
    let mut container: El = row().gap(8.0);

    // adding all the dots
    for i in 0..4 {
        let mut dot: El = el().size(8.0, 8.0).radius(4.0).fill(s.theme.muted);

        if (i == s.block_number - 1) {
            // current block
            dot = dot.fill(s.theme.primary);
        }

        container = container.child(dot);
    }

    return container;
}
