use rune::{El, Family, TextStyle, text};

// mods
use crate::state::State;

pub fn block_text(s: &State) -> El {
    // block indicator
    let block_label: &str = if s.is_break { "Break" } else { "Focus" };

    let block_text_style: TextStyle = TextStyle::new(14.0, 400.0).family(Family::SystemMono);

    return text(format!("{} Session {}/4", block_label, s.block_number))
        .color(s.theme.secondary)
        .font(block_text_style);
}
