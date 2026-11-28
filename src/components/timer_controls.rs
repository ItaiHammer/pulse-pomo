use rune::{El, Icon, row};

// mods
use crate::components::button::{icon_button, text_button};
use crate::icons::{PAUSE_ICON, PLAY_ICON, RESET_ICON, SKIP_ICON};
use crate::state::State;
use crate::timer::{add_minute, is_running, next_block, reset_timer, toggle_timer};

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

    let toggle_button =
        text_button(&s.theme, toggle_label, Some(toggle_icon)).on_press_tx(toggle_timer);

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
