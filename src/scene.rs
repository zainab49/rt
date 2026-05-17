use crate::hittable::{HitRecord, Hittable};
use crate::light::PointLight;
use crate::ray::Ray;
use crate::vec3::Color;

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<PointLight>,
    pub background_top: Color,
    pub background_bottom: Color,
    pub ambient_light: f64,
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
            lights: Vec::new(),
            background_top: crate::vec3::Vec3::new(0.53, 0.81, 0.98),
            background_bottom: crate::vec3::Vec3::new(1.0, 1.0, 1.0),
            ambient_light: 1.0,
        }
    }

    pub fn add<T: Hittable + 'static>(&mut self, obj: T) {
        self.objects.push(Box::new(obj));
    }

    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest = t_max;
        let mut result = None;
        for obj in &self.objects {
            if let Some(rec) = obj.hit(ray, t_min, closest) {
                closest = rec.t;
                result = Some(rec);
            }
        }
        result
    }

    /// Sky background: vertical gradient from bottom to top colour.
    pub fn background(&self, direction: crate::vec3::Vec3) -> Color {
        let unit = direction.normalize();
        let t = 0.5 * (unit.y + 1.0); // 0 at bottom, 1 at top
        Color::lerp(self.background_bottom, self.background_top, t)
    }
}
