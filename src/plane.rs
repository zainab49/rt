use crate::hittable::{HitRecord, Hittable};
use crate::material::{CheckerMaterial, Material};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// Infinite flat plane defined by a point and a normal.
pub struct Plane {
    pub point: Point3,
    pub normal: Vec3,
    pub material: Material,
    pub checker: Option<CheckerMaterial>,
}

impl Plane {
    pub fn new(point: Point3, normal: Vec3, material: Material) -> Self {
        Plane {
            point,
            normal: normal.normalize(),
            material,
            checker: None,
        }
    }

    pub fn with_checker(mut self, checker: CheckerMaterial) -> Self {
        self.checker = Some(checker);
        self
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-8 {
            return None; // ray is parallel to the plane
        }

        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.at(t);

        let material = if let Some(checker) = &self.checker {
            checker.sample(point.x, point.z)
        } else {
            self.material
        };

        Some(HitRecord::new(t, point, self.normal, ray, material))
    }
}
