//! What closes the map: fences at the limit of the arena, roadblocks at the end of the roads and the
//! buildings behind them.
//!
//! The side of the camera only has low objects, so they never hide the fight.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::blueprint::{random, Blueprint, Pen};
use super::palette::*;
use super::park::{pine, tree};
use super::street::{barrier, STREET_HALF_SIZE};
use super::vehicle::{self, State};
use crate::game::ARENA_HALF_SIZE;

/// Space between the limit of the arena and the fence, wide enough for half a character
const FENCE_MARGIN: f32 = 26.0;
const FENCE_POST_PERIOD: f32 = 62.0;
const FENCE_HEIGHT: f32 = 44.0;

const WINDOW_PERIOD: Vec2 = Vec2::new(40.0, 52.0);
/// Height of the bottom of the first row of windows
const FIRST_WINDOW_HEIGHT: f32 = 62.0;

const WALLS: [Paint; 4] = [
    Paint::matte(0.34, 0.24, 0.24),
    Paint::matte(0.27, 0.29, 0.36),
    Paint::matte(0.35, 0.31, 0.27),
    Paint::matte(0.24, 0.29, 0.30),
];

pub fn draw(blueprint: &mut Blueprint) {
    let limit = ARENA_HALF_SIZE + FENCE_MARGIN;

    // Each side as if it was the one at the back, its middle being the end of a road
    for (angle, distance, half_length, road_half_width) in [
        (0.0, limit.y, limit.x, STREET_HALF_SIZE.x),
        (FRAC_PI_2, limit.x, limit.y, STREET_HALF_SIZE.y),
        (PI, limit.y, limit.x, STREET_HALF_SIZE.x),
        (-FRAC_PI_2, limit.x, limit.y, STREET_HALF_SIZE.y),
    ] {
        let mut side = blueprint.at(Vec2::ZERO, angle);
        for direction in [-1.0, 1.0] {
            let length = half_length - road_half_width;
            let center = Vec2::new(direction * (road_half_width + length / 2.0), distance);
            fence(&mut side.at(center, 0.0), length);
        }
        roadblock(&mut side.at(Vec2::new(0.0, distance), 0.0), road_half_width);
    }

    let mut pen = blueprint.at(Vec2::ZERO, 0.0);
    draw_buildings(&mut pen);
    draw_beyond(&mut pen);
}

fn fence(pen: &mut Pen, length: f32) {
    let count = (length / FENCE_POST_PERIOD).round() as u32;
    let step = length / count as f32;
    for index in 0..=count {
        let x = index as f32 * step - length / 2.0;
        pen.block(
            Vec2::new(x, 0.0),
            0.0,
            Vec2::splat(5.0),
            FENCE_HEIGHT,
            METAL,
        );
    }
    for bottom in [10.0, 36.0] {
        pen.block(Vec2::ZERO, bottom, Vec2::new(length, 2.5), 3.0, METAL);
    }
    for index in 0..(length / 15.5) as u32 {
        let x = (index as f32 + 0.5) * 15.5 - length / 2.0;
        pen.block(
            Vec2::new(x, 0.0),
            3.0,
            Vec2::new(2.0, 1.6),
            FENCE_HEIGHT - 5.0,
            METAL,
        );
    }
}

/// Concrete blocks and barriers across a road, with wrecks behind
fn roadblock(pen: &mut Pen, half_width: f32) {
    let count = 5;
    let step = 2.0 * half_width / count as f32;
    for index in 0..count {
        let x = (index as f32 + 0.5) * step - half_width;
        let mut block = pen.at(Vec2::new(x, 0.0), 0.05 * (index as f32 * 2.3).sin());
        let size = Vec2::new(step - 5.0, 24.0);
        block.block(Vec2::ZERO, 0.0, size, 9.0, CONCRETE);
        block.taper(
            Vec2::ZERO,
            9.0,
            size - 5.0,
            Vec2::new(size.x - 8.0, 10.0),
            21.0,
            CONCRETE,
        );
        let stripe = if index % 2 == 0 { ORANGE } else { WHITE };
        block.block(Vec2::ZERO, 30.0, Vec2::new(size.x - 9.0, 9.0), 1.5, stripe);
    }
    for side in [-1.0, 1.0] {
        barrier(
            &mut pen.at(Vec2::new(side * half_width * 0.5, 34.0), side * 0.12),
            104.0,
        );
    }
}

struct Building {
    center: Vec2,
    size: Vec2,
    height: f32,
    /// Where the side with the windows looks at, the one facing the arena
    angle: f32,
}

fn draw_buildings(pen: &mut Pen) {
    let mut buildings = Vec::new();
    // At the back, a continuous row on both sides of the road
    for side in [-1.0, 1.0] {
        let mut x = STREET_HALF_SIZE.x + 26.0;
        while x < 1900.0 {
            let seed = side * x;
            let width = 180.0 + 90.0 * random(seed, 1.0);
            let depth = 150.0 + 40.0 * random(seed, 2.0);
            buildings.push(Building {
                center: Vec2::new(side * (x + width / 2.0), 922.0 + depth / 2.0),
                size: Vec2::new(width, depth),
                height: 180.0 + 110.0 * random(seed, 3.0),
                angle: 0.0,
            });
            x += width + 16.0;
        }
    }
    // On the left and on the right, lower towards the camera
    for side in [-1.0, 1.0] {
        for direction in [-1.0, 1.0] {
            let mut y = STREET_HALF_SIZE.y + 30.0;
            while y < 780.0 {
                let seed = side * y + direction * 31.0;
                let width = 170.0 + 70.0 * random(seed, 4.0);
                let height = if direction > 0.0 { 150.0 } else { 96.0 };
                buildings.push(Building {
                    center: Vec2::new(side * 1572.0, direction * (y + width / 2.0)),
                    size: Vec2::new(width, 170.0),
                    height: height + 50.0 * random(seed, 5.0),
                    angle: -side * FRAC_PI_2,
                });
                y += width + 26.0;
            }
        }
    }

    for (index, building) in buildings.iter().enumerate() {
        draw_building(
            &mut pen.at(building.center, building.angle),
            building,
            WALLS[index % WALLS.len()],
        );
    }
}

/// A building along x, its windows on the side of -y
fn draw_building(pen: &mut Pen, building: &Building, wall: Paint) {
    let Building { size, height, .. } = *building;
    let front = -size.y / 2.0;
    pen.block(Vec2::ZERO, 0.0, size, height, wall);
    // Edge of the roof, chimneys and air conditioning
    pen.block(Vec2::ZERO, height, size + 8.0, 7.0, wall.shaded(1.25));
    pen.block(Vec2::ZERO, height + 7.0, size - 8.0, 0.6, METAL.shaded(1.2));
    let seed = building.center.x + building.center.y;
    for index in 0..3 {
        let position = Vec2::new(
            (random(seed, 10.0 + index as f32) - 0.5) * size.x * 0.7,
            (random(seed, 20.0 + index as f32) - 0.5) * size.y * 0.6,
        );
        let height = height + 7.0;
        match index {
            0 => pen.block(position, height, Vec2::splat(20.0), 30.0, BRICK),
            1 => {
                pen.block(
                    position,
                    height,
                    Vec2::new(36.0, 30.0),
                    18.0,
                    STEEL.shaded(0.8),
                );
                pen.drum(position, height + 18.0, (22.0, 22.0), 2.0, 8, METAL);
            }
            _ => pen.drum(position, height, (28.0, 28.0), 26.0, 8, DARK_WOOD),
        }
    }

    // Shops on the ground floor: a door, a window and an awning
    pen.block(
        Vec2::new(0.0, front - 1.0),
        0.0,
        Vec2::new(size.x - 8.0, 3.0),
        46.0,
        wall.shaded(0.7),
    );
    pen.block(
        Vec2::new(0.0, front - 2.0),
        47.0,
        Vec2::new(size.x, 6.0),
        5.0,
        wall.shaded(1.3),
    );
    let door = Vec2::new(-size.x * 0.28, front - 3.0);
    pen.block(door, 0.0, Vec2::new(26.0, 2.0), 40.0, DARK_WOOD);
    let is_lit = random(seed, 30.0) > 0.45;
    let shop = Vec2::new(size.x * 0.14, front - 3.0);
    let glass = if is_lit { WARM_WINDOW } else { GLASS };
    pen.block(shop, 9.0, Vec2::new(size.x * 0.46, 2.0), 27.0, glass);
    let awning = [RED, GREEN, BLUE][(random(seed, 31.0) * 2.99) as usize];
    pen.tilted(
        shop + Vec2::new(0.0, -10.0),
        38.0,
        Quat::from_rotation_x(0.45),
    )
    .block(Vec2::ZERO, 0.0, Vec2::new(size.x * 0.5, 24.0), 2.5, awning);

    // A few windows are still lit, the others are dark or closed with planks
    let columns = ((size.x - 14.0) / WINDOW_PERIOD.x) as u32;
    let rows = ((height - FIRST_WINDOW_HEIGHT) / WINDOW_PERIOD.y) as u32;
    for row in 0..rows {
        for column in 0..columns {
            let x = (column as f32 + 0.5 - columns as f32 / 2.0) * WINDOW_PERIOD.x;
            let bottom = FIRST_WINDOW_HEIGHT + row as f32 * WINDOW_PERIOD.y;
            let chance = random(seed + x, bottom);
            let paint = match chance {
                _ if chance < 0.16 => WARM_WINDOW,
                _ if chance < 0.20 => COLD_SCREEN.shaded(0.8),
                _ => GLASS,
            };
            let position = Vec2::new(x, front - 0.6);
            pen.block(
                position,
                bottom - 3.0,
                Vec2::new(25.0, 3.0),
                3.0,
                wall.shaded(1.3),
            );
            pen.block(position, bottom, Vec2::new(20.0, 2.0), 28.0, paint);
            if chance > 0.86 {
                for (height, lean) in [(6.0, 0.15), (18.0, -0.2)] {
                    pen.tilted(
                        position + Vec2::new(0.0, -1.6),
                        bottom + height,
                        Quat::from_rotation_y(lean),
                    )
                    .block(Vec2::ZERO, 0.0, Vec2::new(28.0, 1.5), 5.0, WOOD);
                }
            }
        }
    }
}

/// Between the fences and the fog
fn draw_beyond(pen: &mut Pen) {
    for (x, y, angle, paint, state) in [
        (-48.0, 990.0, 1.4, BLUE, State::Burnt),
        (60.0, 1010.0, -1.2, CREAM, State::Abandoned),
        (-1540.0, 40.0, 0.2, RED, State::Abandoned),
        (-1530.0, -58.0, -0.1, WHITE, State::Burnt),
        (1530.0, -40.0, 2.9, GREEN, State::Abandoned),
        (1550.0, 54.0, 0.2, BLUE, State::Burnt),
        (-52.0, -950.0, 1.2, RED, State::Abandoned),
    ] {
        vehicle::car(&mut pen.at(Vec2::new(x, y), angle), paint, state);
    }

    // Bushes on the side of the camera, trees in the corners
    for index in 0..34 {
        let x = -1600.0 + index as f32 * 97.0 + 30.0 * random(index as f32, 41.0);
        if x.abs() < STREET_HALF_SIZE.x + 30.0 {
            continue;
        }
        let width = 40.0 + 26.0 * random(index as f32, 42.0);
        let y = -930.0 - 26.0 * random(index as f32, 43.0);
        pen.boulder(
            Vec2::new(x, y),
            -4.0,
            Vec3::new(width, width * 0.8, width * 0.55),
            HEDGE,
        );
    }
    for (index, y) in [-800.0, -640.0, -430.0, -250.0, 260.0, 480.0, 700.0]
        .into_iter()
        .enumerate()
    {
        for side in [-1.0, 1.0] {
            let position = Vec2::new(side * (1458.0 + 12.0 * random(y, side)), y);
            let size = 0.62 + 0.16 * random(side, y);
            if (index % 2 == 0) == (side > 0.0) {
                pine(&mut pen.at(position, y), size);
            } else {
                tree(&mut pen.at(position, y), size);
            }
        }
    }
}
