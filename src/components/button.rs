use rune::{Color, El, Family, Icon, TextStyle, el, icon, row, text};

// mods
use crate::icons::DEFAULT_ICON_SIZE;
use crate::theme::Theme;

// enums
pub enum IconPosition {
    Left,
    Right,
}

fn base_button(t: &Theme) -> El {
    let button_element: El = row()
        .fill(t.surface)
        .border(1.0, t.primary.alpha(0.12))
        .radius(10.0)
        .h(36.0)
        .min_w(44.0)
        .px(16.0)
        .gap(8.0)
        .center()
        .cursor(el::Cursor::Pointer)
        .press_scale(0.95)
        .press(t.background.alpha(0.15))
        .press_motion(rune::Spring::new(0.1, 0.0), rune::Spring::new(0.25, 0.1));

    return button_element;
}

fn colored_text_button(
    t: &Theme,
    label: &str,
    i: Option<&'static Icon>,
    background: Color,
    foreground: Color,
    icon_position: IconPosition,
) -> El {
    let style: TextStyle = TextStyle::new(15.0, 400.0).family(Family::SystemMono);

    let mut button_element: El = base_button(t).fill(background);

    // adding text
    let text_element: El = text(label).color(foreground).font(style);

    // if icon exists, position it relative to the text
    if let Some(value) = i {
        let icon_element: El = icon(value, DEFAULT_ICON_SIZE).color(foreground);

        match icon_position {
            IconPosition::Left => {
                button_element = button_element.child(icon_element).child(text_element);
            }
            IconPosition::Right => {
                button_element = button_element.child(text_element).child(icon_element);
            }
        }
    } else {
        button_element = button_element.child(text_element);
    }

    return button_element;
}

pub fn text_button(t: &Theme, label: &str, i: Option<&'static Icon>) -> El {
    return colored_text_button(t, label, i, t.surface, t.primary, IconPosition::Left);
}

pub fn primary_text_button(
    t: &Theme,
    label: &str,
    i: Option<&'static Icon>,
    icon_position: IconPosition,
) -> El {
    return colored_text_button(t, label, i, t.primary, t.background, icon_position);
}

pub fn icon_button(t: &Theme, i: &'static Icon) -> El {
    let mut button_element: El = base_button(t);

    // adding icon
    let icon_element: El = icon(&i, DEFAULT_ICON_SIZE).color(t.primary);
    button_element = button_element.child(icon_element);

    return button_element;
}
