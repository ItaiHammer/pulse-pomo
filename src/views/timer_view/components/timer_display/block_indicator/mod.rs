use rune::{El, Family, TextStyle, col, text};

// mods
mod block_dots;

use crate::state::State;
use block_dots::block_dots;

pub fn block_indicator(s: &State) -> El {
    let container: El = col().gap(10.0).w_full().center();

    // block text
    let block_label: &str = if s.is_break { "Break" } else { "Focus" };

    let block_text_style: TextStyle = TextStyle::new(14.0, 400.0).family(Family::SystemMono);

    let block_text: El = text(format!("{} Session {}/4", block_label, s.block_number))
        .color(s.theme.secondary)
        .font(block_text_style);

    // block dots
    let block_dots = block_dots(s);

    return container.child(block_text).child(block_dots);
}
