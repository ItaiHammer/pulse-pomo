use rune::{El, row};

// mods
mod hint;
mod keycap;

use crate::keyboard::SHORTCUTS;
use crate::state::State;
use hint::hint;

pub fn keyboard_hints(s: &State) -> El {
    let mut hints_row = row().center().gap(16.0);

    for shortcut in SHORTCUTS.iter() {
        let pressed: bool = if let Some(value) = &s.pressed_key {
            value == &shortcut.key
        } else {
            false
        };

        hints_row = hints_row.child(hint(&s.theme, shortcut.keycap, shortcut.label, pressed));
    }

    return hints_row;
}
