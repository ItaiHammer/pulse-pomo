use rune::{Key, KeyEvent, Tx};

// mods
use crate::state::State;
use crate::views::get_active_view;

pub struct Shortcut {
    pub key: Key,
    pub keycap: &'static str,
    pub label: &'static str,
    pub action: fn(&mut State, &mut Tx),
}

pub fn on_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    // preventing key holding
    if tx.key_repeat() {
        return true;
    }

    // use the active view's shortcuts
    let active_view = get_active_view(s);

    for shortcut in active_view.shortcuts.iter() {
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
