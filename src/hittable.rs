use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

pub struct HitRecord {
    /// Ray parameter at the hit point.
    pub t: f64,
    pub point: Point3,
    /// Surface normal pointing against the incoming ray.
    pub normal: Vec3,
    /// True when the ray hit the front (outside) of the surface.
    pub front_face: bool,
    pub material: Material,
}

impl HitRecord {
    /// Construct a record, flipping the normal so it always opposes the ray.
    pub fn new(
        t: f64,
        point: Point3,
        outward_normal: Vec3,
        ray: &Ray,
        material: Material,
    ) -> Self {
        let front_face = ray.direction.dot(outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };
        HitRecord { t, point, normal, front_face, material }
    }
}

pub trait Hittable: Send + Sync {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}
