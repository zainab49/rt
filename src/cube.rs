use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// Axis-aligned bounding box (AABB) cube.
pub struct Cube {
    pub min: Point3,
    pub max: Point3,
    pub material: Material,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, material: Material) -> Self {
        Cube { min, max, material }
    }

    /// Construct a cube centred at `center` with uniform half-extent `half`.
    pub fn centered(center: Point3, half: f64, material: Material) -> Self {
        let h = Vec3::new(half, half, half);
        Cube::new(center - h, center + h, material)
    }

    /// Construct a cube centred at `center` with per-axis half-extents.
    pub fn centered_ext(center: Point3, half: Vec3, material: Material) -> Self {
        Cube::new(center - half, center + half, material)
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let lo = [self.min.x, self.min.y, self.min.z];
        let hi = [self.max.x, self.max.y, self.max.z];
        let orig = [ray.origin.x, ray.origin.y, ray.origin.z];
        let dir = [ray.direction.x, ray.direction.y, ray.direction.z];
        let axes = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];

        let mut t_near = f64::NEG_INFINITY;
        let mut t_far = f64::INFINITY;
        let mut normal_near = Vec3::new(0.0, 1.0, 0.0);
        let mut normal_far = Vec3::new(0.0, -1.0, 0.0);

        for i in 0..3 {
            let d = dir[i];
            let o = orig[i];

            if d.abs() < 1e-8 {
                // Ray is parallel to this slab — miss if outside
                if o < lo[i] || o > hi[i] {
                    return None;
                }
                continue;
            }

            // t values where ray crosses lo[i] and hi[i] planes
            let (t_enter, t_exit, n_enter, n_exit) = if d > 0.0 {
                (
                    (lo[i] - o) / d,
                    (hi[i] - o) / d,
                    -axes[i], // outward normal of lo face points in -axis
                    axes[i],  // outward normal of hi face points in +axis
                )
            } else {
                (
                    (hi[i] - o) / d,
                    (lo[i] - o) / d,
                    axes[i],  // outward normal of hi face
                    -axes[i], // outward normal of lo face
                )
            };

            if t_enter > t_near {
                t_near = t_enter;
                normal_near = n_enter;
            }
            if t_exit < t_far {
                t_far = t_exit;
                normal_far = n_exit;
            }

            if t_near > t_far {
                return None;
            }
        }

        // Both slab intersections are behind the ray
        if t_far < t_min {
            return None;
        }

        // Pick the entry point (or exit if we start inside the box)
        let (t, outward_normal) = if t_near >= t_min {
            (t_near, normal_near)
        } else {
            (t_far, normal_far)
        };

        if t > t_max {
            return None;
        }

        let point = ray.at(t);
        Some(HitRecord::new(t, point, outward_normal, ray, self.material))
    }
}
