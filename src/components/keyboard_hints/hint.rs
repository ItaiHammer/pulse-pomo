use rune::{El, Family, TextStyle, row, text};

use super::keycap::keycap;
use crate::theme::Theme;

pub fn hint(t: &Theme, key: &str, label: &str, pressed: bool) -> El {
    let label_style = TextStyle::new(12.0, 400.0).family(Family::SystemMono);

    return row()
        .center()
        .gap(6.0)
        .child(keycap(t, key, pressed))
        .child(text(label).font(label_style).color(t.secondary));
}
