use rune::El;

// mods
use crate::components::button::icon_button;
use crate::icons::EXIT_ICON;
use crate::state::State;
use crate::timer::end_session;

pub fn exit_button(s: &State) -> El {
    let button: El = icon_button(&s.theme, &EXIT_ICON).on_press(|s: &mut State| {
        end_session(s);
    });

    return button;
}
