use rune::Icon;

pub const DEFAULT_ICON_VIEW_SIZE: f32 = 24.0;
pub const DEFAULT_ICON_SIZE: f32 = 16.0;

// play icon
const PLAY_SVG: &str = include_str!("./assets/icons/play.svg");
pub static PLAY_ICON: Icon = Icon {
    name: "play",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: PLAY_SVG,
};

// pause icon
const PAUSE_SVG: &str = include_str!("./assets/icons/pause.svg");
pub static PAUSE_ICON: Icon = Icon {
    name: "pause",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: PAUSE_SVG,
};

// skip icon
const SKIP_SVG: &str = include_str!("./assets/icons/skip.svg");
pub static SKIP_ICON: Icon = Icon {
    name: "skip",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: SKIP_SVG,
};

// reset icon
const RESET_SVG: &str = include_str!("./assets/icons/reset.svg");
pub static RESET_ICON: Icon = Icon {
    name: "reset",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: RESET_SVG,
};

// right arrow icon
const RIGHT_ARROW_SVG: &str = include_str!("assets/icons/right-arrow.svg");
pub static RIGHT_ARROW_ICON: Icon = Icon {
    name: "right-arrow",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: RIGHT_ARROW_SVG,
};

// volume icon
const VOLUME_SVG: &str = include_str!("assets/icons/volume.svg");
pub static VOLUME_ICON: Icon = Icon {
    name: "volume",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: VOLUME_SVG,
};

// mute icon
const MUTE_SVG: &str = include_str!("assets/icons/mute.svg");
pub static MUTE_ICON: Icon = Icon {
    name: "mute",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: MUTE_SVG,
};

// exit icon
const EXIT_SVG: &str = include_str!("assets/icons/exit.svg");
pub static EXIT_ICON: Icon = Icon {
    name: "exit",
    view: DEFAULT_ICON_VIEW_SIZE,
    body: EXIT_SVG,
};
