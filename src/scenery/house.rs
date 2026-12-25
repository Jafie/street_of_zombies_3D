//! The destroyed house, at the top left: what the fire and the zombies left of a family home, in its
//! garden.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::blueprint::{random, Blueprint, LightKind, Pen};
use super::palette::*;
use super::park::{dead_tree, pine};
use super::street::{tuft, STREET_HALF_SIZE};
use super::vehicle::debris;
use crate::game::ARENA_HALF_SIZE;

/// Middle of the house
const HOUSE: Vec2 = Vec2::new(-770.0, 510.0);
/// Size of the house on the ground
const SIZE: Vec2 = Vec2::new(450.0, 290.0);
const WALL_THICKNESS: f32 = 13.0;
/// Length of the pieces of wall that broke at the same height
const PIECE_LENGTH: f32 = 25.0;
/// Walls lower than this do not stop the projectiles
const COVER_HEIGHT: f32 = 44.0;

pub fn draw(blueprint: &mut Blueprint) {
    draw_garden(&mut blueprint.at(Vec2::ZERO, 0.0));

    let mut house = blueprint.at(HOUSE, 0.0);
    draw_walls(&mut house);
    draw_rooms(&mut house);
    draw_ruins(&mut house);
}

/// A wall going along x from `start`, broken at a different height every few steps. Nothing is left
/// where the height is 0.
fn broken_wall(pen: &mut Pen, start: Vec2, angle: f32, heights: &[f32], paint: Paint) {
    let mut pen = pen.at(start, angle);

    for (index, height) in heights.iter().enumerate() {
        let x = (index as f32 + 0.5) * PIECE_LENGTH;
        if *height == 0.0 {
            // Some bricks are left at the foot of the wall
            for brick in 0..3 {
                let seed = start.x + index as f32 * 3.0 + brick as f32;
                let position = Vec2::new(
                    x + (random(seed, 1.0) - 0.5) * 24.0,
                    (random(seed, 2.0) - 0.5) * 34.0,
                );
                pen.at(position, seed)
                    .block(Vec2::ZERO, 0.0, Vec2::new(9.0, 5.0), 4.0, BRICK);
            }
            continue;
        }
        let size = Vec2::new(PIECE_LENGTH + 0.4, WALL_THICKNESS);
        pen.block(Vec2::new(x, 0.0), 0.0, size, *height, paint);
        // The bricks show where the plaster fell, and at the top
        pen.block(
            Vec2::new(x + 4.0, 0.0),
            *height,
            Vec2::new(PIECE_LENGTH * 0.55, WALL_THICKNESS - 2.0),
            5.0,
            BRICK,
        );
        if index % 3 == 1 {
            pen.block(
                Vec2::new(x, 0.0),
                4.0,
                Vec2::new(PIECE_LENGTH * 0.7, WALL_THICKNESS + 1.0),
                height * 0.4,
                BRICK,
            );
        }
    }

    // One obstacle for each part without a hole
    let mut index = 0;
    for part in heights
        .chunk_by(|a, b| (*a == 0.0) == (*b == 0.0) && (*a >= COVER_HEIGHT) == (*b >= COVER_HEIGHT))
    {
        let length = part.len() as f32 * PIECE_LENGTH;
        let center = Vec2::new(index as f32 * PIECE_LENGTH + length / 2.0, 0.0);
        let size = Vec2::new(length, WALL_THICKNESS);
        if part[0] >= COVER_HEIGHT {
            pen.solid(center, size);
        } else if part[0] > 0.0 {
            pen.low_solid(center, size);
        }
        index += part.len();
    }
}

fn draw_walls(pen: &mut Pen) {
    pen.stain(Vec2::new(6.0, -6.0), 0.5, SIZE * 1.42, EARTH.shaded(0.62));
    pen.block(Vec2::ZERO, 0.0, SIZE + 14.0, 1.4, CONCRETE.shaded(0.8));
    pen.floor(
        Vec2::new(-112.0, 0.0),
        1.8,
        Vec2::new(226.0, 290.0),
        PARQUET,
    );
    pen.floor(
        Vec2::new(113.0, 0.0),
        1.8,
        Vec2::new(224.0, 290.0),
        KITCHEN_TILES,
    );
    // Burnt parts of the floor
    pen.stain(Vec2::new(-20.0, 34.0), 2.2, Vec2::new(210.0, 150.0), ASH);
    pen.stain(Vec2::new(148.0, -104.0), 2.2, Vec2::new(130.0, 90.0), ASH);

    let half = SIZE / 2.0;
    let wall = PLASTER;
    // At the back, the highest one, with two windows
    broken_wall(
        pen,
        Vec2::new(-half.x, half.y),
        0.0,
        &[
            72.0, 78.0, 74.0, 30.0, 30.0, 70.0, 62.0, 48.0, 22.0, 0.0, 0.0, 0.0, 0.0, 0.0, 26.0,
            54.0, 30.0, 58.0,
        ],
        wall,
    );
    // On the left
    broken_wall(
        pen,
        Vec2::new(-half.x, -half.y),
        FRAC_PI_2,
        &[
            20.0, 34.0, 28.0, 0.0, 0.0, 0.0, 0.0, 30.0, 52.0, 66.0, 74.0, 72.0,
        ],
        wall,
    );
    // On the right
    broken_wall(
        pen,
        Vec2::new(half.x, -half.y),
        FRAC_PI_2,
        &[
            16.0, 0.0, 0.0, 0.0, 0.0, 18.0, 26.0, 40.0, 52.0, 48.0, 60.0, 56.0,
        ],
        wall,
    );
    // In front, low enough to see inside
    broken_wall(
        pen,
        Vec2::new(-half.x, -half.y),
        0.0,
        &[
            20.0, 26.0, 22.0, 14.0, 18.0, 12.0, 0.0, 0.0, 0.0, 0.0, 0.0, 14.0, 22.0, 18.0, 24.0,
            12.0, 0.0, 0.0,
        ],
        wall,
    );
    // Between the rooms
    broken_wall(
        pen,
        Vec2::new(0.0, half.y - 104.0),
        FRAC_PI_2,
        &[24.0, 40.0, 58.0, 66.0],
        CREAM,
    );
}

/// What the family left behind
fn draw_rooms(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Bed, along the back wall
    let mut bed = pen.at(at(-178.0, 92.0), 0.0);
    bed.low_solid(Vec2::ZERO, at(54.0, 82.0));
    bed.block(Vec2::ZERO, 0.0, at(54.0, 82.0), 11.0, DARK_WOOD);
    bed.block(at(0.0, -4.0), 11.0, at(50.0, 72.0), 8.0, WHITE);
    bed.block(at(0.0, -16.0), 19.0, at(52.0, 48.0), 2.0, BLUE);
    bed.block(at(0.0, 24.0), 19.0, at(36.0, 14.0), 5.0, CREAM);
    bed.block(at(0.0, 40.0), 0.0, at(54.0, 5.0), 32.0, DARK_WOOD);

    // Sofa in front of a television that still works
    let mut sofa = pen.at(at(-164.0, -62.0), 0.12);
    sofa.low_solid(Vec2::ZERO, at(80.0, 32.0));
    sofa.block(Vec2::ZERO, 3.0, at(80.0, 32.0), 13.0, RED.shaded(0.8));
    sofa.block(at(0.0, -13.0), 16.0, at(80.0, 9.0), 16.0, RED.shaded(0.8));
    for x in [-36.0, 36.0] {
        sofa.block(at(x, 0.0), 16.0, at(10.0, 32.0), 9.0, RED.shaded(0.7));
    }
    pen.floor(at(-140.0, -12.0), 2.5, at(116.0, 62.0), CREAM.shaded(0.7));
    let mut television = pen.at(at(-154.0, 22.0), -0.1);
    television.low_solid(Vec2::ZERO, at(50.0, 16.0));
    television.block(Vec2::ZERO, 0.0, at(50.0, 16.0), 14.0, DARK_WOOD);
    television.block(at(0.0, 2.0), 15.0, at(42.0, 4.0), 25.0, METAL);
    television.block(
        at(0.0, -0.4),
        17.0,
        at(38.0, 1.0),
        21.0,
        Paint {
            surface: Surface::Flicker,
            ..COLD_SCREEN
        },
    );

    // Kitchen along the back wall: cupboards, a sink and a fridge left open
    for (x, width) in [(150.0, 56.0), (199.0, 38.0)] {
        pen.low_solid(at(x, 124.0), at(width, 26.0));
        pen.block(at(x, 124.0), 0.0, at(width, 26.0), 27.0, CREAM);
        pen.block(at(x, 124.0), 27.0, at(width + 2.0, 28.0), 3.0, STONE);
    }
    pen.block(at(150.0, 124.0), 30.2, at(26.0, 16.0), 0.6, METAL);
    let mut fridge = pen.at(at(203.0, 93.0), -FRAC_PI_2);
    fridge.solid(Vec2::ZERO, at(32.0, 28.0));
    fridge.block(Vec2::ZERO, 0.0, at(32.0, 28.0), 64.0, WHITE);
    fridge.block(
        at(0.0, -14.4),
        6.0,
        at(26.0, 1.0),
        54.0,
        COLD_SCREEN.shaded(0.8),
    );
    fridge
        .at(at(-16.0, -14.0), 1.0)
        .block(at(-14.0, 0.0), 4.0, at(28.0, 4.0), 58.0, WHITE);

    // Table, with its chairs knocked over
    let mut table = pen.at(at(98.0, -44.0), 0.35);
    table.low_solid(Vec2::ZERO, at(62.0, 40.0));
    table.block(Vec2::ZERO, 24.0, at(62.0, 40.0), 3.5, WOOD);
    for (x, y) in [(-26.0, -15.0), (26.0, -15.0), (-26.0, 15.0), (26.0, 15.0)] {
        table.block(at(x, y), 0.0, at(4.0, 4.0), 24.0, WOOD);
    }
    for (x, y, angle) in [(52.0, -76.0, 0.4), (168.0, 12.0, 2.2)] {
        fallen_chair(&mut pen.at(at(x, y), angle));
    }

    // Shelves lying on their side, and their books
    let mut shelves = pen.at(at(-26.0, 100.0), FRAC_PI_2);
    shelves.low_solid(Vec2::ZERO, at(66.0, 24.0));
    shelves.block(Vec2::ZERO, 0.0, at(66.0, 24.0), 14.0, DARK_WOOD);
    for index in 0..7 {
        let position = at(
            -34.0 + index as f32 * 11.0,
            24.0 + 9.0 * random(index as f32, 4.0),
        );
        let paint = [RED, BLUE, GREEN, CREAM][index % 4];
        shelves
            .at(position, index as f32)
            .block(Vec2::ZERO, 2.0, at(9.0, 6.0), 2.5, paint);
    }
}

pub fn fallen_chair(pen: &mut Pen) {
    let mut pen = pen.tilted(Vec2::ZERO, 9.0, Quat::from_rotation_x(FRAC_PI_2));
    pen.block(Vec2::ZERO, 0.0, Vec2::new(18.0, 18.0), 3.0, WOOD);
    pen.block(Vec2::new(0.0, 8.0), 3.0, Vec2::new(18.0, 2.5), 20.0, WOOD);
    for x in [-7.0, 7.0] {
        for y in [-7.0, 7.0] {
            pen.block(Vec2::new(x, y), -16.0, Vec2::splat(2.5), 16.0, WOOD);
        }
    }
}

/// The roof, the chimney and the fire
fn draw_ruins(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // The chimney is still standing
    let chimney = at(-SIZE.x / 2.0 + 14.0, 26.0);
    pen.solid(chimney, at(44.0, 40.0));
    pen.block(chimney, 0.0, at(44.0, 40.0), 56.0, BRICK);
    pen.taper(chimney, 56.0, at(44.0, 40.0), at(30.0, 28.0), 12.0, BRICK);
    pen.block(chimney, 68.0, at(30.0, 28.0), 62.0, BRICK);
    pen.block(chimney, 130.0, at(36.0, 34.0), 6.0, STONE);
    pen.block(chimney + at(22.0, 0.0), 3.0, at(1.0, 24.0), 22.0, EMBERS);

    // A part of the roof slid between the rooms
    let mut roof = pen.at(at(66.0, 92.0), 0.25);
    roof.solid(Vec2::ZERO, at(96.0, 58.0));
    let mut roof = roof.tilted(Vec2::ZERO, 24.0, Quat::from_rotation_x(0.55));
    roof.block(Vec2::ZERO, 0.0, at(112.0, 84.0), 5.0, DARK_WOOD);
    for row in 0..5 {
        for column in 0..6 {
            // Some tiles are missing
            if (row * 5 + column * 3) % 7 == 2 {
                continue;
            }
            let position = at(-46.0 + column as f32 * 18.5, -33.0 + row as f32 * 16.5);
            let paint = BRICK.shaded(0.75 + 0.1 * (column % 3) as f32);
            roof.block(position, 5.0, at(17.0, 15.5), 3.0, paint);
        }
    }

    // Burnt beams
    for (from, to) in [
        (Vec3::new(-212.0, 138.0, 74.0), Vec3::new(-96.0, 20.0, 3.0)),
        (Vec3::new(-120.0, 140.0, 66.0), Vec3::new(-32.0, 24.0, 3.0)),
        (Vec3::new(20.0, 40.0, 3.0), Vec3::new(150.0, 66.0, 34.0)),
        (Vec3::new(222.0, 100.0, 52.0), Vec3::new(140.0, -40.0, 3.0)),
        (Vec3::new(-20.0, -130.0, 3.0), Vec3::new(70.0, -100.0, 6.0)),
    ] {
        pen.rod(from, to, 8.0, 4, CHARRED);
    }

    // Heaps of rubble
    for (x, y, width) in [
        (0.0, 148.0, 74.0),
        (236.0, -146.0, 60.0),
        (-60.0, -176.0, 52.0),
    ] {
        let position = at(x, y);
        pen.low_round_solid(position, width * 0.42);
        pen.boulder(
            position,
            -6.0,
            Vec3::new(width, width * 0.8, width * 0.5),
            STONE.shaded(0.8),
        );
        for index in 0..8 {
            let direction = Vec2::from_angle(index as f32 * 0.8 + x);
            let distance = width * (0.32 + 0.3 * random(x, index as f32));
            let paint = [BRICK, PLASTER, STONE, BRICK][index % 4];
            pen.boulder(
                position + direction * distance,
                -2.0,
                Vec3::new(17.0, 13.0, 15.0),
                paint,
            );
        }
    }

    // Nobody walks through the fire
    for (position, scale) in [(at(2.0, 20.0), 1.35), (at(152.0, -118.0), 0.8)] {
        pen.low_round_solid(position, 18.0 * scale);
        pen.fire(position, 3.0, scale);
    }
}

fn draw_garden(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    let left = -ARENA_HALF_SIZE.x;
    let (street_x, street_y) = (-STREET_HALF_SIZE.x - 14.0, STREET_HALF_SIZE.y + 14.0);

    pen.stain(at(-1130.0, 330.0), 0.3, at(330.0, 200.0), DRY_GRASS);
    pen.stain(at(-400.0, 700.0), 0.3, at(380.0, 250.0), DRY_GRASS);

    // Way from the street to the door
    for index in 0..7 {
        let position = at(
            HOUSE.x - 8.0 + 9.0 * (index as f32 * 1.9).sin(),
            176.0 + index as f32 * 27.0,
        );
        pen.stain(position, 1.0, at(44.0, 24.0), STONE.shaded(1.2));
    }
    // Driveway
    pen.floor(
        at(-410.0, 262.0),
        0.7,
        at(104.0, 230.0),
        CONCRETE_FLOOR.shaded(0.8),
    );

    // Fence along the street, open in front of the door and of the driveway, broken in some places
    for (from, to) in [
        (left, -1180.0),
        (-1070.0, -840.0),
        (-690.0, -590.0),
        (-330.0, -230.0),
    ] {
        picket_fence(pen, at(from, street_y), at(to, street_y));
    }
    for (from, to) in [(225.0, 380.0), (520.0, 700.0), (790.0, ARENA_HALF_SIZE.y)] {
        picket_fence(pen, at(street_x, from), at(street_x, to));
    }

    for (x, y, size) in [
        (-1120.0, 290.0, 1.1),
        (-560.0, 260.0, 1.0),
        (-330.0, 520.0, 1.15),
        (-460.0, 770.0, 0.9),
        (-1060.0, 760.0, 1.0),
    ] {
        dead_tree(&mut pen.at(at(x, y), x), size);
    }
    for (x, y, size) in [
        (-1330.0, 330.0, 1.1),
        (-1290.0, 610.0, 0.95),
        (-240.0, 780.0, 1.0),
    ] {
        pine(&mut pen.at(at(x, y), x), size);
    }

    garden_shed(&mut pen.at(at(-1190.0, 740.0), 0.12));
    well(&mut pen.at(at(-1200.0, 470.0), 0.0));

    // Dog house
    let mut dog_house = pen.at(at(-420.0, 560.0), -0.3);
    dog_house.low_solid(Vec2::ZERO, at(44.0, 40.0));
    dog_house.block(Vec2::ZERO, 0.0, at(38.0, 36.0), 22.0, WOOD);
    dog_house.block(at(0.0, -18.2), 0.0, at(16.0, 1.0), 16.0, RUBBER);
    dog_house.taper(Vec2::ZERO, 22.0, at(48.0, 46.0), at(0.0, 46.0), 15.0, RED);

    // Washing line, the sheets still on it
    let mut line = pen.at(at(-330.0, 660.0), 0.15);
    for x in [-70.0, 70.0] {
        line.low_round_solid(at(x, 0.0), 5.0);
        line.rod(
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(x, 0.0, 62.0),
            4.0,
            5,
            WOOD,
        );
        line.rod(
            Vec3::new(x, -14.0, 60.0),
            Vec3::new(x, 14.0, 60.0),
            3.0,
            4,
            WOOD,
        );
    }
    line.rod(
        Vec3::new(-70.0, 0.0, 60.0),
        Vec3::new(70.0, 0.0, 60.0),
        1.2,
        4,
        WHITE,
    );
    for (x, width, height, paint) in [
        (-38.0, 34.0, 34.0, WHITE),
        (0.0, 22.0, 24.0, RED),
        (36.0, 30.0, 30.0, CREAM),
    ] {
        line.block(at(x, 0.0), 60.0 - height, at(width, 1.6), height, paint);
    }

    // A tricycle, a mailbox
    let mut mailbox = pen.at(at(-855.0, street_y + 4.0), 0.0);
    mailbox.low_round_solid(Vec2::ZERO, 6.0);
    mailbox.block(Vec2::ZERO, 0.0, Vec2::splat(4.0), 26.0, WOOD);
    mailbox.block(Vec2::ZERO, 26.0, at(12.0, 20.0), 11.0, RED);

    debris(&mut pen.at(HOUSE, 0.0), 300.0, BRICK);
    debris(&mut pen.at(HOUSE, 1.1), 270.0, CHARRED.shaded(1.8));

    for index in 0..90 {
        let position = at(
            left + random(index as f32, 15.0) * 1210.0,
            STREET_HALF_SIZE.y + 30.0 + random(index as f32, 16.0) * 660.0,
        );
        let from_house = (position - HOUSE).abs();
        if from_house.x < 260.0 && from_house.y < 180.0 || (position.x + 410.0).abs() < 60.0 {
            continue;
        }
        if index % 7 == 0 {
            pen.boulder(position, -2.0, Vec3::new(15.0, 12.0, 10.0), STONE);
        } else {
            tuft(pen, position);
        }
    }
    pen.light(LightKind::Lantern, at(-1190.0, 690.0), 58.0);
}

fn picket_fence(pen: &mut Pen, from: Vec2, to: Vec2) {
    let along = to - from;
    let length = along.length();
    let mut pen = pen.at((from + to) / 2.0, along.to_angle());
    pen.low_solid(Vec2::ZERO, Vec2::new(length, 7.0));

    let paint = WHITE.shaded(0.85);
    for bottom in [8.0, 19.0] {
        pen.block(
            Vec2::new(0.0, 1.5),
            bottom,
            Vec2::new(length, 2.0),
            3.5,
            paint,
        );
    }
    let count = (length / 13.0) as u32;
    for index in 0..count {
        let x = (index as f32 + 0.5) * length / count as f32 - length / 2.0;
        let chance = random(from.x + index as f32, from.y);
        // Some pickets are missing, others hang
        if chance < 0.12 {
            continue;
        }
        let lean = if chance > 0.88 { 0.35 } else { 0.0 };
        let mut picket = pen.tilted(Vec2::new(x, -1.0), 0.0, Quat::from_rotation_y(lean));
        picket.block(Vec2::ZERO, 0.5, Vec2::new(7.0, 2.2), 25.0, paint);
        picket.taper(
            Vec2::ZERO,
            25.5,
            Vec2::new(7.0, 2.2),
            Vec2::new(0.0, 2.2),
            5.0,
            paint,
        );
    }
}

/// The only building of the garden that is still whole
fn garden_shed(pen: &mut Pen) {
    let size = Vec2::new(110.0, 84.0);
    pen.solid(Vec2::ZERO, size);
    pen.block(Vec2::ZERO, 0.0, size, 54.0, WOOD);
    for index in 0..9 {
        let x = -48.0 + index as f32 * 12.0;
        pen.block(
            Vec2::new(x, 0.0),
            0.0,
            Vec2::new(1.6, size.y + 1.0),
            54.0,
            DARK_WOOD,
        );
    }
    pen.taper(
        Vec2::ZERO,
        54.0,
        size + 16.0,
        Vec2::new(size.x + 16.0, 0.0),
        30.0,
        METAL.shaded(1.4),
    );
    pen.block(
        Vec2::new(-20.0, -size.y / 2.0),
        0.0,
        Vec2::new(30.0, 2.0),
        44.0,
        DARK_WOOD,
    );
    pen.block(
        Vec2::new(24.0, -size.y / 2.0),
        20.0,
        Vec2::new(26.0, 2.0),
        20.0,
        WARM_WINDOW,
    );
    // Tools against the wall
    pen.rod(
        Vec3::new(48.0, -48.0, 0.0),
        Vec3::new(44.0, -42.0, 46.0),
        2.4,
        4,
        WOOD,
    );
    pen.rod(
        Vec3::new(58.0, -30.0, 0.0),
        Vec3::new(56.0, -20.0, 42.0),
        2.4,
        4,
        WOOD,
    );
}

fn well(pen: &mut Pen) {
    pen.low_round_solid(Vec2::ZERO, 30.0);
    pen.drum(Vec2::ZERO, 0.0, (62.0, 58.0), 22.0, 10, STONE);
    pen.drum(Vec2::ZERO, 22.0, (44.0, 44.0), 0.5, 10, RUBBER);
    for x in [-26.0, 26.0] {
        pen.block(Vec2::new(x, 0.0), 0.0, Vec2::splat(5.0), 62.0, WOOD);
    }
    pen.rod(
        Vec3::new(-26.0, 0.0, 48.0),
        Vec3::new(26.0, 0.0, 48.0),
        6.0,
        6,
        DARK_WOOD,
    );
    pen.rod(
        Vec3::new(4.0, 0.0, 48.0),
        Vec3::new(4.0, 0.0, 30.0),
        1.4,
        4,
        CREAM,
    );
    pen.drum(Vec2::new(4.0, 0.0), 22.0, (9.0, 12.0), 10.0, 7, METAL);
    pen.taper(
        Vec2::ZERO,
        62.0,
        Vec2::new(74.0, 56.0),
        Vec2::new(74.0, 0.0),
        20.0,
        BRICK.shaded(0.8),
    );
    pen.at(Vec2::new(38.0, -26.0), PI / 5.0).block(
        Vec2::ZERO,
        0.0,
        Vec2::new(18.0, 12.0),
        9.0,
        STONE,
    );
}
