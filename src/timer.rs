use rune::Tx;
use std::time::{Duration, Instant};

// mods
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

    return s.duration_seconds.saturating_sub(elapsed);
}

pub fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    if is_running(s) {
        update_timer(s);

        if is_running(s) {
            tx.wake_after(Duration::from_millis(250));
        }
    }

    let remaining: u64 = get_remaining(s);
    let changed: bool = remaining != s.last_displayed_second;

    s.last_displayed_second = remaining;

    return changed;
}

pub fn update_timer(s: &mut State) {
    // checks whether the timer has run out of time

    if get_elapsed(s).as_secs() >= s.duration_seconds {
        // ran out of time; will implement overtime later
        s.elapsed = Duration::from_secs(s.duration_seconds);
        s.started_at = None;
    }
}

pub fn toggle_timer(s: &mut State, tx: &mut Tx) {
    if is_running(s) {
        pause_timer(s);
    } else if get_remaining(s) > 0 {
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
        s.break_duration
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
