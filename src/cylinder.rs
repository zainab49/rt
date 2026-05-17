use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// Capped cylinder aligned with the Y-axis.
pub struct Cylinder {
    /// Centre of the cylinder (midpoint of its axis).
    pub center: Point3,
    pub radius: f64,
    pub height: f64,
    pub material: Material,
}

impl Cylinder {
    pub fn new(center: Point3, radius: f64, height: f64, material: Material) -> Self {
        Cylinder { center, radius, height, material }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let half_h = self.height * 0.5;
        let y_lo = self.center.y - half_h;
        let y_hi = self.center.y + half_h;

        // Shift ray origin to cylinder's local XZ frame
        let ox = ray.origin.x - self.center.x;
        let oz = ray.origin.z - self.center.z;
        let dx = ray.direction.x;
        let dz = ray.direction.z;

        // Quadratic coefficients for the infinite cylinder body
        let a = dx * dx + dz * dz;
        let b = 2.0 * (ox * dx + oz * dz);
        let c = ox * ox + oz * oz - self.radius * self.radius;

        let mut best_t = t_max;
        let mut best_normal = Vec3::new(0.0, 1.0, 0.0);
        let mut found = false;

        // ── Curved body ─────────────────────────────────────────────────────
        if a > 1e-12 {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let sqrtd = disc.sqrt();
                let inv2a = 0.5 / a;
                for &root in &[(-b - sqrtd) * inv2a, (-b + sqrtd) * inv2a] {
                    if root < t_min || root >= best_t {
                        continue;
                    }
                    let hit_y = ray.origin.y + root * ray.direction.y;
                    if hit_y < y_lo || hit_y > y_hi {
                        continue;
                    }
                    let p = ray.at(root);
                    let nx = (p.x - self.center.x) / self.radius;
                    let nz = (p.z - self.center.z) / self.radius;
                    best_normal = Vec3::new(nx, 0.0, nz);
                    best_t = root;
                    found = true;
                }
            }
        }

        // ── Caps ─────────────────────────────────────────────────────────────
        let dy = ray.direction.y;
        if dy.abs() > 1e-8 {
            for &(cap_y, cap_n) in &[
                (y_lo, Vec3::new(0.0, -1.0, 0.0)),
                (y_hi, Vec3::new(0.0, 1.0, 0.0)),
            ] {
                let t = (cap_y - ray.origin.y) / dy;
                if t < t_min || t >= best_t {
                    continue;
                }
                let p = ray.at(t);
                let rx = p.x - self.center.x;
                let rz = p.z - self.center.z;
                if rx * rx + rz * rz <= self.radius * self.radius {
                    best_t = t;
                    best_normal = cap_n;
                    found = true;
                }
            }
        }

        if !found {
            return None;
        }

        let point = ray.at(best_t);
        Some(HitRecord::new(best_t, point, best_normal, ray, self.material))
    }
}
