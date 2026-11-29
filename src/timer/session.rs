use rune::Tx;
use std::time::Duration;

// mods
use super::timing::{get_elapsed, pause_timer, start_timer};
use crate::state::State;
use crate::state::initial_state;

pub(super) fn record_block(s: &mut State) {
    let elapsed: Duration = get_elapsed(s);
    let overtime: Duration = elapsed.saturating_sub(Duration::from_secs(s.duration_seconds));

    if (s.is_break) {
        s.total_break += elapsed;
        s.total_break_overtime += overtime;
    } else {
        s.total_focus += elapsed;
        s.total_focus_overtime += overtime;
    }
}

pub fn end_session(s: &mut State) {
    if s.session_ended {
        return;
    }

    pause_timer(s);
    record_block(s);
    s.session_ended = true;
}

pub fn new_session(s: &mut State) {
    *s = initial_state();
}

pub fn continue_session(s: &mut State, tx: &mut Tx) {
    if !s.session_ended {
        return;
    }

    let elapsed: Duration = get_elapsed(s);
    let overtime: Duration = elapsed.saturating_sub(Duration::from_secs(s.duration_seconds));

    // undo the aggregated times so we can continue from the original state
    if s.is_break {
        s.total_break -= elapsed;
        s.total_break_overtime -= overtime;
    } else {
        s.total_focus -= elapsed;
        s.total_focus_overtime -= overtime;
    }

    s.session_ended = false;

    // resume the timer
    start_timer(s);
    tx.request_poll();
}
