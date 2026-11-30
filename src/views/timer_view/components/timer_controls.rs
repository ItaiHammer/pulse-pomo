use rune::{El, Icon, row};

// mods
use crate::components::button::{IconPosition, icon_button, primary_text_button, text_button};
use crate::icons::{PAUSE_ICON, PLAY_ICON, RESET_ICON, RIGHT_ARROW_ICON, SKIP_ICON};
use crate::state::State;
use crate::timer::{add_minute, get_remaining, is_running, next_block, reset_timer, toggle_timer};

pub fn timer_controls(s: &State) -> El {
    // +1 min button
    let add_minute_button = text_button(&s.theme, "+1m", None).on_press(|s: &mut State| {
        add_minute(s);
    });

    // start/pause button
    let toggle_icon: &'static Icon = if is_running(s) {
        &PAUSE_ICON
    } else {
        &PLAY_ICON
    };

    let toggle_label = if is_running(s) { "Pause" } else { "Start" };

    // start/pause or next block button
    let toggle_button: El = if get_remaining(s) == 0 {
        // prompt the user to move on once the block is completed
        let next_label = if s.is_break {
            "Begin Focus"
        } else {
            "Begin Break"
        };

        primary_text_button(
            &s.theme,
            next_label,
            Some(&RIGHT_ARROW_ICON),
            IconPosition::Right,
        )
        .on_press_tx(next_block)
    } else {
        primary_text_button(
            &s.theme,
            toggle_label,
            Some(toggle_icon),
            IconPosition::Left,
        )
        .on_press_tx(toggle_timer)
    };

    // reset button
    let reset_button = icon_button(&s.theme, &RESET_ICON).on_press(|s: &mut State| {
        reset_timer(s);
    });

    // skip button
    let skip_button = icon_button(&s.theme, &SKIP_ICON).on_press_tx(next_block);

    // Controls container
    row()
        .center()
        .gap(8.0)
        .child(add_minute_button)
        .child(toggle_button)
        .child(reset_button)
        .child(skip_button)
}
