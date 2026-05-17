use crate::vec3::{Color, Point3, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub position: Point3,
    pub color: Color,
    pub intensity: f64,
}

impl PointLight {
    pub fn new(position: Point3, color: Color, intensity: f64) -> Self {
        PointLight { position, color, intensity }
    }

    pub fn white(position: Point3, intensity: f64) -> Self {
        PointLight::new(position, Vec3::new(1.0, 1.0, 1.0), intensity)
    }
}
