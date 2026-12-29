use crate::Vector2;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Particle {
    pub pos: Vector2,
    pub vel: Vector2,
    pub dens: f32,
    pub pressure: f32,
    pub force: Vector2,
}

impl Particle {
    pub fn new(npos: Vector2) -> Self {
        Self {
            pos: npos,
            vel: Vector2::zero(),
            dens: 0.0,
            pressure: 0.0,
            force: Vector2::zero(),
        }
    }
}
