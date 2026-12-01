use rune::{El, el};

// mods
mod orb_state;
mod particle;

pub use orb_state::OrbState;

use crate::state::State;
use crate::timer::is_running;

// orb constants
pub(super) const ORB_SIZE: f32 = 175.0;

// particle constants
const GRID_SIZE: i32 = 27;
const MIN_PARTICLE_SIZE: f32 = 0.9;
const MAX_PARTICLE_SIZE: f32 = 5.4;

// dither constants
const ANGULAR_FALLOFF: f32 = 3.3;
const RADIAL_FALLOFF: f32 = 0.8;

// animation constants
const ROTATION: f32 = 230.0;
const ROTATION_SPEED: f32 = 36.0;

// orb pause/play transition constants
const TRANSITION_DURATION: f32 = 1.4;
const PAUSED_OPACITY: f32 = 0.5;

pub fn orb(s: &State) -> El {
    let mut orb_container: El = el().size(ORB_SIZE, ORB_SIZE);

    for particle in &s.orb_state.particles {
        let particle: El = el()
            .size(MAX_PARTICLE_SIZE, MAX_PARTICLE_SIZE)
            .fill(s.theme.primary)
            .radius(MAX_PARTICLE_SIZE / 2.0)
            .absolute(0.0, 0.0)
            .pixel_snap(false) // disable pixel snapping to prevent distortion
            .opacity(if is_running(s) { 1.0 } else { PAUSED_OPACITY }) // paused opacity
            .motion(rune::Spring::new(TRANSITION_DURATION, 0.0)) // particle opacity transition
            .live_rect(&particle.rect);

        orb_container = orb_container.child(particle);
    }

    return orb_container;
}
