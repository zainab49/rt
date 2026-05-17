use crate::vec3::{Color, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub color: Color,
    /// Ambient coefficient [0, 1]
    pub ambient: f64,
    /// Diffuse (Lambertian) coefficient [0, 1]
    pub diffuse: f64,
    /// Specular coefficient [0, 1]
    pub specular: f64,
    /// Phong shininess exponent
    pub shininess: f64,
    /// Mirror reflectivity [0, 1]
    pub reflectivity: f64,
    /// Transparency [0, 1]
    pub transparency: f64,
    /// Index of refraction (1.0 = air, 1.5 = glass)
    pub ior: f64,
}

impl Material {
    pub fn matte(color: Color) -> Self {
        Material {
            color,
            ambient: 0.08,
            diffuse: 0.9,
            specular: 0.0,
            shininess: 1.0,
            reflectivity: 0.0,
            transparency: 0.0,
            ior: 1.0,
        }
    }

    pub fn plastic(color: Color) -> Self {
        Material {
            color,
            ambient: 0.08,
            diffuse: 0.7,
            specular: 0.5,
            shininess: 64.0,
            reflectivity: 0.0,
            transparency: 0.0,
            ior: 1.0,
        }
    }

    pub fn metal(color: Color, reflectivity: f64) -> Self {
        Material {
            color,
            ambient: 0.05,
            diffuse: 0.4,
            specular: 0.9,
            shininess: 200.0,
            reflectivity: reflectivity.clamp(0.0, 1.0),
            transparency: 0.0,
            ior: 1.0,
        }
    }

    #[allow(dead_code)]
    pub fn glass(ior: f64) -> Self {
        Material {
            color: Vec3::new(0.95, 0.95, 1.0),
            ambient: 0.0,
            diffuse: 0.05,
            specular: 1.0,
            shininess: 400.0,
            reflectivity: 0.0,
            transparency: 0.95,
            ior,
        }
    }

    #[allow(dead_code)]
    pub fn checkerboard(color_a: Color, color_b: Color, scale: f64) -> CheckerMaterial {
        CheckerMaterial { color_a, color_b, scale }
    }
}

impl Default for Material {
    fn default() -> Self {
        Material::matte(Vec3::new(0.7, 0.7, 0.7))
    }
}

/// A checkerboard pattern material (used for planes).
#[derive(Clone, Copy, Debug)]
pub struct CheckerMaterial {
    pub color_a: Color,
    pub color_b: Color,
    pub scale: f64,
}

impl CheckerMaterial {
    pub fn sample(&self, x: f64, z: f64) -> Material {
        let ix = (x * self.scale).floor() as i64;
        let iz = (z * self.scale).floor() as i64;
        let color = if (ix + iz) % 2 == 0 {
            self.color_a
        } else {
            self.color_b
        };
        Material::matte(color)
    }
}
