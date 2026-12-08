//! Procedural textures, generated at startup.
//!
//! No binary assets ship with the game (and nothing is downloaded): bark,
//! foliage and ground detail are synthesised from value-noise into RGBA8
//! images. Generation is a few milliseconds for 256x256 and happens once, so
//! it costs no frame time.
//!
//! Realism here comes from *material response*: an albedo with real tonal
//! variation plus a matching normal map, lit by the sun and AO pass.

use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::math::Vec3;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Edge length of every generated texture. 256 is plenty at 720p and keeps
/// both generation time and VRAM trivial on an integrated GPU.
const SIZE: u32 = 256;

fn build(mut shade: impl FnMut(f32, f32) -> [u8; 4], srgb: bool) -> Image {
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            // Sample in [0,1) texture space so patterns tile seamlessly-ish.
            let u = x as f32 / SIZE as f32;
            let v = y as f32 / SIZE as f32;
            data.extend_from_slice(&shade(u, v));
        }
    }

    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        // Normal maps must not be sRGB-decoded.
        TextureFormat::Rgba8Unorm
    };

    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x1652_1C6B)
        ^ (y as u32).wrapping_mul(0x27D4_EB2D)
        ^ seed.wrapping_mul(0x9E37_79B9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2545_F491);
    h ^= h >> 13;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Smoothstep interpolation used by the lattice noise.
fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (xi, yi) = (xi as i32, yi as i32);

    let u = smoothstep(fx);
    let v = smoothstep(fy);

    let a = hash(xi, yi, seed);
    let b = hash(xi + 1, yi, seed);
    let c = hash(xi, yi + 1, seed);
    let d = hash(xi + 1, yi + 1, seed);

    let bottom = a + (b - a) * u;
    let top = c + (d - c) * u;
    bottom + (top - bottom) * v
}

fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut normalisation = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;

    for octave in 0..octaves {
        sum += amplitude * value_noise(x * frequency, y * frequency, seed + octave * 131);
        normalisation += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    sum / normalisation
}

/// Bark height field: vertical streaks (high frequency around the trunk,
/// low frequency along it) — this is what reads as "bark" rather than "mud".
fn bark_height(u: f32, v: f32) -> f32 {
    let ridges = fbm(u * 12.0, v * 2.0, 4, 17);
    let grain = fbm(u * 34.0, v * 6.0, 3, 91);
    0.62 * ridges + 0.38 * grain
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn to_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0) as u8
}

/// Bark albedo: weathered brown with dark cracks and green moss in the deep
/// fissures.
pub fn bark_albedo() -> Image {
    build(
        |u, v| {
            let h = bark_height(u, v);
            let crack = (1.0 - h).powf(3.0);
            let moss = fbm(u * 5.0, v * 5.0, 4, 401);

            let r = lerp(0.14, 0.36, h) - crack * 0.08;
            let g = lerp(0.10, 0.29, h) - crack * 0.07;
            let b = lerp(0.07, 0.21, h) - crack * 0.05;

            // Moss creeps in where the albedo is already dark (cracks).
            let moss_amount = (crack * 0.5 + 0.1) * moss;
            [
                to_byte(r * (1.0 - moss_amount * 0.6)),
                to_byte(g * (1.0 + moss_amount * 0.5)),
                to_byte(b * (1.0 - moss_amount * 0.3)),
                255,
            ]
        },
        true,
    )
}

/// Bark normal map derived from the same height field, so lighting matches
/// the colour instead of sliding across it.
pub fn bark_normal() -> Image {
    let eps = 1.0 / SIZE as f32;
    let strength = 2.2;

    build(
        |u, v| {
            let dx = bark_height((u + eps).fract(), v) - bark_height((u - eps).fract(), v);
            let dy = bark_height(u, (v + eps).fract()) - bark_height(u, (v - eps).fract());

            let normal = Vec3::new(-dx * strength, -dy * strength, 1.0).normalize();
            [
                to_byte(normal.x * 0.5 + 0.5),
                to_byte(normal.y * 0.5 + 0.5),
                to_byte(normal.z * 0.5 + 0.5),
                255,
            ]
        },
        false,
    )
}

/// Ground: dark soil with moss patches and fine speckle.
pub fn ground_albedo() -> Image {
    build(
        |u, v| {
            let soil = fbm(u * 6.0, v * 6.0, 5, 733);
            let moss = fbm(u * 3.0, v * 3.0, 4, 907);
            let speckle = value_noise(u * 180.0, v * 180.0, 55);

            let moss_amount = smoothstep(((moss - 0.45) * 3.0).clamp(0.0, 1.0));

            let soil_r = lerp(0.12, 0.26, soil);
            let soil_g = lerp(0.10, 0.22, soil);
            let soil_b = lerp(0.08, 0.16, soil);

            let r = lerp(soil_r, 0.13, moss_amount) + (speckle - 0.5) * 0.03;
            let g = lerp(soil_g, 0.22, moss_amount) + (speckle - 0.5) * 0.03;
            let b = lerp(soil_b, 0.09, moss_amount) + (speckle - 0.5) * 0.03;

            [to_byte(r), to_byte(g), to_byte(b), 255]
        },
        true,
    )
}

/// Foliage albedo: clustered leaf noise, deep green with lighter highlights.
pub fn foliage_albedo() -> Image {
    build(
        |u, v| {
            let clump = fbm(u * 14.0, v * 14.0, 4, 1301);
            let leaf = value_noise(u * 90.0, v * 90.0, 1777);

            let shade = 0.55 * clump + 0.45 * leaf;
            let r = lerp(0.06, 0.20, shade);
            let g = lerp(0.13, 0.38, shade);
            let b = lerp(0.05, 0.13, shade);

            [to_byte(r), to_byte(g), to_byte(b), 255]
        },
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every generator must produce a correctly sized RGBA8 buffer, or the
    /// renderer will reject the texture at runtime.
    #[test]
    fn generated_images_have_expected_layout() {
        for image in [
            bark_albedo(),
            bark_normal(),
            ground_albedo(),
            foliage_albedo(),
        ] {
            let expected = (SIZE * SIZE * 4) as usize;
            assert_eq!(
                image.data.as_ref().map(Vec::len),
                Some(expected),
                "unexpected texture byte length"
            );
        }
    }

    /// A normal map must stay in the +Z hemisphere, otherwise the surface
    /// would be lit from behind and read as black.
    #[test]
    fn normal_map_stays_in_valid_hemisphere() {
        let image = bark_normal();
        let data = image.data.as_ref().expect("normal map data");

        let (pixels, _remainder) = data.as_chunks::<4>();
        for pixel in pixels {
            let z = pixel[2] as f32 / 255.0 * 2.0 - 1.0;
            assert!(z >= 0.0, "normal map Z must never point backwards");
        }
    }
}
