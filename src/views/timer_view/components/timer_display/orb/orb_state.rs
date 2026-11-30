use std::time::Instant;

// mods
use super::particle::Particle;
use super::{
    ANGULAR_FALLOFF, GRID_SIZE, MAX_PARTICLE_SIZE, MIN_PARTICLE_SIZE, ORB_SIZE, RADIAL_FALLOFF,
    ROTATION, ROTATION_SPEED,
};

pub struct OrbState {
    pub rotation: f32,
    pub particles: Vec<Particle>,
    pub last_update: Option<Instant>,
}

impl OrbState {
    pub fn new() -> Self {
        let mut particles: Vec<Particle> = Vec::new();
        let spacing: f32 = ORB_SIZE / GRID_SIZE as f32;
        let orb_center: f32 = ORB_SIZE / 2.0;
        let orb_radius: f32 = ORB_SIZE / 2.0;

        for y in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                // find the center of the grid cell
                let center_x: f32 = x as f32 * spacing + spacing / 2.0;
                let center_y: f32 = y as f32 * spacing + spacing / 2.0;

                // calculate distance from the orb's center
                let dx: f32 = center_x - orb_center;
                let dy: f32 = center_y - orb_center;
                let distance: f32 = (dx.powi(2) + dy.powi(2)).sqrt();

                // skip particles outside the orb
                if distance > orb_radius {
                    continue;
                }

                // scale particle size based on distance
                let normalized_distance: f32 = distance / orb_radius;

                // calculate angular and radial shading
                let angle: f32 = dy.atan2(dx);

                let angular_shading: f32 = (angle - ROTATION.to_radians()) // subtracting rotation
                    .cos() // converting to num from -1 to 1
                    .abs()
                    .powf(ANGULAR_FALLOFF);

                let radial_shading: f32 = normalized_distance.powf(RADIAL_FALLOFF);

                // scale particle size based on shading
                let shading: f32 = angular_shading * radial_shading;
                let particle_size: f32 =
                    MIN_PARTICLE_SIZE + (MAX_PARTICLE_SIZE - MIN_PARTICLE_SIZE) * shading; // forcing size to be from min to max

                let particle: Particle = Particle::new(center_x, center_y, angle, radial_shading);

                // initialize the live particle dimensions
                particle.update_size(particle_size);

                particles.push(particle);
            }
        }

        return Self {
            rotation: ROTATION,
            particles,
            last_update: None,
        };
    }

    pub fn update(&mut self, delta_time: f32) {
        // update rotation based on elapsed time
        self.rotation = (self.rotation + ROTATION_SPEED * delta_time) % 360.0;

        for particle in &self.particles {
            // recalculate angular shading
            let angular_shading: f32 = (particle.angle - self.rotation.to_radians())
                .cos()
                .abs()
                .powf(ANGULAR_FALLOFF);

            // scale particle size based on shading
            let shading: f32 = angular_shading * particle.radial_shading;
            let particle_size: f32 =
                MIN_PARTICLE_SIZE + (MAX_PARTICLE_SIZE - MIN_PARTICLE_SIZE) * shading;

            // update live particle dimensions
            particle.update_size(particle_size);
        }
    }
}
