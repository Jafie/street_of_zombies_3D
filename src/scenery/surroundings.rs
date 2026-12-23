//! What stands around the arena: fences, street lamps, wrecked cars, trees and buildings.
//!
//! The side of the camera only has low objects, so they never hide the fight.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::ground::{HORIZONTAL_ROAD_HALF_WIDTH, VERTICAL_ROAD_HALF_WIDTH};
use super::SceneryBuilder;
use crate::game::ARENA_HALF_SIZE;
use crate::math::ground_to_world;

/// Space between the limit of the arena and the fence, wide enough for half a character
const FENCE_MARGIN: f32 = 26.0;
const FENCE_POST_PERIOD: f32 = 42.0;
/// How far a roadblock goes on each side of the road, to close the sidewalks too
const ROADBLOCK_MARGIN: f32 = 24.0;
/// Number of concrete blocks of a roadblock
const ROADBLOCK_COUNT: u32 = 4;

const LAMP_HEIGHT: f32 = 150.0;
const LAMP_ARM_LENGTH: f32 = 34.0;
const LAMP_COLOR: Color = Color::srgb(1.0, 0.72, 0.38);
const LAMP_INTENSITY: f32 = 7.0e8;
const LAMP_RANGE: f32 = 520.0;
const LAMP_ANGLE: f32 = 1.05;
/// Position of each lamp, and where its arm points
const LAMPS: [(Vec2, Vec2); 6] = [
    (Vec2::new(-92.0, 342.0), Vec2::X),
    (Vec2::new(92.0, 342.0), Vec2::NEG_X),
    (Vec2::new(-545.0, 90.0), Vec2::NEG_Y),
    (Vec2::new(-545.0, -90.0), Vec2::Y),
    (Vec2::new(545.0, 90.0), Vec2::NEG_Y),
    (Vec2::new(545.0, -90.0), Vec2::Y),
];

/// Position, angle in radians and color index of each wrecked car
const CARS: [(Vec2, f32, usize); 6] = [
    (Vec2::new(-22.0, 400.0), 1.35, 0),
    (Vec2::new(24.0, 520.0), 1.75, 1),
    (Vec2::new(-610.0, 18.0), 0.25, 2),
    (Vec2::new(620.0, -16.0), -0.35, 0),
    (Vec2::new(740.0, 22.0), 0.1, 1),
    (Vec2::new(-760.0, -20.0), -0.15, 1),
];

const TREES: [(Vec2, f32); 12] = [
    (Vec2::new(-455.0, 352.0), 1.0),
    (Vec2::new(-250.0, 350.0), 0.8),
    (Vec2::new(235.0, 352.0), 0.95),
    (Vec2::new(465.0, 350.0), 1.1),
    (Vec2::new(-562.0, 285.0), 0.9),
    (Vec2::new(565.0, 290.0), 0.85),
    (Vec2::new(-570.0, -190.0), 1.0),
    (Vec2::new(575.0, -170.0), 0.9),
    (Vec2::new(-575.0, -290.0), 0.75),
    (Vec2::new(570.0, -285.0), 0.8),
    (Vec2::new(-560.0, 165.0), 0.7),
    (Vec2::new(562.0, 175.0), 0.75),
];

struct Building {
    center: Vec2,
    size: Vec2,
    height: f32,
    /// Side with the windows: the one facing the arena
    front: Vec2,
    color: usize,
}

impl Building {
    /// The ground position on the front wall, `offset` away from its middle
    fn front_position(&self, offset: f32) -> Vec2 {
        self.center
            + self.front * self.size.dot(self.front.abs()) / 2.0
            + self.front.perp() * offset
    }

    /// The size on the ground of something flat on the front wall
    fn size_on_front(&self, length: f32) -> Vec2 {
        size_along(self.front.perp(), length, 2.0)
    }

    /// How many columns and rows of windows fit on the front wall
    fn window_grid(&self) -> (u32, u32) {
        let front_length = self.size.dot(self.front.perp().abs());

        (
            (front_length / WINDOW_PERIOD.x) as u32,
            ((self.height - FIRST_WINDOW_HEIGHT) / WINDOW_PERIOD.y) as u32,
        )
    }
}

const fn building(
    x: f32,
    y: f32,
    width: f32,
    depth: f32,
    height: f32,
    front: Vec2,
    color: usize,
) -> Building {
    Building {
        center: Vec2::new(x, y),
        size: Vec2::new(width, depth),
        height,
        front,
        color,
    }
}

const BUILDINGS: [Building; 16] = [
    // Along the far side of the arena
    building(-560.0, 480.0, 200.0, 170.0, 250.0, Vec2::NEG_Y, 0),
    building(-352.0, 470.0, 185.0, 150.0, 170.0, Vec2::NEG_Y, 1),
    building(-172.0, 485.0, 150.0, 180.0, 300.0, Vec2::NEG_Y, 2),
    building(180.0, 475.0, 165.0, 160.0, 210.0, Vec2::NEG_Y, 1),
    building(372.0, 490.0, 190.0, 190.0, 330.0, Vec2::NEG_Y, 0),
    building(580.0, 475.0, 190.0, 160.0, 190.0, Vec2::NEG_Y, 2),
    // On the left
    building(-720.0, 235.0, 180.0, 230.0, 210.0, Vec2::X, 2),
    building(-725.0, -205.0, 180.0, 230.0, 160.0, Vec2::X, 1),
    // On the right
    building(720.0, 235.0, 180.0, 230.0, 240.0, Vec2::NEG_X, 1),
    building(725.0, -205.0, 180.0, 230.0, 180.0, Vec2::NEG_X, 0),
    // Behind, fading in the fog
    building(-420.0, 800.0, 260.0, 160.0, 420.0, Vec2::NEG_Y, 2),
    building(-200.0, 820.0, 170.0, 160.0, 340.0, Vec2::NEG_Y, 0),
    building(210.0, 830.0, 190.0, 160.0, 460.0, Vec2::NEG_Y, 2),
    building(480.0, 810.0, 260.0, 160.0, 380.0, Vec2::NEG_Y, 1),
    building(-820.0, 560.0, 220.0, 220.0, 360.0, Vec2::NEG_Y, 1),
    building(830.0, 560.0, 220.0, 220.0, 390.0, Vec2::NEG_Y, 2),
];

const WINDOW_SIZE: Vec2 = Vec2::new(20.0, 28.0);
const WINDOW_PERIOD: Vec2 = Vec2::new(40.0, 52.0);
/// Height of the bottom of the first row of windows
const FIRST_WINDOW_HEIGHT: f32 = 52.0;

pub(super) fn build(builder: &mut SceneryBuilder) {
    build_fences(builder);
    build_lamps(builder);
    build_cars(builder);
    build_trees(builder);
    build_buildings(builder);
}

/// Close the arena: roadblocks across the roads, wooden fences on the grass
fn build_fences(builder: &mut SceneryBuilder) {
    let materials = FenceMaterials {
        wood: builder.matte(0.34, 0.24, 0.16),
        concrete: builder.matte(0.55, 0.55, 0.57),
        warning: builder.matte(0.75, 0.13, 0.08),
    };
    let limit = ARENA_HALF_SIZE + FENCE_MARGIN;

    for (outwards, distance, half_length, road_half_width) in [
        (Vec2::Y, limit.y, limit.x, VERTICAL_ROAD_HALF_WIDTH),
        (Vec2::NEG_Y, limit.y, limit.x, VERTICAL_ROAD_HALF_WIDTH),
        (Vec2::X, limit.x, limit.y, HORIZONTAL_ROAD_HALF_WIDTH),
        (Vec2::NEG_X, limit.x, limit.y, HORIZONTAL_ROAD_HALF_WIDTH),
    ] {
        let side = ArenaSide {
            outwards,
            distance,
            half_length,
            roadblock_half_width: road_half_width + ROADBLOCK_MARGIN,
        };
        build_roadblock(builder, &side, &materials);
        build_fence(builder, &side, &materials);
    }
}

struct FenceMaterials {
    wood: Handle<StandardMaterial>,
    concrete: Handle<StandardMaterial>,
    warning: Handle<StandardMaterial>,
}

/// One of the four sides closing the arena
struct ArenaSide {
    outwards: Vec2,
    /// From the center of the arena
    distance: f32,
    half_length: f32,
    roadblock_half_width: f32,
}

impl ArenaSide {
    /// The ground position on this side, `offset` away from its middle
    fn position(&self, offset: f32) -> Vec2 {
        self.outwards * self.distance + self.outwards.perp() * offset
    }

    /// The size on the ground of an object lying along this side
    fn size(&self, length: f32, thickness: f32) -> Vec2 {
        size_along(self.outwards.perp(), length, thickness)
    }
}

/// The size on the ground of an object whose length follows a direction, `direction` being one of
/// the axes
fn size_along(direction: Vec2, length: f32, thickness: f32) -> Vec2 {
    (direction * length + direction.perp() * thickness).abs()
}

/// Concrete blocks across the road, each with a red band
fn build_roadblock(builder: &mut SceneryBuilder, side: &ArenaSide, materials: &FenceMaterials) {
    let block_length = 2.0 * side.roadblock_half_width / ROADBLOCK_COUNT as f32;

    for index in 0..ROADBLOCK_COUNT {
        let center =
            side.position(-side.roadblock_half_width + (index as f32 + 0.5) * block_length);
        for (bottom, length, thickness, height, material) in [
            (0.0, block_length - 3.0, 12.0, 6.0, &materials.concrete),
            (6.0, block_length - 3.0, 7.0, 13.0, &materials.concrete),
            (10.0, block_length - 12.0, 7.6, 5.0, &materials.warning),
        ] {
            builder.block(
                center,
                bottom,
                side.size(length, thickness),
                height,
                material,
            );
        }
    }
}

/// Two rails on posts, on both sides of the roadblock
fn build_fence(builder: &mut SceneryBuilder, side: &ArenaSide, materials: &FenceMaterials) {
    let length = side.half_length - side.roadblock_half_width;
    let post_count = (length / FENCE_POST_PERIOD) as u32;

    for sign in [-1.0, 1.0] {
        let middle = side.position(sign * (side.roadblock_half_width + length / 2.0));
        for height in [7.0, 15.0] {
            builder.block(middle, height, side.size(length, 1.6), 3.0, &materials.wood);
        }

        for index in 0..=post_count {
            let offset = side.roadblock_half_width + index as f32 * length / post_count as f32;
            builder.block(
                side.position(sign * offset),
                0.0,
                Vec2::splat(4.0),
                21.0,
                &materials.wood,
            );
        }
    }
}

fn build_lamps(builder: &mut SceneryBuilder) {
    let metal = builder.matte(0.12, 0.13, 0.15);
    let bulb = builder.glowing(9.0, 5.5, 2.2);

    for (position, arm_direction) in LAMPS {
        let arm_end = position + arm_direction * LAMP_ARM_LENGTH;
        let arm_center = position + arm_direction * LAMP_ARM_LENGTH / 2.0;
        let arm_size = size_along(arm_direction, LAMP_ARM_LENGTH, 3.0);

        builder.block(position, 0.0, Vec2::splat(9.0), 8.0, &metal);
        builder.block(position, 0.0, Vec2::splat(4.0), LAMP_HEIGHT, &metal);
        builder.block(arm_center, LAMP_HEIGHT - 3.0, arm_size, 3.0, &metal);
        builder.block(arm_end, LAMP_HEIGHT - 5.0, Vec2::splat(13.0), 5.0, &metal);
        builder.block(arm_end, LAMP_HEIGHT - 7.0, Vec2::splat(9.0), 2.0, &bulb);

        builder.commands.spawn((
            SpotLight {
                color: LAMP_COLOR,
                intensity: LAMP_INTENSITY,
                range: LAMP_RANGE,
                outer_angle: LAMP_ANGLE,
                inner_angle: LAMP_ANGLE * 0.4,
                ..Default::default()
            },
            Transform::from_translation(ground_to_world(arm_end, LAMP_HEIGHT - 8.0))
                .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        ));
    }
}

fn build_cars(builder: &mut SceneryBuilder) {
    let paints = [
        builder.matte(0.45, 0.10, 0.08),
        builder.matte(0.14, 0.24, 0.38),
        builder.matte(0.55, 0.50, 0.38),
    ];
    let glass = builder.matte(0.05, 0.07, 0.10);
    let rubber = builder.matte(0.04, 0.04, 0.05);
    let models = builder.models;

    for (position, angle, paint) in CARS {
        let paint = &paints[paint];
        // Size and center of each box, the car heading along x
        let mut boxes = vec![
            (
                Vec3::new(92.0, 14.0, 38.0),
                Vec3::new(0.0, 14.0, 0.0),
                paint,
            ),
            (
                Vec3::new(48.0, 13.0, 33.0),
                Vec3::new(-5.0, 27.0, 0.0),
                &glass,
            ),
            (
                Vec3::new(44.0, 3.0, 34.0),
                Vec3::new(-5.0, 34.5, 0.0),
                paint,
            ),
        ];
        for x in [-29.0, 29.0] {
            for z in [-17.0, 17.0] {
                boxes.push((Vec3::new(17.0, 15.0, 7.0), Vec3::new(x, 7.5, z), &rubber));
            }
        }

        builder
            .commands
            .spawn((
                Transform::from_translation(ground_to_world(position, 0.0))
                    .with_rotation(Quat::from_rotation_y(angle)),
                Visibility::default(),
            ))
            .with_children(|car| {
                for part in boxes {
                    car.spawn(models.box_part(part));
                }
            });
    }
}

fn build_trees(builder: &mut SceneryBuilder) {
    let bark = builder.matte(0.24, 0.16, 0.11);
    let leaves = builder.matte(0.11, 0.24, 0.13);

    for (position, scale) in TREES {
        builder.block(position, 0.0, Vec2::splat(9.0 * scale), 32.0 * scale, &bark);
        for (bottom, diameter, height) in
            [(24.0, 68.0, 52.0), (52.0, 54.0, 46.0), (80.0, 38.0, 42.0)]
        {
            builder.spike(
                position,
                bottom * scale,
                diameter * scale,
                height * scale,
                &leaves,
            );
        }
    }
}

fn build_buildings(builder: &mut SceneryBuilder) {
    let walls = [
        builder.matte(0.30, 0.20, 0.18),
        builder.matte(0.27, 0.27, 0.31),
        builder.matte(0.25, 0.23, 0.20),
    ];
    let trim = builder.matte(0.15, 0.15, 0.18);
    let dark_window = builder.matte(0.05, 0.06, 0.10);
    let lit_window = builder.glowing(1.9, 1.15, 0.42);

    for (index, building) in BUILDINGS.iter().enumerate() {
        let Building {
            center,
            size,
            height,
            ..
        } = *building;
        builder.block(center, 0.0, size, height, &walls[building.color]);
        // Edge of the roof, door
        builder.block(center, height, size + 8.0, 8.0, &trim);
        builder.block(
            building.front_position(0.0),
            0.0,
            building.size_on_front(30.0),
            40.0,
            &trim,
        );

        let (columns, rows) = building.window_grid();
        for column in 0..columns {
            let offset = (column as f32 - (columns - 1) as f32 / 2.0) * WINDOW_PERIOD.x;
            for row in 0..rows {
                let window = if is_window_lit(index as u32, column, row) {
                    &lit_window
                } else {
                    &dark_window
                };
                builder.block(
                    building.front_position(offset),
                    FIRST_WINDOW_HEIGHT + row as f32 * WINDOW_PERIOD.y,
                    building.size_on_front(WINDOW_SIZE.x),
                    WINDOW_SIZE.y,
                    window,
                );
            }
        }
    }
}

/// About one window out of six is lit, always the same ones
fn is_window_lit(building: u32, column: u32, row: u32) -> bool {
    let hash = (building * 73 + column * 31 + row * 17).wrapping_mul(2_654_435_761) >> 16;
    hash.is_multiple_of(6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::is_outside_arena;

    #[test]
    fn tall_scenery_is_outside_the_arena() {
        let lamps = LAMPS.iter().map(|(position, _)| *position);
        let cars = CARS.iter().map(|(position, _, _)| *position);
        let trees = TREES.iter().map(|(position, _)| *position);

        for position in lamps.chain(cars).chain(trees) {
            assert!(is_outside_arena(position), "{position} is inside");
        }
    }

    #[test]
    fn buildings_are_outside_the_arena_and_the_roads() {
        for building in BUILDINGS {
            let corner = building.center.abs() - building.size / 2.0;

            assert!(corner.x > ARENA_HALF_SIZE.x || corner.y > ARENA_HALF_SIZE.y);
            assert!(corner.x > VERTICAL_ROAD_HALF_WIDTH);
            assert!(corner.y > HORIZONTAL_ROAD_HALF_WIDTH);
        }
    }

    #[test]
    fn every_building_has_windows_that_fit_on_its_front() {
        for building in BUILDINGS {
            let (columns, rows) = building.window_grid();
            assert!(columns > 0 && rows > 0);

            let highest_window = FIRST_WINDOW_HEIGHT + rows as f32 * WINDOW_PERIOD.y;
            assert!(highest_window <= building.height);
        }
    }

    #[test]
    fn front_is_on_the_side_of_the_arena() {
        for building in BUILDINGS {
            assert!(building.front_position(0.0).length() < building.center.length());
        }
    }

    #[test]
    fn size_follows_the_direction() {
        assert_eq!(size_along(Vec2::X, 40.0, 3.0), Vec2::new(40.0, 3.0));
        assert_eq!(size_along(Vec2::NEG_Y, 40.0, 3.0), Vec2::new(3.0, 40.0));
    }

    #[test]
    fn fences_are_outside_the_arena() {
        let side = ArenaSide {
            outwards: Vec2::X,
            distance: ARENA_HALF_SIZE.x + FENCE_MARGIN,
            half_length: ARENA_HALF_SIZE.y,
            roadblock_half_width: HORIZONTAL_ROAD_HALF_WIDTH,
        };

        assert!(is_outside_arena(side.position(0.0)));
        assert_eq!(side.size(40.0, 3.0), Vec2::new(3.0, 40.0));
    }

    #[test]
    fn some_windows_are_lit_but_not_most() {
        let lit = (0..1000)
            .filter(|index| is_window_lit(index / 100, index / 10 % 10, index % 10))
            .count();

        assert!((50..400).contains(&lit), "{lit} lit out of 1000");
    }
}
