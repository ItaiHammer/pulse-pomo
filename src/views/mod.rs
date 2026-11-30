use rune::{Cx, El};

// mods
mod summary_view;
mod timer_view;
pub use timer_view::OrbState;

use summary_view::SUMMARY_VIEW;
use timer_view::TIMER_VIEW;

use crate::keyboard::Shortcut;
use crate::state::State;

// view struct
pub struct View {
    pub el: fn(&State, &mut Cx<State>) -> El,
    pub shortcuts: &'static [Shortcut],
}

pub fn get_active_view(s: &State) -> &'static View {
    if s.session_ended {
        return &SUMMARY_VIEW;
    } else {
        return &TIMER_VIEW;
    }
}
