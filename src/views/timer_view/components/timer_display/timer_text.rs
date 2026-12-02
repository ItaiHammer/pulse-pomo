use rune::{El, Family, TextStyle, col, el, text};

// mods
use crate::state::State;
use crate::timer::{get_overtime, get_remaining};

pub fn timer_text(s: &State) -> El {
    // live values
    let remaining: u64 = get_remaining(s);
    let overtime: u64 = get_overtime(s);
    let minutes: u64 = remaining / 60;
    let seconds: u64 = remaining % 60;

    // container
    let container: El = col().center().gap(0.0).child(el().h(20.0)); // adding a child gap to balance out the height from the overtime text

    // timer text
    let timer_text_style: TextStyle = TextStyle::new(75.9, 600.0)
        .family(Family::Mono)
        .tracking(-4.125)
        .lh(75.9)
        .features("'ss09' 1");

    let timer_text: El = text(format!("{:02}:{:02}", minutes, seconds))
        .color(s.theme.primary)
        .font(timer_text_style)
        .shadow(0.0, 20.0, s.theme.background.alpha(0.7));

    // overtime text
    let overtime_text_style: TextStyle = TextStyle::new(15.0, 500.0)
        .family(Family::Mono)
        .tracking(-0.25)
        .features("'ss09' 1");

    let overtime_text: El = text(format!("+{:02}:{:02}", overtime / 60, overtime % 60))
        .color(s.theme.primary.alpha(0.8))
        .font(overtime_text_style)
        // hide the overtime text without affecting the layout
        .opacity(if overtime > 0 { 1.0 } else { 0.0 })
        .shadow(0.0, 8.0, s.theme.background);

    return container.child(timer_text).child(overtime_text);
}
