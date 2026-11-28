use rune::{Curve, Easing, El, Family, TextStyle, col, text};

// mods
use crate::state::State;
use crate::timer::{get_overtime, get_remaining};

pub fn timer_display(s: &State) -> El {
    // live values
    let remaining: u64 = get_remaining(s);
    let overtime: u64 = get_overtime(s);
    let minutes: u64 = remaining / 60;
    let seconds: u64 = remaining % 60;

    // container
    // container
    let container: El = col().center().gap(2.0);

    // timer text
    let timer_text_style: TextStyle = TextStyle::new(75.9, 500.0)
        .family(Family::SystemMono)
        .tracking(-4.125);

    let timer_text: El = text(format!("{:02}:{:02}", minutes, seconds))
        .color(s.theme.primary)
        .font(timer_text_style);

    // overtime text
    let overtime_text_style: TextStyle = TextStyle::new(20.0, 400.0)
        .family(Family::SystemMono)
        .tracking(-0.5);

    let overtime_text: El = text(format!("+{:02}:{:02}", overtime / 60, overtime % 60))
        .color(s.theme.secondary)
        .font(overtime_text_style)
        // hide the overtime text without affecting the layout
        .opacity(if overtime > 0 { 1.0 } else { 0.0 });

    return container.child(timer_text).child(overtime_text);
}
