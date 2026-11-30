use rune::{Cx, El, Key, col, el};
use std::sync::LazyLock;

// mods
mod components;
pub use components::OrbState;
use components::{exit_button, mute_button, progress_bar, timer_controls, timer_display};

use super::View;
use crate::audio::toggle_mute;
use crate::components::keyboard_hints;
use crate::keyboard::{Shortcut, on_key_up};
use crate::state::State;
use crate::timer::{add_minute, end_session, get_remaining, next_block, reset_timer, toggle_timer};

static TIMER_SHORTCUTS: LazyLock<Vec<Shortcut>> = LazyLock::new(|| {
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
        // q -> end session
        Shortcut {
            key: Key::Text(String::from("q")),
            keycap: "Q",
            label: "Quit",
            action: |s, _tx| {
                end_session(s);
            },
        },
        // m key -> toggle mute
        Shortcut {
            key: Key::Text(String::from("m")),
            keycap: "M",
            label: "Mute",
            action: |s, _tx| toggle_mute(s),
        },
    ]
});

pub static TIMER_VIEW: LazyLock<View> = LazyLock::new(|| View {
    el: timer_el,
    shortcuts: TIMER_SHORTCUTS.as_slice(),
});

fn timer_el(s: &State, _: &mut Cx<State>) -> El {
    let exit_button: El = exit_button(s).pin(Some(24.0), Some(24.0), None, None);
    let mute_button: El = mute_button(s).pin(None, Some(24.0), Some(24.0), None);
    let timer_display: El = timer_display(s);
    let progress_bar: El = progress_bar(s);
    let timer_controls: El = timer_controls(s);
    let keyboard_hints: El = keyboard_hints(s).pin(Some(0.0), None, Some(0.0), Some(24.0));

    // root
    let root: El = col()
        .key("timer-view")
        .on_key_up(on_key_up) // handling key releases
        .w_full()
        .h_full()
        .center()
        .gap(16.0)
        .child(exit_button)
        .child(mute_button)
        .child(timer_display)
        .child(el().h(20.0)) // for gap between orb and progress bar
        .child(progress_bar)
        .child(timer_controls)
        .child(keyboard_hints)
        .fill(s.theme.background);

    return root;
}
