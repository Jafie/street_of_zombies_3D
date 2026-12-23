//! The ground: grass, the crossroads with its sidewalks and markings, and the remains of the
//! houses. It is laid out like the background image of the 2D game.

use bevy::prelude::*;

use super::SceneryBuilder;

/// Half the width of the road going away from the camera
pub(super) const VERTICAL_ROAD_HALF_WIDTH: f32 = 46.0;
/// Half the width of the road going from left to right
pub(super) const HORIZONTAL_ROAD_HALF_WIDTH: f32 = 42.0;
const SIDEWALK_WIDTH: f32 = 22.0;
/// The roads fade in the fog before their end
const ROAD_HALF_LENGTH: f32 = 2200.0;
/// The details of the roads stop there: farther, the fog hides them
const DETAILS_HALF_LENGTH: f32 = 920.0;

// Every layer is a little above the previous one, so they never flicker through each other
const ROAD_HEIGHT: f32 = 0.5;
const MARKING_HEIGHT: f32 = 1.0;
const RUIN_HEIGHT: f32 = 1.6;
const SIDEWALK_HEIGHT: f32 = 2.4;

const SLAB_LENGTH: f32 = 23.0;
const SLAB_GAP: f32 = 1.2;
const CROSSWALK_DEPTH: f32 = 20.0;
const DASH_LENGTH: f32 = 11.0;
const DASH_PERIOD: f32 = 23.0;
const FLOOR_TILE_SIZE: f32 = 11.0;

/// Center of the background image of the 2D game, in pixels
const IMAGE_CENTER: Vec2 = Vec2::new(665.0, 360.0);
/// Brick floors left from the houses: top left and bottom right corners, in pixels of the image
const BRICK_RUINS: [[f32; 4]; 8] = [
    [317., 151., 438., 171.],
    [340., 171., 374., 192.],
    [458., 151., 547., 171.],
    [363., 235., 397., 276.],
    [961., 67., 1007., 150.],
    [1007., 110., 1052., 150.],
    [846., 635., 868., 655.],
    [892., 635., 914., 655.],
];
/// Tiled floor of the last house, in pixels of the image
const TILED_FLOOR: [f32; 4] = [214., 586., 291., 652.];
/// Tufts of grass, in pixels of the image
#[rustfmt::skip]
const TUFTS: [[f32; 2]; 24] = [
    [343., 62.], [300., 125.], [230., 250.], [828., 125.], [806., 250.], [943., 230.],
    [1080., 208.], [1104., 250.], [298., 482.], [437., 628.], [806., 502.], [898., 482.],
    [1050., 550.], [1104., 586.], [1128., 628.], [1160., 502.], [200., 420.], [480., 520.],
    [540., 90.], [770., 80.], [1130., 90.], [180., 300.], [520., 620.], [770., 610.],
];
/// Stones, in pixels of the image
#[rustfmt::skip]
const STONES: [[f32; 2]; 9] = [
    [207., 114.], [460., 93.], [472., 166.], [483., 219.], [954., 145.], [299., 576.],
    [944., 597.], [414., 210.], [893., 580.],
];

/// The ground position of a pixel of the background image
fn from_image(pixel: Vec2) -> Vec2 {
    Vec2::new(pixel.x - IMAGE_CENTER.x, IMAGE_CENTER.y - pixel.y)
}

/// The center and the size on the ground of a rectangle of the background image
fn rectangle_from_image([left, top, right, bottom]: [f32; 4]) -> (Vec2, Vec2) {
    (
        from_image(Vec2::new((left + right) / 2.0, (top + bottom) / 2.0)),
        Vec2::new(right - left, bottom - top),
    )
}

pub(super) fn build(builder: &mut SceneryBuilder) {
    let grass = builder.matte(0.30, 0.38, 0.17);
    builder.block(Vec2::ZERO, -10.0, Vec2::splat(6000.0), 10.0, &grass);

    build_roads(builder);
    build_sidewalks(builder);
    build_markings(builder);
    build_brick_ruins(builder);
    build_tiled_floor(builder);
    build_vegetation(builder);
}

fn build_roads(builder: &mut SceneryBuilder) {
    let asphalt = builder.matte(0.17, 0.18, 0.25);

    builder.block(
        Vec2::ZERO,
        0.0,
        Vec2::new(2.0 * VERTICAL_ROAD_HALF_WIDTH, 2.0 * ROAD_HALF_LENGTH),
        ROAD_HEIGHT,
        &asphalt,
    );
    // In two parts, to not overlap the other road
    let length = ROAD_HALF_LENGTH - VERTICAL_ROAD_HALF_WIDTH;
    for side in [-1.0, 1.0] {
        builder.block(
            Vec2::new(side * (VERTICAL_ROAD_HALF_WIDTH + length / 2.0), 0.0),
            0.0,
            Vec2::new(length, 2.0 * HORIZONTAL_ROAD_HALF_WIDTH),
            ROAD_HEIGHT,
            &asphalt,
        );
    }
}

fn build_sidewalks(builder: &mut SceneryBuilder) {
    let slab = builder.matte(0.50, 0.51, 0.60);
    let slab_size = SLAB_LENGTH - SLAB_GAP;
    let slab_count = (DETAILS_HALF_LENGTH / SLAB_LENGTH) as u32;

    for side_x in [-1.0, 1.0] {
        for side_y in [-1.0, 1.0] {
            let corner = Vec2::new(
                side_x * (VERTICAL_ROAD_HALF_WIDTH + SIDEWALK_WIDTH / 2.0),
                side_y * (HORIZONTAL_ROAD_HALF_WIDTH + SIDEWALK_WIDTH / 2.0),
            );
            builder.block(
                corner,
                0.0,
                Vec2::splat(SIDEWALK_WIDTH),
                SIDEWALK_HEIGHT,
                &slab,
            );

            for index in 1..=slab_count {
                let distance = index as f32 * SLAB_LENGTH;
                builder.block(
                    corner + Vec2::new(side_x * distance, 0.0),
                    0.0,
                    Vec2::new(slab_size, SIDEWALK_WIDTH),
                    SIDEWALK_HEIGHT,
                    &slab,
                );
                builder.block(
                    corner + Vec2::new(0.0, side_y * distance),
                    0.0,
                    Vec2::new(SIDEWALK_WIDTH, slab_size),
                    SIDEWALK_HEIGHT,
                    &slab,
                );
            }
        }
    }
}

/// Paint the four arms of the crossroads
fn build_markings(builder: &mut SceneryBuilder) {
    let white = builder.matte(0.85, 0.86, 0.90);
    let yellow = builder.matte(0.90, 0.66, 0.15);

    let arms = [
        (
            Vec2::Y,
            HORIZONTAL_ROAD_HALF_WIDTH,
            VERTICAL_ROAD_HALF_WIDTH,
        ),
        (
            Vec2::NEG_Y,
            HORIZONTAL_ROAD_HALF_WIDTH,
            VERTICAL_ROAD_HALF_WIDTH,
        ),
        (
            Vec2::X,
            VERTICAL_ROAD_HALF_WIDTH,
            HORIZONTAL_ROAD_HALF_WIDTH,
        ),
        (
            Vec2::NEG_X,
            VERTICAL_ROAD_HALF_WIDTH,
            HORIZONTAL_ROAD_HALF_WIDTH,
        ),
    ];
    for (outwards, start, half_width) in arms {
        let across = outwards.perp();
        // `along` and `sideways` are measured from the center of the crossroads
        let mut paint = |along: f32, sideways: f32, length: f32, width: f32, material| {
            builder.block(
                outwards * along + across * sideways,
                0.0,
                (outwards * length + across * width).abs(),
                MARKING_HEIGHT,
                material,
            );
        };

        // Crosswalk
        let stripe_count = 12;
        let stripe_period = 2.0 * half_width / stripe_count as f32;
        for index in 0..stripe_count {
            let sideways = -half_width + (index as f32 + 0.5) * stripe_period;
            paint(
                start + 2.0 + CROSSWALK_DEPTH / 2.0,
                sideways,
                CROSSWALK_DEPTH,
                stripe_period * 0.55,
                &white,
            );
        }

        // Stop line
        let lines_start = start + CROSSWALK_DEPTH + 9.0;
        paint(lines_start - 2.0, 0.0, 3.5, 2.0 * half_width - 2.0, &white);

        // Double yellow line in the middle
        let length = DETAILS_HALF_LENGTH - lines_start;
        for sideways in [-2.6, 2.6] {
            paint(lines_start + length / 2.0, sideways, length, 2.2, &yellow);
        }

        // Dashes between the lanes
        let dash_count = (length / DASH_PERIOD) as u32;
        for index in 0..dash_count {
            let along = lines_start + 10.0 + index as f32 * DASH_PERIOD;
            for sideways in [-half_width / 2.0, half_width / 2.0] {
                paint(along, sideways, DASH_LENGTH, 2.8, &white);
            }
        }
    }
}

fn build_brick_ruins(builder: &mut SceneryBuilder) {
    let brick = builder.matte(0.42, 0.24, 0.19);
    let mortar = builder.matte(0.30, 0.17, 0.14);
    for ruin in BRICK_RUINS {
        let (center, size) = rectangle_from_image(ruin);
        builder.block(center, 0.0, size, RUIN_HEIGHT * 0.6, &mortar);

        // Rows of bricks
        let row_count = (size.y / 7.0).max(1.0) as u32;
        let row_depth = size.y / row_count as f32;
        for row in 0..row_count {
            let y = center.y - size.y / 2.0 + (row as f32 + 0.5) * row_depth;
            let brick_count = (size.x / 14.0).max(1.0) as u32;
            let brick_width = size.x / brick_count as f32;
            for index in 0..brick_count {
                // A few bricks are missing
                if (index * 5 + row * 3) % 11 == 4 {
                    continue;
                }
                let x = center.x - size.x / 2.0 + (index as f32 + 0.5) * brick_width;
                builder.block(
                    Vec2::new(x, y),
                    0.0,
                    Vec2::new(brick_width - 1.4, row_depth - 1.4),
                    RUIN_HEIGHT,
                    &brick,
                );
            }
        }
    }
}

fn build_tiled_floor(builder: &mut SceneryBuilder) {
    let border = builder.matte(0.14, 0.16, 0.24);
    let light_tile = builder.matte(0.62, 0.57, 0.48);
    let dark_tile = builder.matte(0.36, 0.34, 0.36);
    let (center, size) = rectangle_from_image(TILED_FLOOR);
    builder.block(center, 0.0, size + 8.0, RUIN_HEIGHT * 0.6, &border);
    let columns = (size.x / FLOOR_TILE_SIZE) as u32;
    let rows = (size.y / FLOOR_TILE_SIZE) as u32;
    for column in 0..columns {
        for row in 0..rows {
            let offset = (Vec2::new(column as f32, row as f32) + 0.5) * FLOOR_TILE_SIZE;
            let tile = if (column + row) % 2 == 0 {
                &light_tile
            } else {
                &dark_tile
            };
            builder.block(
                center - size / 2.0 + offset,
                0.0,
                Vec2::splat(FLOOR_TILE_SIZE),
                RUIN_HEIGHT,
                tile,
            );
        }
    }
}

fn build_vegetation(builder: &mut SceneryBuilder) {
    let leaf = builder.matte(0.36, 0.56, 0.18);
    for tuft in TUFTS {
        let center = from_image(Vec2::from(tuft));
        for (offset, height) in [
            (Vec2::ZERO, 10.0),
            (Vec2::new(6.0, 3.0), 7.0),
            (Vec2::new(-5.0, -4.0), 8.0),
            (Vec2::new(-9.0, 2.0), 5.0),
            (Vec2::new(11.0, -3.0), 5.0),
        ] {
            builder.spike(center + offset, 0.0, 4.0, height, &leaf);
        }
    }

    let stone = builder.matte(0.27, 0.29, 0.36);
    for stone_position in STONES {
        let center = from_image(Vec2::from(stone_position));
        builder.block(center, 0.0, Vec2::new(11.0, 8.0), 5.0, &stone);
        builder.block(
            center + Vec2::new(6.0, -4.0),
            0.0,
            Vec2::new(6.0, 6.0),
            3.0,
            &stone,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::is_outside_arena;

    #[test]
    fn center_of_the_image_is_the_center_of_the_arena() {
        assert_eq!(from_image(IMAGE_CENTER), Vec2::ZERO);
    }

    #[test]
    fn top_of_the_image_is_away_from_the_camera() {
        assert!(from_image(Vec2::new(IMAGE_CENTER.x, 0.0)).y > 0.0);
    }

    #[test]
    fn ruins_are_inside_the_arena() {
        for ruin in BRICK_RUINS.into_iter().chain([TILED_FLOOR]) {
            let (center, size) = rectangle_from_image(ruin);

            assert!(!is_outside_arena(center - size / 2.0));
            assert!(!is_outside_arena(center + size / 2.0));
        }
    }
}
