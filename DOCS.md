# rt — Ray Tracer Documentation

A Whitted-style ray tracer written in Rust that outputs [PPM](https://en.wikipedia.org/wiki/Netpbm) images.

---

## Features

| Feature | Details |
|---|---|
| Objects | Sphere, flat plane (infinite), axis-aligned cube, capped cylinder |
| Lighting | Point lights · Lambertian diffuse · Blinn-Phong specular · Hard shadows |
| Camera | Freely positioned, adjustable FOV, look-at target |
| Anti-aliasing | Multi-sample per pixel (configurable) |
| Checkerboard | Procedural checker texture on planes |
| **Bonus** `-r` | Mirror reflection & refraction for metallic/glass materials |
| Output | P3 PPM to stdout (pipe to file) |
| Parallelism | Rayon — uses all CPU cores |

---

## Quick start

```bash
# Build (release mode renders much faster)
cargo build --release

# Render scene 1 to a file
cargo run --release -- --scene 1 > images/scene1.ppm

# Open with any PPM viewer (e.g. GIMP, IrfanView, feh, eog)
```

---

## Command-line flags

| Flag | Default | Description |
|---|---|---|
| `--scene N` | `3` | Scene number 1–4 (see below) |
| `--width W` | `800` | Image width in pixels |
| `--height H` | `600` | Image height in pixels |
| `--samples N` | `8` | Rays per pixel (higher = less noise, slower) |
| `-r` | off | Enable mirror reflection & refraction (bonus) |

### Examples

```bash
# Fast preview (small, few samples)
cargo run --release -- --scene 3 --width 400 --height 300 --samples 4 > preview.ppm

# High quality with reflections
cargo run --release -- --scene 3 --width 800 --height 600 --samples 64 -r > hq.ppm

# All four required images
cargo run --release -- --scene 1 --width 800 --height 600 --samples 32 > images/scene1_sphere.ppm
cargo run --release -- --scene 2 --width 800 --height 600 --samples 32 > images/scene2_plane_cube.ppm
cargo run --release -- --scene 3 --width 800 --height 600 --samples 32 > images/scene3_all_objects.ppm
cargo run --release -- --scene 4 --width 800 --height 600 --samples 32 > images/scene4_alt_angle.ppm
```

---

## The four required scenes

| # | Contents | Notes |
|---|---|---|
| 1 | Sphere | Two spheres on a checkerboard plane |
| 2 | Plane + Cube | Reduced ambient light (lower brightness) |
| 3 | All objects | Sphere · Cube · Cylinder · Plane |
| 4 | All objects | Same scene as 3, camera repositioned |

---

## Creating objects

Objects are created inside `src/main.rs` in the `scene_N` builder functions and added with `scene.add(...)`.

### Sphere

```rust
use sphere::Sphere;
use vec3::Vec3;
use material::Material;

// Sphere at position (x, y, z) with given radius and material
scene.add(Sphere::new(
    Vec3::new(0.0, 0.5, -2.0),  // centre
    1.5,                          // radius
    Material::plastic(Vec3::new(0.2, 0.7, 0.3)),  // green plastic
));
```

### Flat plane

```rust
use plane::Plane;
use material::{Material, CheckerMaterial};

// Horizontal ground plane at y = -1
scene.add(
    Plane::new(
        Vec3::new(0.0, -1.0, 0.0),  // a point on the plane
        Vec3::new(0.0,  1.0, 0.0),  // outward normal (pointing up)
        Material::matte(Vec3::new(0.8, 0.8, 0.8)),
    )
    // Optional checkerboard texture
    .with_checker(CheckerMaterial {
        color_a: Vec3::new(0.9, 0.9, 0.9),
        color_b: Vec3::new(0.3, 0.3, 0.3),
        scale: 0.5,  // tiles per world unit
    }),
);
```

### Cube (axis-aligned)

```rust
use cube::Cube;

// Cube centred at (0, 0, -2) with uniform half-size 1 → spans -1..1 on each axis
scene.add(Cube::centered(
    Vec3::new(0.0, 0.0, -2.0),
    1.0,
    Material::plastic(Vec3::new(0.3, 0.4, 0.8)),
));

// Or define min/max corners explicitly
scene.add(Cube::new(
    Vec3::new(-1.0, -1.0, -3.0),  // min corner
    Vec3::new( 1.0,  1.0, -1.0),  // max corner
    Material::matte(Vec3::new(0.5, 0.5, 0.5)),
));

// Or with per-axis half-extents (non-cube cuboid)
scene.add(Cube::centered_ext(
    Vec3::new(0.0, 0.0, -2.0),
    Vec3::new(2.0, 0.5, 1.0),  // wide and flat
    Material::default(),
));
```

### Cylinder (Y-axis aligned, with caps)

```rust
use cylinder::Cylinder;

// Cylinder centred at (3, 0.5, -1.5), radius 0.8, height 3
// → spans y from -1 to 2
scene.add(Cylinder::new(
    Vec3::new(3.0, 0.5, -1.5),  // centre of the cylinder body
    0.8,                          // radius
    3.0,                          // height
    Material::plastic(Vec3::new(0.3, 0.75, 0.35)),
));
```

---

## Materials

```rust
// Matte / diffuse
Material::matte(Vec3::new(r, g, b))

// Plastic (diffuse + specular highlight)
Material::plastic(Vec3::new(r, g, b))

// Metallic (shiny, mirror-reflective when -r flag is used)
Material::metal(Vec3::new(r, g, b), reflectivity)  // reflectivity: 0.0..1.0

// Glass / transparent (requires -r flag to enable refraction)
Material::glass(ior)  // ior: index of refraction, e.g. 1.5 for glass
```

Colours are RGB with each channel in 0.0–1.0.

---

## Changing brightness

Brightness is controlled by two knobs:

### Light intensity

```rust
// Bright white light
scene.add_light(PointLight::white(Vec3::new(5.0, 8.0, 3.0), 1.0));

// Dimmer coloured light
scene.add_light(PointLight::new(
    Vec3::new(-4.0, 4.0, 1.0),  // position
    Vec3::new(0.6, 0.8, 1.0),   // light colour (soft blue)
    0.4,                          // intensity — lower = dimmer
));
```

### Ambient light (scene-wide fill)

```rust
scene.ambient_light = 0.4;  // default is 1.0; lower = darker shadows
```

---

## Camera position and angle

```rust
let camera = Camera::new(
    Vec3::new(0.0, 3.5, 9.0),   // eye position in world space
    Vec3::new(0.0, 0.0, -1.0),  // look-at target
    Vec3::new(0.0, 1.0,  0.0),  // world-up direction
    50.0,                         // vertical field of view (degrees) — wider = more fisheye
    800.0 / 600.0,                // aspect ratio (must match --width / --height)
);
```

Move the camera by changing `eye`. Reframe the shot by changing `look_at`. Tilt by changing `up` (e.g. `Vec3::new(0, 1, 0.3)` for a slight roll).

---

## Architecture

```
src/
  vec3.rs      — Vec3 / Color / Point3  (all f64, Copy)
  ray.rs       — Ray { origin, direction }
  material.rs  — Material + CheckerMaterial
  hittable.rs  — HitRecord + Hittable trait
  sphere.rs    — Sphere : Hittable
  plane.rs     — Plane  : Hittable  (+ optional checker)
  cube.rs      — Cube   : Hittable  (AABB slab method)
  cylinder.rs  — Cylinder : Hittable (Y-axis, capped)
  light.rs     — PointLight
  scene.rs     — Scene  (object list + lights + sky)
  camera.rs    — Camera (pinhole, look-at, vfov)
  renderer.rs  — ray_color (Whitted recursion: diffuse, specular, shadow, reflect, refract)
  main.rs      — CLI · scene builders · parallel render loop · PPM writer
```

### Rendering algorithm (Whitted ray tracing)

1. For each pixel, cast `--samples` jittered rays through the virtual viewport.
2. Each ray is traced recursively (depth ≤ 8):
   - **No hit** → sky gradient background.
   - **Hit** → ambient + per-light (diffuse + specular), with shadow rays to each light.
   - **Reflective** (with `-r`) → cast a mirror reflection ray and blend.
   - **Transparent** (with `-r`) → Snell's law refraction or total-internal-reflection.
3. Average sample colours, apply gamma-2 correction (`sqrt`), write as 8-bit RGB.

---

## Performance tips

| Tip | Savings |
|---|---|
| Always use `cargo run --release` | 20–50× faster than debug |
| Use `--samples 4` or `--samples 8` for previews | Linear with sample count |
| Use `--width 400 --height 300` for iteration | 4× fewer pixels |
| Omit `-r` when not needed | Skips reflection rays |

A 800×600 image with 32 samples takes ~2–5 seconds in release mode on a modern CPU (parallelised with Rayon across all cores).
