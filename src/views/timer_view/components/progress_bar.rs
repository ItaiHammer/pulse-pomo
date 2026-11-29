use rune::{Color, El, el, row};

// mods
use crate::state::State;
use crate::timer::get_elapsed;

fn pct_to_squares(sqrs: f32, pct: f32) -> i32 {
    return (sqrs * pct / 100.0).floor() as i32;
}

fn get_pct_progress(s: &State) -> f32 {
    let duration: u64 = s.duration_seconds;
    let elapsed: u64 = get_elapsed(s).as_secs();

    let pct: f32 = (elapsed as f32 / duration as f32) * 100.0;

    return pct.min(100.0);
}

pub fn progress_bar(s: &State) -> El {
    // progress bar component

    let sqrs: i32 = 30;
    let pct: f32 = get_pct_progress(s);
    let sqrs_highlighted: i32 = pct_to_squares(sqrs as f32, pct);

    let total_w: f32 = 280.8;
    let total_h: f32 = 20.0;
    let gap: f32 = 2.0;
    let sqr_w: f32 = (total_w - (sqrs - 1) as f32 * gap) / sqrs as f32;

    let mut bar: El = row().size(total_w, total_h).gap(gap);

    for i in 0..sqrs {
        let fill: Color = if i < sqrs_highlighted {
            s.theme.primary
        } else {
            s.theme.muted
        };

        let sqr: El = el().size(sqr_w, total_h).radius(2.0).fill(fill);

        bar = bar.child(sqr)
    }

    return bar;
}
