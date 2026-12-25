//! The only texture of the scenery: random patterns drawn when the game starts, so there is nothing
//! to download. The shaders read it at several scales.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Width and height of the texture, in pixels. A power of two, for its smaller versions.
const SIZE: usize = 256;
const CHANNELS: usize = 4;

/// Number of cells of the coarsest pattern of each channel, across the texture
const CLOUD_CELLS: i32 = 4;
const PATCH_CELLS: i32 = 7;
const GRAIN_CELLS: i32 = 32;
const CRACK_CELLS: i32 = 9;

/// The noise texture. It repeats itself without a visible border.
///
/// - red: large clouds
/// - green: patches
/// - blue: fine grain
/// - alpha: distance to the closest crack, 0 being on it
pub fn noise_image() -> Image {
    let mut levels = vec![largest_level()];
    while levels[levels.len() - 1].len() > CHANNELS {
        levels.push(half_level(&levels[levels.len() - 1]));
    }

    let size = Extent3d {
        width: SIZE as u32,
        height: SIZE as u32,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.data = Some(levels.concat());
    // Seen from the side, the far ground would twinkle without the smaller versions
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..Default::default()
    });
    image
}

fn largest_level() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(SIZE * SIZE * CHANNELS);

    for y in 0..SIZE {
        for x in 0..SIZE {
            let position = Vec2::new(x as f32, y as f32) / SIZE as f32;
            for value in [
                contrasted(layered_noise(position, CLOUD_CELLS, 4, 1), 1.9),
                contrasted(layered_noise(position, PATCH_CELLS, 3, 2), 1.7),
                contrasted(layered_noise(position, GRAIN_CELLS, 3, 3), 1.6),
                crack_distance(position),
            ] {
                pixels.push((value * 255.0).round() as u8);
            }
        }
    }
    pixels
}

/// The same picture, half as large: each pixel is the mean of 4
fn half_level(pixels: &[u8]) -> Vec<u8> {
    let size = (pixels.len() / CHANNELS).isqrt();
    let half = size / 2;
    let pixel =
        |x: usize, y: usize, channel: usize| u32::from(pixels[(y * size + x) * CHANNELS + channel]);

    let mut result = Vec::with_capacity(half * half * CHANNELS);
    for y in 0..half {
        for x in 0..half {
            for channel in 0..CHANNELS {
                let sum = pixel(2 * x, 2 * y, channel)
                    + pixel(2 * x + 1, 2 * y, channel)
                    + pixel(2 * x, 2 * y + 1, channel)
                    + pixel(2 * x + 1, 2 * y + 1, channel);
                result.push((sum / 4) as u8);
            }
        }
    }
    result
}

/// Several layers of noise, each one twice as fine and half as strong as the one before. From 0 to 1.
fn layered_noise(position: Vec2, cells: i32, layers: u32, seed: i32) -> f32 {
    let mut sum = 0.0;
    let mut total = 0.0;
    for layer in 0..layers {
        let strength = 0.5f32.powi(layer as i32);
        sum += strength * smooth_noise(position, cells << layer, seed + layer as i32 * 17);
        total += strength;
    }
    sum / total
}

/// Random values at the corners of the cells, blended between them
fn smooth_noise(position: Vec2, cells: i32, seed: i32) -> f32 {
    let position = position * cells as f32;
    let cell = position.floor();
    let progress = position - cell;
    let blend = progress * progress * (3.0 - 2.0 * progress);
    let corner = |x: i32, y: i32| {
        // The last cell goes on with the first one
        let x = (cell.x as i32 + x).rem_euclid(cells);
        let y = (cell.y as i32 + y).rem_euclid(cells);
        random(x, y, seed)
    };

    let low = corner(0, 0).lerp(corner(1, 0), blend.x);
    let high = corner(0, 1).lerp(corner(1, 1), blend.x);
    low.lerp(high, blend.y)
}

/// Distance to the border between the two closest of many random points: it draws a net of cracks
fn crack_distance(position: Vec2) -> f32 {
    // Bent by some noise, the cracks are not straight
    let bend = Vec2::new(
        smooth_noise(position, 32, 71) - 0.5,
        smooth_noise(position, 32, 72) - 0.5,
    );
    let position = position * CRACK_CELLS as f32 + bend * 0.45;
    let cell = position.floor();

    let mut closest = f32::MAX;
    let mut second = f32::MAX;
    for y in -1..=1 {
        for x in -1..=1 {
            let neighbor = cell + Vec2::new(x as f32, y as f32);
            let wrapped_x = (neighbor.x as i32).rem_euclid(CRACK_CELLS);
            let wrapped_y = (neighbor.y as i32).rem_euclid(CRACK_CELLS);
            let point = neighbor
                + Vec2::new(
                    random(wrapped_x, wrapped_y, 81),
                    random(wrapped_x, wrapped_y, 82),
                );
            let distance = position.distance(point);
            if distance < closest {
                second = closest;
                closest = distance;
            } else if distance < second {
                second = distance;
            }
        }
    }
    ((second - closest) * 2.0).min(1.0)
}

/// Spread the values away from the middle: the layers of noise are too close to it
fn contrasted(value: f32, factor: f32) -> f32 {
    ((value - 0.5) * factor + 0.5).clamp(0.0, 1.0)
}

/// A number from 0 to 1, always the same for the same cell
fn random(x: i32, y: i32, seed: i32) -> f32 {
    let mut hash = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add((seed as u32).wrapping_mul(0xC2B2_AE3D));
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x2C1B_3C6D);
    hash = (hash ^ (hash >> 12)).wrapping_mul(0x297A_2D39);
    hash ^= hash >> 15;
    hash as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_has_all_its_smaller_versions() {
        let image = noise_image();

        // 256, 128, 64, 32, 16, 8, 4, 2 and 1 pixels
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        let pixels: usize = (0..9).map(|level| (SIZE >> level).pow(2)).sum();
        assert_eq!(image.data.unwrap().len(), pixels * CHANNELS);
    }

    #[test]
    fn noise_repeats_itself() {
        for (x, y) in [(0.1, 0.3), (0.95, 0.6)] {
            let position = Vec2::new(x, y);
            for next in [Vec2::X, Vec2::Y] {
                let noise = |position| layered_noise(position, CLOUD_CELLS, 4, 1);
                assert!((noise(position) - noise(position + next)).abs() < 1e-3);
                let cracks = crack_distance(position) - crack_distance(position + next);
                assert!(cracks.abs() < 1e-3);
            }
        }
    }

    #[test]
    fn every_channel_uses_most_of_its_range() {
        let pixels = largest_level();

        for channel in 0..CHANNELS {
            let values = || pixels.iter().skip(channel).step_by(CHANNELS);
            assert!(*values().min().unwrap() < 40, "channel {channel}");
            assert!(*values().max().unwrap() > 215, "channel {channel}");
        }
    }
}
