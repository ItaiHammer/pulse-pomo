use rune::Tx;

// mods
use super::session::record_block;
use super::timing::{reset_timer, start_timer};
use crate::state::State;

pub fn next_block(s: &mut State, tx: &mut Tx) {
    // agregate totals
    record_block(s);

    // update block info
    if !s.is_break {
        // currently working
        s.is_break = true;
    } else {
        // currently on break
        s.is_break = false;

        if s.block_number == 4 {
            // resetting
            s.block_number = 1;
        } else {
            s.block_number += 1;
        }
    }

    reset_timer(s);

    // automatically starting count
    start_timer(s);
    tx.request_poll();
}
