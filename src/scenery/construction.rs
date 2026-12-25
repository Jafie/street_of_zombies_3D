//! The area under construction, at the top right: a building that will never be finished, its crane
//! and its machines.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::blueprint::{random, Blueprint, LightKind, Pen};
use super::palette::*;
use super::street::{barrier, traffic_cone, tuft, STREET_HALF_SIZE};
use super::vehicle::wheel;
use crate::game::ARENA_HALF_SIZE;

/// Middle of the unfinished building
const BUILDING: Vec2 = Vec2::new(765.0, 508.0);
const BUILDING_SIZE: Vec2 = Vec2::new(490.0, 390.0);
const COLUMN_HEIGHT: f32 = 84.0;

pub fn draw(blueprint: &mut Blueprint) {
    let mut pen = blueprint.at(Vec2::ZERO, 0.0);
    draw_site(&mut pen);
    draw_building(&mut pen.at(BUILDING, 0.0));
    draw_machines(&mut pen);
    draw_supplies(&mut pen);
}

/// The earth, the tracks of the trucks and the fence around
fn draw_site(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    let (right, top) = (ARENA_HALF_SIZE.x, ARENA_HALF_SIZE.y);
    let (left, bottom) = (STREET_HALF_SIZE.x, STREET_HALF_SIZE.y);
    let size = at(right - left + 40.0, top - bottom + 40.0);
    pen.floor(at(left, bottom) + size / 2.0, 0.3, size, EARTH);

    for (x, y, width, depth) in [
        (330.0, 300.0, 210.0, 130.0),
        (1180.0, 470.0, 290.0, 190.0),
        (420.0, 760.0, 250.0, 120.0),
        (1010.0, 230.0, 240.0, 80.0),
    ] {
        pen.stain(at(x, y), 0.6, at(width, depth), EARTH.shaded(0.84));
    }
    for (x, y, width) in [
        (300.0, 470.0, 90.0),
        (1110.0, 300.0, 120.0),
        (590.0, 262.0, 80.0),
    ] {
        pen.stain(at(x, y), 0.8, at(width, width * 0.55), WATER.shaded(1.3));
    }
    // Tracks from the gate to the digger and to the truck
    for (x, y, angle, length) in [
        (460.0, 390.0, 1.72, 440.0),
        (1100.0, 262.0, 0.62, 330.0),
        (290.0, 520.0, 0.5, 260.0),
    ] {
        let mut tracks = pen.at(at(x, y), angle);
        for side in [-17.0, 17.0] {
            tracks.floor(at(0.0, side), 1.0, at(length, 11.0), EARTH.shaded(0.58));
        }
    }

    // Barriers around, open for the trucks and for the workers
    let (fence_x, fence_y) = (left + 16.0, bottom + 16.0);
    for (from, to) in [(fence_x + 70.0, 400.0), (560.0, 960.0), (1110.0, right)] {
        site_fence(pen, at(from, fence_y), at(to, fence_y));
    }
    for (from, to) in [(fence_y + 70.0, 400.0), (550.0, top)] {
        site_fence(pen, at(fence_x, from), at(fence_x, to));
    }
    barrier(&mut pen.at(at(1012.0, 190.0), 0.5), 62.0);
    for (x, y) in [
        (424.0, 180.0),
        (536.0, 192.0),
        (182.0, 430.0),
        (198.0, 520.0),
        (1088.0, 196.0),
    ] {
        traffic_cone(pen, at(x, y));
    }

    // The sign at the entrance shows the building that was planned
    let mut sign = pen.at(at(330.0, 196.0), 0.0);
    sign.low_solid(Vec2::ZERO, at(104.0, 8.0));
    for x in [-44.0, 44.0] {
        sign.block(at(x, 2.0), 0.0, at(5.0, 5.0), 78.0, WOOD);
    }
    sign.block(at(0.0, -2.0), 28.0, at(108.0, 3.0), 50.0, WHITE);
    sign.block(at(0.0, -3.8), 66.0, at(108.0, 1.0), 12.0, ORANGE);
    for (x, height) in [(-34.0, 18.0), (-20.0, 28.0), (-6.0, 22.0)] {
        sign.block(at(x, -3.8), 32.0, at(12.0, 1.0), height, BLUE);
    }
    for bottom in [36.0, 44.0, 52.0] {
        sign.block(at(28.0, -3.8), bottom, at(40.0, 1.0), 3.0, METAL);
    }

    for index in 0..60 {
        let position = at(
            left + 30.0 + random(index as f32, 25.0) * (right - left - 40.0),
            bottom + 30.0 + random(index as f32, 26.0) * (top - bottom - 40.0),
        );
        let from_building = (position - BUILDING).abs();
        if from_building.x < BUILDING_SIZE.x / 2.0 + 20.0
            && from_building.y < BUILDING_SIZE.y / 2.0 + 20.0
        {
            continue;
        }
        if index % 5 == 0 {
            tuft(pen, position);
        } else {
            let width = 8.0 + 9.0 * random(index as f32, 27.0);
            pen.boulder(
                position,
                -2.0,
                Vec3::new(width, width * 0.8, width * 0.7),
                EARTH.as_plain(),
            );
        }
    }
}

/// Orange nets between posts, with a warning light from time to time
fn site_fence(pen: &mut Pen, from: Vec2, to: Vec2) {
    let along = to - from;
    let length = along.length();
    let mut pen = pen.at((from + to) / 2.0, along.to_angle());
    pen.low_solid(Vec2::ZERO, Vec2::new(length, 8.0));

    let count = (length / 62.0).round().max(1.0) as u32;
    let step = length / count as f32;
    for index in 0..=count {
        let x = index as f32 * step - length / 2.0;
        pen.block(Vec2::new(x, 0.0), 0.0, Vec2::splat(4.0), 36.0, METAL);
        pen.block(Vec2::new(x, 0.0), 0.0, Vec2::new(12.0, 20.0), 5.0, CONCRETE);
        if index % 3 == 0 {
            pen.drum(Vec2::new(x, 0.0), 36.0, (7.0, 5.0), 7.0, 6, WARNING_LIGHT);
        }
        if index == count {
            continue;
        }
        let center = Vec2::new(x + step / 2.0, 0.0);
        for (bottom, height, paint) in [
            (9.0, 7.0, ORANGE),
            (18.0, 5.0, WHITE.shaded(0.9)),
            (25.0, 7.0, ORANGE),
        ] {
            pen.block(center, bottom, Vec2::new(step - 3.0, 2.0), height, paint);
        }
    }
}

fn draw_building(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    pen.block(Vec2::ZERO, 0.0, BUILDING_SIZE + 10.0, 1.6, CONCRETE);
    pen.floor(Vec2::ZERO, 2.0, BUILDING_SIZE, CONCRETE_FLOOR);

    // Columns, with the iron still sticking out. The first ones are the only ones finished.
    for (column, x) in [-205.0, -70.0, 70.0, 205.0].into_iter().enumerate() {
        for (row, y) in [-150.0, 0.0, 150.0].into_iter().enumerate() {
            let position = at(x, y);
            let height = match (column, row) {
                (3, 0) => 30.0,
                (2, 0) => 52.0,
                (_, 0) => 66.0,
                _ => COLUMN_HEIGHT,
            };
            if height > 44.0 {
                pen.solid(position, Vec2::splat(24.0));
            } else {
                pen.low_solid(position, Vec2::splat(24.0));
            }
            pen.block(position, 0.0, Vec2::splat(24.0), height, CONCRETE);
            for (x, y) in [(-7.0, -7.0), (7.0, -7.0), (-7.0, 7.0), (7.0, 7.0)] {
                let foot = (position + at(x, y)).extend(height);
                let lean = random(position.x + x, position.y + y) * 6.0 - 3.0;
                pen.rod(foot, foot + Vec3::new(lean, 0.0, 19.0), 2.0, 4, RUST);
            }
        }
    }

    // Beams and a first piece of the next floor, at the back only: nothing hides the fight
    pen.block(
        at(0.0, 150.0),
        COLUMN_HEIGHT,
        at(434.0, 20.0),
        14.0,
        CONCRETE,
    );
    pen.block(
        at(-137.0, 122.0),
        COLUMN_HEIGHT + 14.0,
        at(170.0, 90.0),
        7.0,
        CONCRETE.shaded(0.9),
    );
    pen.rod(
        Vec3::new(70.0, 150.0, COLUMN_HEIGHT + 4.0),
        Vec3::new(70.0, 0.0, COLUMN_HEIGHT + 4.0),
        12.0,
        4,
        RED.shaded(0.8),
    );

    // The back wall, one row of blocks after the other
    for row in 0..6 {
        let length = 262.0 - row as f32 * 36.0;
        for index in 0..(length / 30.0) as u32 {
            let shift = if row % 2 == 0 { 0.0 } else { 14.0 };
            let x = -234.0 + shift + index as f32 * 29.5;
            pen.block(
                at(x + 14.0, 186.0),
                2.0 + row as f32 * 11.0,
                at(28.5, 13.0),
                10.3,
                STONE.shaded(1.25),
            );
        }
    }
    pen.solid(at(-112.0, 186.0), at(246.0, 14.0));
    // A brick wall on the right
    for row in 0..4 {
        for index in 0..(8 - row * 2) {
            let y = 170.0 - index as f32 * 21.0 - if row % 2 == 0 { 0.0 } else { 9.0 };
            pen.block(
                at(238.0, y),
                2.0 + row as f32 * 9.0,
                at(12.0, 20.0),
                8.4,
                BRICK,
            );
        }
    }
    pen.low_solid(at(238.0, 98.0), at(14.0, 164.0));

    // Stairs that go nowhere
    pen.low_solid(at(-160.0, 66.0), at(110.0, 44.0));
    for step in 0..7 {
        let x = -108.0 - step as f32 * 15.5;
        let height = 9.0 + step as f32 * 9.5;
        pen.block(
            at(x, 66.0),
            2.0,
            at(15.5, 44.0),
            height,
            CONCRETE.shaded(0.92),
        );
    }

    // Formwork waiting for its concrete, with a grid of iron
    pen.low_solid(at(136.0, -76.0), at(118.0, 82.0));
    for side in [-1.0, 1.0] {
        pen.block(
            at(136.0, -76.0 + side * 41.0),
            2.0,
            at(118.0, 4.0),
            15.0,
            WOOD,
        );
        pen.block(
            at(136.0 + side * 59.0, -76.0),
            2.0,
            at(4.0, 86.0),
            15.0,
            WOOD,
        );
    }
    for index in 0..7 {
        let offset = index as f32 - 3.0;
        let x = 136.0 + offset * 16.0;
        pen.rod(
            Vec3::new(x, -114.0, 10.0),
            Vec3::new(x, -38.0, 10.0),
            2.0,
            4,
            RUST,
        );
        let y = -76.0 + offset * 11.0;
        pen.rod(
            Vec3::new(80.0, y, 12.0),
            Vec3::new(192.0, y, 12.0),
            2.0,
            4,
            RUST,
        );
    }

    scaffolding(&mut pen.at(at(70.0, 214.0), 0.0));
}

/// Against the back wall
fn scaffolding(pen: &mut Pen) {
    let (columns, step, depth) = (4, 52.0, 28.0);
    let length = (columns - 1) as f32 * step;
    pen.low_solid(Vec2::ZERO, Vec2::new(length, depth));

    for index in 0..columns {
        let x = index as f32 * step - length / 2.0;
        for y in [-depth / 2.0, depth / 2.0] {
            pen.rod(Vec3::new(x, y, 0.0), Vec3::new(x, y, 132.0), 3.2, 5, YELLOW);
        }
        if index + 1 < columns {
            let brace = if index % 2 == 0 { 1.0 } else { -1.0 };
            let middle = x + step / 2.0;
            for bottom in [0.0, 52.0] {
                pen.rod(
                    Vec3::new(middle - brace * step / 2.0, depth / 2.0, bottom),
                    Vec3::new(middle + brace * step / 2.0, depth / 2.0, bottom + 52.0),
                    2.0,
                    4,
                    STEEL,
                );
            }
        }
    }
    for height in [50.0, 102.0] {
        pen.block(
            Vec2::ZERO,
            height,
            Vec2::new(length + 10.0, depth),
            3.0,
            WOOD,
        );
        for y in [-depth / 2.0, depth / 2.0] {
            let end = Vec3::new(length / 2.0, y, height + 22.0);
            pen.rod(end.with_x(-end.x), end, 2.4, 4, YELLOW);
        }
    }
}

fn draw_machines(pen: &mut Pen) {
    excavator(&mut pen.at(Vec2::new(396.0, 606.0), -0.55));
    dump_truck(&mut pen.at(Vec2::new(1245.0, 345.0), 0.5));
    crane(&mut pen.at(Vec2::new(1165.0, 655.0), 0.0));
    floodlight(&mut pen.at(Vec2::new(600.0, 286.0), 0.9));
    floodlight(&mut pen.at(Vec2::new(1088.0, 545.0), 2.7));
}

fn excavator(pen: &mut Pen) {
    pen.solid(Vec2::ZERO, Vec2::new(112.0, 84.0));
    pen.low_solid(Vec2::new(140.0, -10.0), Vec2::new(52.0, 40.0));

    for y in [-30.0, 30.0] {
        pen.block(Vec2::new(0.0, y), 5.0, Vec2::new(112.0, 22.0), 13.0, RUBBER);
        for x in [-52.0, 52.0] {
            pen.rod(
                Vec3::new(x, y - 11.0, 11.0),
                Vec3::new(x, y + 11.0, 11.0),
                22.0,
                8,
                RUBBER,
            );
        }
        for index in 0..8 {
            let x = -49.0 + index as f32 * 14.0;
            pen.block(Vec2::new(x, y), 18.0, Vec2::new(7.0, 23.0), 2.0, METAL);
        }
    }
    pen.drum(Vec2::ZERO, 16.0, (52.0, 52.0), 10.0, 10, METAL);

    // The cabin turned a little towards its last hole
    let mut top = pen.at(Vec2::ZERO, -0.12);
    top.block(
        Vec2::new(-8.0, 0.0),
        26.0,
        Vec2::new(92.0, 60.0),
        20.0,
        YELLOW,
    );
    top.taper(
        Vec2::new(-32.0, 0.0),
        46.0,
        Vec2::new(42.0, 58.0),
        Vec2::new(32.0, 50.0),
        14.0,
        YELLOW.shaded(0.85),
    );
    top.block(
        Vec2::new(12.0, 16.0),
        46.0,
        Vec2::new(40.0, 26.0),
        28.0,
        GLASS,
    );
    top.block(
        Vec2::new(12.0, 16.0),
        74.0,
        Vec2::new(44.0, 30.0),
        4.0,
        YELLOW,
    );
    for (x, y) in [(-8.0, 3.0), (32.0, 3.0), (-8.0, 29.0), (32.0, 29.0)] {
        top.block(Vec2::new(x, y), 46.0, Vec2::splat(4.0), 28.0, YELLOW);
    }
    top.rod(
        Vec3::new(-40.0, -18.0, 58.0),
        Vec3::new(-40.0, -18.0, 76.0),
        6.0,
        6,
        METAL,
    );
    top.drum(
        Vec2::new(12.0, 16.0),
        78.0,
        (8.0, 6.0),
        6.0,
        6,
        WARNING_LIGHT,
    );

    // Arm
    let points = [
        Vec3::new(28.0, -10.0, 40.0),
        Vec3::new(84.0, -10.0, 112.0),
        Vec3::new(142.0, -10.0, 92.0),
        Vec3::new(150.0, -10.0, 28.0),
    ];
    for (index, pair) in points.windows(2).enumerate() {
        top.rod(pair[0], pair[1], 15.0 - index as f32 * 2.5, 4, YELLOW);
    }
    top.rod(
        Vec3::new(38.0, -10.0, 34.0),
        Vec3::new(72.0, -10.0, 84.0),
        5.0,
        6,
        STEEL,
    );
    top.rod(
        Vec3::new(92.0, -10.0, 122.0),
        Vec3::new(134.0, -10.0, 106.0),
        5.0,
        6,
        STEEL,
    );
    let mut bucket = top.tilted(Vec2::new(146.0, -10.0), 4.0, Quat::from_rotation_y(0.35));
    bucket.taper(
        Vec2::ZERO,
        0.0,
        Vec2::new(18.0, 32.0),
        Vec2::new(36.0, 38.0),
        26.0,
        METAL.shaded(1.4),
    );
    for y in [-14.0, -5.0, 5.0, 14.0] {
        bucket.block(Vec2::new(-11.0, y), -4.0, Vec2::new(5.0, 4.0), 9.0, STEEL);
    }
    pen.stain(
        Vec2::new(150.0, -26.0),
        1.2,
        Vec2::new(110.0, 88.0),
        EARTH.shaded(0.5),
    );
}

fn dump_truck(pen: &mut Pen) {
    pen.solid(Vec2::ZERO, Vec2::new(178.0, 66.0));
    pen.block(Vec2::ZERO, 16.0, Vec2::new(180.0, 34.0), 9.0, METAL);
    for x in [-62.0, -30.0, 60.0] {
        for y in [-26.0, 26.0] {
            wheel(pen, Vec2::new(x, y), 31.0, false);
        }
    }
    // Cabin
    pen.block(
        Vec2::new(64.0, 0.0),
        22.0,
        Vec2::new(48.0, 62.0),
        24.0,
        ORANGE,
    );
    pen.taper(
        Vec2::new(62.0, 0.0),
        46.0,
        Vec2::new(44.0, 60.0),
        Vec2::new(36.0, 54.0),
        22.0,
        GLASS,
    );
    pen.block(
        Vec2::new(60.0, 0.0),
        68.0,
        Vec2::new(40.0, 58.0),
        5.0,
        ORANGE,
    );
    pen.block(
        Vec2::new(60.0, 0.0),
        73.0,
        Vec2::new(8.0, 30.0),
        5.0,
        WARNING_LIGHT,
    );
    for y in [-22.0, 22.0] {
        pen.block(
            Vec2::new(88.5, y),
            27.0,
            Vec2::new(2.0, 12.0),
            8.0,
            HEADLIGHT,
        );
    }
    // Tipping body full of earth
    let steel = YELLOW.shaded(0.9);
    pen.block(
        Vec2::new(-28.0, 0.0),
        26.0,
        Vec2::new(122.0, 64.0),
        5.0,
        steel,
    );
    for y in [-30.0, 30.0] {
        pen.block(
            Vec2::new(-28.0, y),
            31.0,
            Vec2::new(122.0, 4.0),
            30.0,
            steel,
        );
        for x in [-74.0, -44.0, -14.0, 16.0] {
            pen.block(
                Vec2::new(x, y * 1.08),
                31.0,
                Vec2::new(5.0, 3.0),
                29.0,
                steel.shaded(0.8),
            );
        }
    }
    pen.block(
        Vec2::new(31.0, 0.0),
        31.0,
        Vec2::new(4.0, 64.0),
        38.0,
        steel,
    );
    pen.block(
        Vec2::new(-87.0, 0.0),
        31.0,
        Vec2::new(4.0, 64.0),
        24.0,
        steel,
    );
    pen.boulder(
        Vec2::new(-28.0, 0.0),
        26.0,
        Vec3::new(122.0, 60.0, 52.0),
        EARTH.as_plain(),
    );
}

/// Its mast goes out of the screen: only its foot is ever seen, and the load it still holds
fn crane(pen: &mut Pen) {
    pen.solid(Vec2::ZERO, Vec2::splat(74.0));
    pen.block(Vec2::ZERO, 0.0, Vec2::splat(78.0), 14.0, CONCRETE);
    for (x, y) in [(-26.0, -26.0), (26.0, -26.0), (-26.0, 26.0), (26.0, 26.0)] {
        pen.block(Vec2::new(x, y), 14.0, Vec2::splat(18.0), 16.0, STONE);
    }

    let (half, step, floors) = (14.0, 34.0, 8);
    let height = 14.0 + step * floors as f32;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y)| Vec3::new(x * half, y * half, 0.0));
    for corner in corners {
        pen.rod(corner.with_z(14.0), corner.with_z(height), 5.0, 4, YELLOW);
    }
    for floor in 0..floors {
        let bottom = 14.0 + floor as f32 * step;
        for index in 0..4 {
            let (corner, next) = (corners[index], corners[(index + 1) % 4]);
            pen.rod(
                corner.with_z(bottom + step),
                next.with_z(bottom + step),
                2.6,
                4,
                YELLOW,
            );
            let (from, to) = if floor % 2 == 0 {
                (corner, next)
            } else {
                (next, corner)
            };
            pen.rod(
                from.with_z(bottom),
                to.with_z(bottom + step),
                2.6,
                4,
                YELLOW,
            );
        }
    }

    // The load stopped halfway: a bundle of beams
    let load = Vec2::new(-116.0, 44.0);
    for x in [-24.0, 24.0] {
        pen.rod(
            (load + Vec2::X * x).extend(74.0),
            load.extend(118.0),
            1.4,
            4,
            METAL,
        );
    }
    pen.rod(load.extend(118.0), load.extend(height), 1.8, 4, METAL);
    for (y, bottom) in [(-7.0, 60.0), (3.0, 60.0), (-2.0, 68.0)] {
        pen.block(
            load + Vec2::Y * y,
            bottom,
            Vec2::new(116.0, 8.0),
            7.0,
            RED.shaded(0.8),
        );
    }
}

/// A light on a tripod, turned towards x
fn floodlight(pen: &mut Pen) {
    pen.low_round_solid(Vec2::ZERO, 9.0);
    for index in 0..3 {
        let foot = Vec2::from_angle(index as f32 * 2.0 * PI / 3.0 + 0.5) * 17.0;
        pen.rod(foot.extend(0.0), Vec3::new(0.0, 0.0, 44.0), 3.0, 4, METAL);
    }
    pen.rod(
        Vec3::new(0.0, 0.0, 40.0),
        Vec3::new(0.0, 0.0, 122.0),
        4.0,
        6,
        YELLOW,
    );
    pen.block(Vec2::ZERO, 120.0, Vec2::new(5.0, 58.0), 4.0, METAL);
    let light = Paint {
        green: 0.88,
        blue: 0.72,
        ..LAMP_LIGHT
    };
    for y in [-18.0, 18.0] {
        let mut head = pen.tilted(Vec2::new(4.0, y), 124.0, Quat::from_rotation_y(0.7));
        head.block(Vec2::ZERO, 0.0, Vec2::new(10.0, 30.0), 20.0, METAL);
        head.block(Vec2::new(5.4, 0.0), 2.0, Vec2::new(1.0, 26.0), 16.0, light);
    }
    pen.light(LightKind::Floodlight, Vec2::new(12.0, 0.0), 132.0);
}

fn draw_supplies(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Heaps of sand and gravel
    for (x, y, width, height, paint) in [
        (300.0, 372.0, 128.0, 66.0, SAND),
        (236.0, 808.0, 130.0, 70.0, GRAVEL),
        (1064.0, 816.0, 110.0, 54.0, EARTH),
    ] {
        pen.low_round_solid(at(x, y), width * 0.42);
        let size = Vec3::new(width, width * 0.86, height);
        pen.boulder(at(x, y), -height * 0.36, size, paint.as_plain());
        pen.stain(at(x, y), 1.0, at(width * 1.35, width * 1.15), paint);
    }

    // Concrete pipes
    let mut pipes = pen.at(at(444.0, 822.0), 0.04);
    pipes.solid(Vec2::ZERO, at(128.0, 74.0));
    for (y, bottom) in [(-24.0, 18.0), (12.0, 18.0), (-6.0, 49.0)] {
        for (diameter, reach, paint) in [(36.0, 60.0, CONCRETE), (26.0, 60.6, RUBBER)] {
            pipes.rod(
                Vec3::new(-reach, y, bottom),
                Vec3::new(reach, y, bottom),
                diameter,
                10,
                paint,
            );
        }
    }

    // Pallets of bricks, planks, bags of cement
    for (x, y, angle) in [
        (1068.0, 292.0, 0.2),
        (690.0, 262.0, -0.1),
        (930.0, 832.0, 0.1),
    ] {
        let mut pallet = pen.at(at(x, y), angle);
        pallet.low_solid(Vec2::ZERO, at(54.0, 42.0));
        pallet.block(Vec2::ZERO, 0.0, at(54.0, 42.0), 5.0, WOOD);
        for row in 0..4 {
            for column in 0..4 {
                if row == 3 && column > 1 {
                    continue;
                }
                let center = at(-19.5 + column as f32 * 13.0, 0.0);
                pallet.block(center, 5.0 + row as f32 * 7.5, at(12.0, 38.0), 6.8, BRICK);
            }
        }
    }
    let mut planks = pen.at(at(1092.0, 420.0), 1.3);
    planks.low_solid(Vec2::ZERO, at(118.0, 40.0));
    for row in 0..4 {
        for index in 0..4 {
            let slip = (random(row as f32, index as f32) - 0.5) * 12.0;
            let position = at(slip, -14.0 + index as f32 * 9.5);
            planks.block(
                position,
                row as f32 * 5.0,
                at(116.0, 8.6),
                4.4,
                WOOD.shaded(1.1),
            );
        }
    }
    for (x, y, bottom) in [(0.0, 0.0, 0.0), (26.0, 4.0, 0.0), (12.0, 2.0, 9.0)] {
        pen.block(
            at(1290.0 + x, 470.0 + y),
            bottom,
            at(24.0, 34.0),
            9.0,
            CREAM,
        );
    }
    pen.low_solid(at(1303.0, 472.0), at(50.0, 36.0));

    // Reel of cable
    let mut reel = pen.at(at(455.0, 480.0), 0.5);
    reel.low_solid(Vec2::ZERO, at(56.0, 36.0));
    for y in [-14.0, 14.0] {
        reel.rod(
            Vec3::new(0.0, y - 2.5, 28.0),
            Vec3::new(0.0, y + 2.5, 28.0),
            56.0,
            12,
            WOOD,
        );
    }
    reel.rod(
        Vec3::new(0.0, -12.0, 28.0),
        Vec3::new(0.0, 12.0, 28.0),
        38.0,
        10,
        METAL,
    );

    // Concrete mixer
    let mut mixer = pen.at(at(640.0, 830.0), -0.2);
    mixer.low_solid(Vec2::ZERO, at(46.0, 34.0));
    for x in [-15.0, 15.0] {
        mixer.rod(
            Vec3::new(x, -14.0, 0.0),
            Vec3::new(x, 0.0, 30.0),
            3.5,
            4,
            METAL,
        );
        mixer.rod(
            Vec3::new(x, 14.0, 0.0),
            Vec3::new(x, 0.0, 30.0),
            3.5,
            4,
            METAL,
        );
    }
    let mut drum = mixer.tilted(Vec2::ZERO, 32.0, Quat::from_rotation_y(0.8));
    drum.drum(Vec2::ZERO, -16.0, (22.0, 36.0), 14.0, 9, ORANGE);
    drum.drum(Vec2::ZERO, -2.0, (36.0, 22.0), 20.0, 9, ORANGE);
    drum.drum(Vec2::ZERO, 18.0, (17.0, 17.0), 0.6, 9, RUBBER);

    // The office of the site, and its toilets
    let mut office = pen.at(at(1270.0, 826.0), 0.0);
    office.solid(Vec2::ZERO, at(160.0, 64.0));
    office.block(Vec2::ZERO, 5.0, at(160.0, 64.0), 56.0, BLUE);
    office.block(Vec2::ZERO, 61.0, at(166.0, 70.0), 4.0, WHITE.shaded(0.8));
    for index in 0..10 {
        let x = -72.0 + index as f32 * 16.0;
        office.block(at(x, -32.4), 6.0, at(2.5, 1.6), 54.0, BLUE.shaded(0.75));
    }
    office.block(at(-44.0, -33.4), 5.0, at(26.0, 2.0), 46.0, METAL);
    office.block(at(24.0, -33.4), 24.0, at(56.0, 2.0), 24.0, WARM_WINDOW);
    office.block(at(24.0, -34.2), 24.0, at(3.0, 2.0), 24.0, METAL);
    office.light(LightKind::Room, at(24.0, -64.0), 44.0);

    for (x, paint) in [(0.0, GREEN), (44.0, GREEN.shaded(0.9))] {
        let mut toilet = pen.at(at(1300.0 + x, 610.0), -FRAC_PI_2 - 0.1);
        toilet.solid(Vec2::ZERO, Vec2::splat(38.0));
        toilet.block(Vec2::ZERO, 0.0, Vec2::splat(38.0), 60.0, paint);
        toilet.taper(
            Vec2::ZERO,
            60.0,
            Vec2::splat(42.0),
            Vec2::splat(30.0),
            7.0,
            WHITE,
        );
        toilet.block(at(19.4, 0.0), 4.0, at(1.0, 28.0), 50.0, paint.shaded(0.7));
    }

    // A wheelbarrow left in the way
    let mut barrow = pen.at(at(556.0, 340.0), 0.7);
    barrow.low_round_solid(Vec2::ZERO, 14.0);
    barrow.taper(
        Vec2::ZERO,
        11.0,
        at(26.0, 18.0),
        at(40.0, 28.0),
        14.0,
        GREEN,
    );
    barrow.rod(
        Vec3::new(22.0, -2.5, 8.0),
        Vec3::new(22.0, 2.5, 8.0),
        16.0,
        8,
        RUBBER,
    );
    for y in [-9.0, 9.0] {
        barrow.rod(
            Vec3::new(18.0, y * 0.6, 9.0),
            Vec3::new(-38.0, y, 20.0),
            2.6,
            4,
            METAL,
        );
        barrow.rod(
            Vec3::new(-12.0, y, 0.0),
            Vec3::new(-10.0, y, 14.0),
            2.6,
            4,
            METAL,
        );
    }
}
