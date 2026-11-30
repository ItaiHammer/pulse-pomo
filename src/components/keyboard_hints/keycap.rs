use rune::{El, Family, Spring, TextStyle, el, text, tok::motion};

use crate::theme::Theme;

pub fn keycap(t: &Theme, key: &str, pressed: bool) -> El {
    let style = TextStyle::new(12.0, 500.0).family(Family::SystemMono);

    let background = if pressed { t.muted } else { t.surface };

    let foreground = if pressed { t.primary } else { t.secondary };

    let label = text(key).font(style).color(foreground).motion(if pressed {
        Spring::NONE
    } else {
        motion::SNAPPY
    });

    return el()
        .min_w(24.0)
        .h(24.0)
        .padding(4.0)
        .radius(3.0)
        .fill(background)
        .border(1.0, t.primary.alpha(0.12))
        .center()
        .child(label)
        .motion(if pressed {
            Spring::NONE
        } else {
            motion::SNAPPY
        });
}
