# RT — Ray Tracer in Rust

A CPU ray tracer written from scratch in Rust, supporting multiple primitive shapes, physically-based shading, hard shadows, mirror reflections, and refraction.

---

## Gallery

> Images are rendered at 800×600 and saved as PPM. Convert to PNG with `ffmpeg -i scene.ppm scene.png` or any image viewer that supports PPM.

**Scene 1 — Sphere on a checkerboard plane**
![Scene 1](images/scene1_sphere.ppm)

**Scene 2 — Cube with lower ambient light**
![Scene 2](images/scene2_plane_cube.ppm)

**Scene 3 — All object types (front view)**
![Scene 3](images/scene3_all_objects.ppm)

**Scene 4 — All object types (alternate angle)**
![Scene 4](images/scene4_alt_angle.ppm)

---

## Features

- **Primitives**: Sphere, Plane, Axis-aligned Cube, Cylinder
- **Materials**
  - Matte (Lambertian diffuse only)
  - Plastic (diffuse + Blinn-Phong specular)
  - Metal (specular + configurable reflectivity)
  - Glass (transparency + IOR + total internal reflection)
- **Lighting**: Multiple colored point lights with per-light intensity
- **Shading model**: Ambient + Lambertian diffuse + Blinn-Phong specular
- **Hard shadows** — shadow rays cast toward each light
- **Mirror reflections** — recursive ray bouncing (up to 8 depths), toggleable with `-r`
- **Refraction** — Snell's law with total internal reflection fallback
- **Checkerboard texture** on planes
- **Anti-aliasing** — stochastic multi-sample-per-pixel (MSAA)
- **Gamma correction** — gamma 2 (sqrt) applied on output
- **Parallel rendering** — row-level parallelism via [Rayon](https://github.com/rayon-rs/rayon)
- Sky gradient background (blue-white vertical lerp)

---

## Building

```bash
# Debug build
cargo build

# Optimized release build (recommended)
cargo build --release
```

---

## Usage

The renderer writes a PPM image to **stdout**. Redirect it to a file:

```bash
cargo run --release -- [OPTIONS] > output.ppm
```

### Options

| Flag | Default | Description |
|------|---------|-------------|
| `--scene <N>` | `3` | Scene to render (1–4) |
| `--width <W>` | `800` | Image width in pixels |
| `--height <H>` | `600` | Image height in pixels |
| `--samples <S>` | `8` | Samples per pixel (higher = less noise) |
| `-r` | off | Enable mirror reflections |

### Examples

```bash
# Render scene 1 at default settings
cargo run --release -- --scene 1 > scene1.ppm

# High-quality render of scene 3 with reflections
cargo run --release -- --scene 3 --samples 64 -r > scene3_hq.ppm

# 1080p render of scene 4
cargo run --release -- --scene 4 --width 1920 --height 1080 --samples 32 > scene4_1080p.ppm
```

---

## Scenes

| Scene | Description |
|-------|-------------|
| 1 | Pink sphere + accent purple sphere on a checkerboard plane, two-light setup |
| 2 | Blue metallic cube on a checkered plane with reduced ambient brightness |
| 3 | One of every shape (sphere, cube, cylinder) — front-facing camera |
| 4 | Same as scene 3 from a side/elevated camera angle |

---

## Project Structure

```
src/
├── main.rs       — CLI entry point, scene definitions, PPM writer
├── renderer.rs   — Core ray_color function (shading, shadows, reflection, refraction)
├── scene.rs      — Scene container, BVH-less hit traversal, sky background
├── camera.rs     — Perspective camera with look-at
├── vec3.rs       — Vec3 / Color / Point3 math (dot, cross, reflect, refract)
├── ray.rs        — Ray struct
├── hittable.rs   — HitRecord trait
├── sphere.rs     — Sphere primitive
├── plane.rs      — Infinite plane with optional checker texture
├── cube.rs       — Axis-aligned box
├── cylinder.rs   — Finite cylinder
├── light.rs      — PointLight
└── material.rs   — Material (matte / plastic / metal / glass)
```

---

## Dependencies

- [`rand`](https://crates.io/crates/rand) `0.8` — stochastic sampling for MSAA
- [`rayon`](https://crates.io/crates/rayon) `1.8` — data-parallel row rendering
