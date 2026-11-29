use rune::{El, Icon};

// mods
use crate::audio::toggle_mute;
use crate::components::button::icon_button;
use crate::icons::{MUTE_ICON, VOLUME_ICON};
use crate::state::State;

pub fn mute_button(s: &State) -> El {
    let icon: &'static Icon = if s.is_muted { &MUTE_ICON } else { &VOLUME_ICON };
    let button: El = icon_button(&s.theme, icon).on_press(|s: &mut State| {
        toggle_mute(s);
    });

    return button;
}
