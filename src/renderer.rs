use crate::ray::Ray;
use crate::scene::Scene;
use crate::vec3::{Color, Vec3};

const SHADOW_BIAS: f64 = 1e-4;

/// Compute the colour seen along `ray`, up to `depth` recursive bounces.
pub fn ray_color(ray: &Ray, scene: &Scene, depth: u32, reflections: bool) -> Color {
    if depth == 0 {
        return Vec3::zero();
    }

    match scene.hit(ray, SHADOW_BIAS, f64::INFINITY) {
        None => scene.background(ray.direction),
        Some(rec) => {
            let mat = rec.material;
            let view_dir = -ray.direction.normalize();

            // ── Ambient ──────────────────────────────────────────────────────
            let mut color = mat.color * (mat.ambient * scene.ambient_light);

            // ── Per-light diffuse + specular (with hard shadows) ─────────────
            for light in &scene.lights {
                let to_light = light.position - rec.point;
                let dist_to_light = to_light.length();
                let light_dir = to_light / dist_to_light;

                // Shadow test: cast a ray toward the light
                let shadow_origin = rec.point + rec.normal * SHADOW_BIAS;
                let shadow_ray = Ray::new(shadow_origin, light_dir);
                if scene
                    .hit(&shadow_ray, SHADOW_BIAS, dist_to_light - SHADOW_BIAS)
                    .is_some()
                {
                    continue; // point is in shadow for this light
                }

                // Diffuse (Lambertian)
                let n_dot_l = rec.normal.dot(light_dir).max(0.0);
                color += mat
                    .color
                    .cmul(light.color)
                    * (n_dot_l * mat.diffuse * light.intensity);

                // Specular (Blinn-Phong)
                if mat.specular > 0.0 {
                    let half_vec = (light_dir + view_dir).normalize();
                    let spec =
                        rec.normal.dot(half_vec).max(0.0).powf(mat.shininess);
                    color +=
                        light.color * (spec * mat.specular * light.intensity);
                }
            }

            // ── Mirror reflection ─────────────────────────────────────────────
            if reflections && mat.reflectivity > 0.0 {
                let reflected = ray.direction.normalize().reflect(rec.normal);
                let reflect_origin = rec.point + rec.normal * SHADOW_BIAS;
                let reflect_ray = Ray::new(reflect_origin, reflected);
                let reflect_color =
                    ray_color(&reflect_ray, scene, depth - 1, reflections);
                color = color * (1.0 - mat.reflectivity)
                    + reflect_color * mat.reflectivity;
            }

            // ── Refraction / transparency ─────────────────────────────────────
            if mat.transparency > 0.0 {
                let ni_over_nt =
                    if rec.front_face { 1.0 / mat.ior } else { mat.ior };
                let unit_dir = ray.direction.normalize();

                let refract_dir =
                    match unit_dir.refract(rec.normal, ni_over_nt) {
                        Some(r) => r,
                        None => unit_dir.reflect(rec.normal), // total internal reflection
                    };

                // Offset origin to the far side of the surface
                let offset = if rec.front_face {
                    -rec.normal
                } else {
                    rec.normal
                };
                let refract_origin = rec.point + offset * SHADOW_BIAS;
                let refract_ray = Ray::new(refract_origin, refract_dir);
                let refract_color =
                    ray_color(&refract_ray, scene, depth - 1, reflections);

                color = color * (1.0 - mat.transparency)
                    + refract_color * mat.transparency;
            }

            color
        }
    }
}
