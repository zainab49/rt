use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

pub struct Camera {
    origin: Point3,
    lower_left: Point3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    /// Create a camera.
    ///
    /// - `eye`          — camera position in world space
    /// - `look_at`      — point the camera is aimed at
    /// - `up`           — world-up direction (usually (0,1,0))
    /// - `vfov_deg`     — vertical field of view in degrees
    /// - `aspect_ratio` — width / height
    pub fn new(
        eye: Point3,
        look_at: Point3,
        up: Vec3,
        vfov_deg: f64,
        aspect_ratio: f64,
    ) -> Self {
        let half_h = (vfov_deg.to_radians() * 0.5).tan();
        let viewport_height = 2.0 * half_h;
        let viewport_width = aspect_ratio * viewport_height;

        // Camera basis vectors
        let w = (eye - look_at).normalize(); // points away from the scene
        let u = up.cross(w).normalize();     // camera right
        let v = w.cross(u);                  // camera up (corrected)

        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        // Lower-left corner of the virtual viewport (at distance 1 from eye)
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;

        Camera { origin: eye, lower_left, horizontal, vertical }
    }

    /// Generate a ray through the viewport at normalised coordinates (s, t).
    /// s = 0..1 from left to right, t = 0..1 from bottom to top.
    #[inline]
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let direction =
            self.lower_left + self.horizontal * s + self.vertical * t - self.origin;
        Ray::new(self.origin, direction)
    }
}
