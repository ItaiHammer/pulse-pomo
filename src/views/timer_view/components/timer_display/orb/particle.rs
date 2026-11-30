use rune::Live;

pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub radial_shading: f32,
    pub rect: Live<[f32; 4]>,
}

impl Particle {
    pub fn new(x: f32, y: f32, angle: f32, radial_shading: f32) -> Self {
        return Self {
            x,
            y,
            angle,
            radial_shading,
            rect: Live::new([x, y, 0.0, 0.0]),
        };
    }

    pub fn update_size(&self, size: f32) {
        // center the particle within its grid cell
        let pos_x: f32 = self.x - size / 2.0;
        let pos_y: f32 = self.y - size / 2.0;

        // update particle position and dimensions
        self.rect.set([pos_x, pos_y, size, size]);
    }
}
