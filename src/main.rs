mod camera;
mod cube;
mod cylinder;
mod hittable;
mod light;
mod material;
mod plane;
mod ray;
mod renderer;
mod scene;
mod sphere;
mod vec3;

use camera::Camera;
use cube::Cube;
use cylinder::Cylinder;
use light::PointLight;
use material::{CheckerMaterial, Material};
use plane::Plane;
use rayon::prelude::*;
use scene::Scene;
use sphere::Sphere;
use vec3::Vec3;

use std::io::{self, BufWriter, Write};

// ─── CLI helpers ────────────────────────────────────────────────────────────

fn flag_val<T: std::str::FromStr>(args: &[String], flag: &str, default: T) -> T {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

// ─── Scene builders ──────────────────────────────────────────────────────────

/// Scene 1 — A single sphere on a plane.
fn scene_1(reflections: bool) -> (Scene, Camera) {
    let mut scene = Scene::new();

    // Ground plane with checkerboard
    scene.add(
        Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Material::matte(Vec3::new(0.8, 0.8, 0.8)),
        )
        .with_checker(CheckerMaterial {
            color_a: Vec3::new(0.9, 0.9, 0.9),
            color_b: Vec3::new(0.3, 0.3, 0.3),
            scale: 0.5,
        }),
    );

    // Main sphere
    let sphere_mat = if reflections {
        Material::metal(Vec3::new(0.2, 0.7, 0.3), 0.4)
    } else {
        Material::plastic(Vec3::new(0.2, 0.7, 0.3))
    };
    scene.add(Sphere::new(Vec3::new(0.0, 0.5, -2.0), 1.5, sphere_mat));

    // Accent sphere
    scene.add(Sphere::new(
        Vec3::new(-2.5, -0.2, -3.0),
        0.8,
        Material::plastic(Vec3::new(0.8, 0.3, 0.2)),
    ));

    scene.add_light(PointLight::white(Vec3::new(5.0, 8.0, 3.0), 1.0));
    scene.add_light(PointLight::new(
        Vec3::new(-4.0, 4.0, 1.0),
        Vec3::new(0.6, 0.8, 1.0),
        0.4,
    ));

    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 6.0),
        Vec3::new(0.0, 0.0, -1.5),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        800.0 / 600.0,
    );

    (scene, camera)
}

/// Scene 2 — Plane + cube with lower brightness.
fn scene_2(reflections: bool) -> (Scene, Camera) {
    let mut scene = Scene::new();
    scene.ambient_light = 0.4; // lower overall brightness

    // Ground plane
    scene.add(
        Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Material::matte(Vec3::new(0.6, 0.6, 0.65)),
        )
        .with_checker(CheckerMaterial {
            color_a: Vec3::new(0.7, 0.7, 0.75),
            color_b: Vec3::new(0.25, 0.25, 0.3),
            scale: 0.4,
        }),
    );

    // Cube
    let cube_mat = if reflections {
        Material::metal(Vec3::new(0.3, 0.4, 0.8), 0.5)
    } else {
        Material::plastic(Vec3::new(0.3, 0.4, 0.8))
    };
    scene.add(Cube::centered_ext(
        Vec3::new(0.0, 0.0, -2.0),
        Vec3::new(1.0, 1.0, 1.0),
        cube_mat,
    ));

    // Dim single light — "lower brightness" as specified
    scene.add_light(PointLight::white(Vec3::new(4.0, 6.0, 2.0), 0.55));

    let camera = Camera::new(
        Vec3::new(3.0, 2.5, 6.0),
        Vec3::new(0.0, 0.0, -2.0),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        800.0 / 600.0,
    );

    (scene, camera)
}

/// Scene 3 — One of every object type.
fn scene_3(reflections: bool) -> (Scene, Camera) {
    build_all_objects_scene(
        reflections,
        Vec3::new(0.0, 3.5, 9.0),
        Vec3::new(0.0, 0.0, -1.0),
    )
}

/// Scene 4 — Same objects as scene 3, different camera angle.
fn scene_4(reflections: bool) -> (Scene, Camera) {
    build_all_objects_scene(
        reflections,
        Vec3::new(9.0, 5.0, 4.0),
        Vec3::new(0.0, 0.0, -1.0),
    )
}

fn build_all_objects_scene(
    reflections: bool,
    cam_pos: Vec3,
    cam_target: Vec3,
) -> (Scene, Camera) {
    let mut scene = Scene::new();

    // Ground plane — checkerboard
    scene.add(
        Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Material::matte(Vec3::new(0.7, 0.7, 0.7)),
        )
        .with_checker(CheckerMaterial {
            color_a: Vec3::new(0.9, 0.9, 0.9),
            color_b: Vec3::new(0.25, 0.25, 0.25),
            scale: 0.5,
        }),
    );

    // Sphere (left)
    let sphere_mat = if reflections {
        Material::metal(Vec3::new(0.85, 0.25, 0.25), 0.6)
    } else {
        Material::plastic(Vec3::new(0.85, 0.25, 0.25))
    };
    scene.add(Sphere::new(Vec3::new(-3.0, 0.5, -1.5), 1.5, sphere_mat));

    // Cube (centre)
    let cube_mat = if reflections {
        Material::metal(Vec3::new(0.25, 0.45, 0.85), 0.45)
    } else {
        Material::plastic(Vec3::new(0.25, 0.45, 0.85))
    };
    scene.add(Cube::centered(Vec3::new(0.5, 0.0, -1.5), 1.0, cube_mat));

    // Cylinder (right)
    let cyl_mat = if reflections {
        Material::metal(Vec3::new(0.3, 0.75, 0.35), 0.35)
    } else {
        Material::plastic(Vec3::new(0.3, 0.75, 0.35))
    };
    // centre.y = -1 + height/2 = -1 + 1.5 = 0.5
    scene.add(Cylinder::new(
        Vec3::new(3.5, 0.5, -1.5),
        0.8,
        3.0,
        cyl_mat,
    ));

    // Two lights for nice shadows
    scene.add_light(PointLight::white(Vec3::new(6.0, 10.0, 5.0), 0.9));
    scene.add_light(PointLight::new(
        Vec3::new(-5.0, 5.0, 4.0),
        Vec3::new(0.8, 0.9, 1.0),
        0.45,
    ));

    let camera = Camera::new(
        cam_pos,
        cam_target,
        Vec3::new(0.0, 1.0, 0.0),
        50.0,
        800.0 / 600.0,
    );

    (scene, camera)
}

// ─── Rendering ───────────────────────────────────────────────────────────────

fn render(
    scene: &Scene,
    camera: &Camera,
    width: u32,
    height: u32,
    samples: u32,
    reflections: bool,
) -> Vec<Vec3> {
    use rand::Rng;

    let total_pixels = (width * height) as usize;
    let mut pixels = vec![Vec3::zero(); total_pixels];

    pixels
        .par_chunks_mut(width as usize)
        .enumerate()
        .for_each(|(row_idx, row)| {
            // Flip so row 0 in the output = top of image (high v)
            let j = (height - 1 - row_idx as u32) as f64;
            let mut rng = rand::thread_rng();

            for (i, pixel) in row.iter_mut().enumerate() {
                let mut color = Vec3::zero();
                for _ in 0..samples {
                    let u = (i as f64 + rng.gen::<f64>()) / (width as f64 - 1.0);
                    let v = (j + rng.gen::<f64>()) / (height as f64 - 1.0);
                    let ray = camera.get_ray(u, v);
                    color += renderer::ray_color(&ray, scene, 8, reflections);
                }
                *pixel = color / samples as f64;
            }
        });

    pixels
}

fn write_ppm(
    pixels: &[Vec3],
    width: u32,
    height: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    writeln!(out, "P3")?;
    writeln!(out, "{} {}", width, height)?;
    writeln!(out, "255")?;

    for pixel in pixels {
        // Gamma correction (gamma = 2, i.e. sqrt)
        let r = (pixel.x.sqrt().clamp(0.0, 1.0) * 255.999) as u8;
        let g = (pixel.y.sqrt().clamp(0.0, 1.0) * 255.999) as u8;
        let b = (pixel.z.sqrt().clamp(0.0, 1.0) * 255.999) as u8;
        writeln!(out, "{} {} {}", r, g, b)?;
    }

    Ok(())
}

// ─── Entry point ─────────────────────────────────────────────────────────────

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let scene_num: u32 = flag_val(&args, "--scene", 3);
    let width: u32 = flag_val(&args, "--width", 800);
    let height: u32 = flag_val(&args, "--height", 600);
    let samples: u32 = flag_val(&args, "--samples", 8);
    let reflections = has_flag(&args, "-r");

    eprintln!(
        "Scene {scene_num}  |  {width}x{height}  |  {samples} spp  |  reflections: {reflections}"
    );

    let (scene, camera) = match scene_num {
        1 => scene_1(reflections),
        2 => scene_2(reflections),
        3 => scene_3(reflections),
        4 => scene_4(reflections),
        n => {
            eprintln!("Unknown scene {n}, defaulting to scene 3");
            scene_3(reflections)
        }
    };

    eprintln!("Rendering…");
    let pixels = render(&scene, &camera, width, height, samples, reflections);
    eprintln!("Writing PPM…");

    if let Err(e) = write_ppm(&pixels, width, height) {
        eprintln!("Error writing output: {e}");
        std::process::exit(1);
    }

    eprintln!("Done.");
}
