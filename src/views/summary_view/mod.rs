use rune::{Cx, El, Family, Key, TextStyle, col, row, text};
use std::sync::LazyLock;
use std::time::Duration;

// mods
use super::View;
use crate::components::button::{IconPosition, primary_text_button, text_button};
use crate::components::keyboard_hints;
use crate::keyboard::Shortcut;
use crate::keyboard::on_key_up;
use crate::state::State;
use crate::timer::{continue_session, new_session};

pub static SUMMARY_SHORTCUTS: LazyLock<Vec<Shortcut>> = LazyLock::new(|| {
    vec![
        // space bar -> continue session
        Shortcut {
            key: Key::Text(String::from(" ")),
            keycap: "Space",
            label: "Continue session",
            action: continue_session,
        },
        // enter key -> start a new session
        Shortcut {
            key: Key::Enter,
            keycap: "Enter",
            label: "New session",
            action: |s, _tx| new_session(s),
        },
    ]
});

pub static SUMMARY_VIEW: LazyLock<View> = LazyLock::new(|| View {
    el: summary_el,
    shortcuts: SUMMARY_SHORTCUTS.as_slice(),
});

// formatting durations into hours, minutes and seconds
fn format_duration(duration: Duration) -> String {
    let total_seconds: u64 = duration.as_secs();

    let hours: u64 = total_seconds / 3600;
    let minutes: u64 = (total_seconds % 3600) / 60;
    let seconds: u64 = total_seconds % 60;

    return format!("{:02}:{:02}:{:02}", hours, minutes, seconds);
}

fn summary_el(s: &State, _: &mut Cx<State>) -> El {
    // session totals
    let total_duration: Duration = s.total_focus + s.total_break;

    // text styles
    let title_style: TextStyle = TextStyle::new(14.0, 400.0).family(Family::SystemMono);

    let total_style: TextStyle = TextStyle::new(46.0, 500.0)
        .family(Family::SystemMono)
        .tracking(-2.0);

    let stats_style: TextStyle = TextStyle::new(15.0, 400.0).family(Family::SystemMono);

    // session title
    let title: El = text("SESSION SUMMARY")
        .font(title_style)
        .color(s.theme.secondary);

    // total session time
    let total_text: El = text(format_duration(total_duration))
        .font(total_style)
        .color(s.theme.primary);

    // session statistics
    let statistics = [
        ("Focus time", s.total_focus),
        ("Focus overtime", s.total_focus_overtime),
        ("Break time", s.total_break),
        ("Break overtime", s.total_break_overtime),
    ];

    let mut stats_container: El = col().w(300.0).gap(12.0);

    for (label, duration) in statistics {
        let stat: El = text(format!("{}: {}", label, format_duration(duration)))
            .font(stats_style.clone())
            .color(s.theme.secondary);

        stats_container = stats_container.child(stat);
    }

    // session controls
    let continue_button: El =
        text_button(&s.theme, "Continue session", None).on_press_tx(continue_session);

    let new_session_button: El =
        primary_text_button(&s.theme, "New session", None, IconPosition::Left).on_press(
            |s: &mut State| {
                new_session(s);
            },
        );

    let controls: El = row()
        .center()
        .gap(8.0)
        .child(continue_button)
        .child(new_session_button);

    // hints
    let keyboard_hints: El = keyboard_hints(s).pin(Some(0.0), None, Some(0.0), Some(24.0));

    // root
    return col()
        .key("summary-view")
        .on_key_up(on_key_up)
        .w_full()
        .h_full()
        .center()
        .gap(24.0)
        .fill(s.theme.background)
        .child(title)
        .child(total_text)
        .child(stats_container)
        .child(controls)
        .child(keyboard_hints);
}
