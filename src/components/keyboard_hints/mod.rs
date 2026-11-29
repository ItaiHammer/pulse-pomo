use rune::{El, row};

// mods
mod hint;
mod keycap;

use crate::state::State;
use crate::views::get_active_view;
use hint::hint;

pub fn keyboard_hints(s: &State) -> El {
    let mut hints_row: El = row().center().w_full().px(24.0).gaps(8.0, 10.0).flex_wrap();

    // use the active view's hints
    let active_view = get_active_view(s);

    for shortcut in active_view.shortcuts.iter() {
        let pressed: bool = if let Some(value) = &s.pressed_key {
            value == &shortcut.key
        } else {
            false
        };

        hints_row = hints_row.child(hint(&s.theme, shortcut.keycap, shortcut.label, pressed));
    }

    return hints_row;
}
