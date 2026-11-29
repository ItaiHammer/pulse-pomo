use rune::Tx;
use std::time::{Duration, Instant};

// mods
use crate::audio::{BLOCK_COMPLETE_SFX, play_sfx};
use crate::state::State;

pub fn is_running(s: &State) -> bool {
    return s.started_at.is_some();
}

pub fn get_elapsed(s: &State) -> Duration {
    // accumulated time + time since the timer was last resumed

    if let Some(inst) = s.started_at {
        return s.elapsed + inst.elapsed();
    }

    return s.elapsed;
}

pub fn get_remaining(s: &State) -> u64 {
    let elapsed: u64 = get_elapsed(s).as_secs();

    // planned duration - actual elapsed time
    // saturating_sub prevents remaining time from going below 0
    return s.duration_seconds.saturating_sub(elapsed);
}

pub fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    if is_running(s) {
        tx.wake_after(Duration::from_millis(250));
    }

    let elapsed: u64 = get_elapsed(s).as_secs();
    let changed: bool = elapsed != s.last_displayed_second;

    // audio check for block complete
    if s.last_displayed_second < s.duration_seconds && elapsed >= s.duration_seconds {
        play_sfx(s, BLOCK_COMPLETE_SFX);
    }

    s.last_displayed_second = elapsed;

    // rune doesn't animate polling updates by default
    // enable animations when the time changes
    if changed {
        tx.animated();
    }

    return changed;
}

pub fn toggle_timer(s: &mut State, tx: &mut Tx) {
    if is_running(s) {
        pause_timer(s);
    } else {
        start_timer(s);
        tx.request_poll();
    }
}

fn start_timer(s: &mut State) {
    s.started_at = Some(Instant::now());
}

fn pause_timer(s: &mut State) {
    // save the total elapsed time before removing the starting reference
    s.elapsed = get_elapsed(s);
    s.started_at = None;
}

pub fn reset_timer(s: &mut State) {
    let duration = if s.is_break {
        // accounting for 4th block extra break time
        if s.block_number == 4 {
            s.long_break_duration
        } else {
            s.break_duration
        }
    } else {
        s.work_duration
    };

    s.duration_seconds = duration;
    s.elapsed = Duration::from_secs(0);

    s.started_at = if is_running(s) {
        Some(Instant::now())
    } else {
        None
    };
}

pub fn add_minute(s: &mut State) {
    // can't go more than an hour (60 secs * 60 min)
    let seconds_to_add: u64 = (60 * 60u64).saturating_sub(s.duration_seconds).min(60);

    s.duration_seconds += seconds_to_add;
}

pub fn get_overtime(s: &State) -> u64 {
    let elapsed: u64 = get_elapsed(s).as_secs();

    // actual elapsed time - planned duration
    // saturating_sub keeps overtime at 0 until we exceed the duration
    return elapsed.saturating_sub(s.duration_seconds);
}

pub fn next_block(s: &mut State, tx: &mut Tx) {
    if (!s.is_break) {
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
