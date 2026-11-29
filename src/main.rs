use rune::{AppSpec, Cx, El, Family, TextStyle, Tx, col, el, row, text};

// mods
mod theme;

mod state;
use state::{State, initial_state};

mod timer;
use timer::poll;

mod icons;

mod components;
use components::{keyboard_hints, mute_button, progress_bar, timer_controls, timer_display};

mod keyboard;
use keyboard::{on_key, on_key_up};

mod audio;

// app
fn main() {
    let mut app = AppSpec::new("Pulse Pomodoro", (480.0, 650.0), initial_state, view);

    app.min_size = Some((480.0, 500.0));

    app.poll = Some(poll);
    app.on_key = Some(on_key);

    rune::run(app)
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let timer_display: El = timer_display(s);
    let progress_bar: El = progress_bar(s);
    let timer_controls: El = timer_controls(s);
    let keyboard_hints: El = keyboard_hints(s).pin(Some(0.0), None, Some(0.0), Some(24.0));
    let mute_button: El = mute_button(s).pin(None, Some(24.0), Some(24.0), None);

    // root
    let root: El = col()
        .on_key_up(on_key_up) // handling key releases
        .w_full()
        .h_full()
        .center()
        .gap(16.0)
        .child(mute_button)
        .child(timer_display)
        .child(progress_bar)
        .child(timer_controls)
        .child(keyboard_hints)
        .fill(s.theme.background);

    return root;
}
