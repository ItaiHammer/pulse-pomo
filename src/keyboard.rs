use rune::{Key, KeyEvent, Tx};
use std::sync::LazyLock;

// mods
use crate::state::State;

use crate::timer::{add_minute, get_remaining, next_block, reset_timer, toggle_timer};

pub struct Shortcut {
    pub key: Key,
    pub keycap: &'static str,
    pub label: &'static str,
    pub action: fn(&mut State, &mut Tx),
}

pub static SHORTCUTS: LazyLock<Vec<Shortcut>> = LazyLock::new(|| {
    vec![
        // up arrow -> +1 min
        Shortcut {
            key: Key::Up,
            keycap: "↑",
            label: "+1 min",
            action: |s, _tx| add_minute(s),
        },
        // space bar -> pause/resume
        Shortcut {
            key: Key::Text(String::from(" ")),
            keycap: "Space",
            label: "Pause/Resume",
            action: toggle_timer,
        },
        // left arrow -> reset
        Shortcut {
            key: Key::Left,
            keycap: "←",
            label: "Reset",
            action: |s, _tx| reset_timer(s),
        },
        // s key -> skip
        Shortcut {
            key: Key::Text(String::from("s")),
            keycap: "S",
            label: "Skip",
            action: next_block,
        },
        // enter key -> continue to the next block
        Shortcut {
            key: Key::Enter,
            keycap: "Enter",
            label: "Next",
            action: |s, tx| {
                // only continue if the current block is complete
                if get_remaining(s) == 0 {
                    next_block(s, tx);
                }
            },
        },
    ]
});

pub fn on_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if tx.key_repeat() {
        return true;
    }

    for shortcut in SHORTCUTS.iter() {
        if shortcut.key == event.key {
            s.pressed_key = Some(shortcut.key.clone());

            (shortcut.action)(s, tx);
            return true;
        }
    }

    return false;
}

pub fn on_key_up(s: &mut State, event: &KeyEvent, _tx: &mut Tx) -> bool {
    if let Some(value) = &s.pressed_key {
        // only clear the pressed state if the released key is the same key currently being highlighted
        if value == &event.key {
            s.pressed_key = None;
            return true;
        }
    }

    return false;
}
