use rune::{AppSpec, Cx, El};

// mods
mod theme;

mod state;
use state::{State, initial_state};

mod timer;
use timer::poll;

mod icons;

mod components;

mod keyboard;
use keyboard::on_key;

mod audio;

mod views;
use views::{View, get_active_view};

// app
fn main() {
    // configure windows application icon
    #[cfg(target_os = "windows")]
    rune::set_app_icon_resource(1);

    // define app details
    let mut app = AppSpec::new("Pulse Pomodoro", (450.0, 700.0), initial_state, view);

    app.min_size = Some((400.0, 500.0));

    // fonts
    app.fonts = &[include_bytes!(
        "assets/fonts/geist-mono/GeistMono[wght].ttf"
    )];
    app.families = ("Geist Mono", "Geist Mono");

    app.poll = Some(poll);
    app.on_key = Some(on_key);

    rune::run(app)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let active_view: &View = get_active_view(s);

    return (active_view.el)(s, cx);
}
