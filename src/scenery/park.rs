//! The park, at the bottom left: a playground, a fountain, a pond and trees.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::blueprint::{random, Blueprint, EffectKind, LightKind, Pen};
use super::palette::*;
use super::street::{bench, trash_can, tuft, STREET_HALF_SIZE};
use crate::game::ARENA_HALF_SIZE;

const PATH_HEIGHT: f32 = 0.6;
/// Center of the round place with the fountain
const PLACE: Vec2 = Vec2::new(-480.0, -470.0);
const PLAYGROUND: Vec2 = Vec2::new(-960.0, -500.0);
/// Width of the ways into the park
const GATE_WIDTH: f32 = 140.0;

/// Leafy trees: position and size
const TREES: [(f32, f32, f32); 11] = [
    (-262.0, -262.0, 1.05),
    (-330.0, -640.0, 1.1),
    (-650.0, -270.0, 0.95),
    (-690.0, -690.0, 1.15),
    (-235.0, -790.0, 1.0),
    (-760.0, -235.0, 0.9),
    (-1330.0, -260.0, 1.1),
    (-610.0, -590.0, 0.85),
    (-880.0, -790.0, 1.0),
    (-330.0, -330.0, 0.8),
    (-1345.0, -790.0, 1.0),
];
const PINES: [(f32, f32, f32); 8] = [
    (-220.0, -560.0, 0.9),
    (-590.0, -790.0, 1.1),
    (-1180.0, -235.0, 1.0),
    (-1350.0, -430.0, 1.1),
    (-1260.0, -250.0, 0.8),
    (-1345.0, -590.0, 0.9),
    (-960.0, -740.0, 0.85),
    (-400.0, -780.0, 0.9),
];

pub fn draw(blueprint: &mut Blueprint) {
    let mut pen = blueprint.at(Vec2::ZERO, 0.0);
    draw_paths(&mut pen);
    draw_hedges(&mut pen);
    draw_place(&mut pen);
    draw_playground(&mut pen);
    draw_pond(&mut pen);

    for (x, y, size) in TREES {
        tree(&mut pen.at(Vec2::new(x, y), x), size);
    }
    for (x, y, size) in PINES {
        pine(&mut pen.at(Vec2::new(x, y), x), size);
    }
    draw_details(&mut pen);
}

fn draw_paths(pen: &mut Pen) {
    let (left, bottom) = (-ARENA_HALF_SIZE.x, -ARENA_HALF_SIZE.y);
    for (from, to) in [
        // From the gates to the place, then to the playground and the pond
        (Vec2::new(PLACE.x, -STREET_HALF_SIZE.y), PLACE),
        (Vec2::new(-STREET_HALF_SIZE.x, PLACE.y), PLACE),
        (PLACE, Vec2::new(PLAYGROUND.x, PLACE.y)),
        (PLACE, Vec2::new(PLACE.x, bottom - 60.0)),
        (
            Vec2::new(-1000.0, -STREET_HALF_SIZE.y),
            Vec2::new(-1000.0, -360.0),
        ),
        (Vec2::new(-1180.0, PLACE.y), Vec2::new(left - 60.0, PLACE.y)),
    ] {
        let along = to - from;
        pen.at((from + to) / 2.0, along.to_angle()).floor(
            Vec2::ZERO,
            PATH_HEIGHT,
            Vec2::new(along.length(), 62.0),
            GRAVEL,
        );
    }
}

/// Along the streets, open in front of the paths
fn draw_hedges(pen: &mut Pen) {
    let half_gate = GATE_WIDTH / 2.0;
    let y = -STREET_HALF_SIZE.y - 16.0;
    let x = -STREET_HALF_SIZE.x - 16.0;

    for (from, to) in [
        (
            Vec2::new(-ARENA_HALF_SIZE.x, y),
            Vec2::new(-1000.0 - half_gate, y),
        ),
        (
            Vec2::new(-1000.0 + half_gate, y),
            Vec2::new(PLACE.x - half_gate, y),
        ),
        (Vec2::new(PLACE.x + half_gate, y), Vec2::new(x - 60.0, y)),
        (Vec2::new(x, y - 60.0), Vec2::new(x, PLACE.y + half_gate)),
        (
            Vec2::new(x, PLACE.y - half_gate),
            Vec2::new(x, -ARENA_HALF_SIZE.y),
        ),
    ] {
        hedge(pen, from, to);
    }

    // Stone posts at the gates
    for (x, y, is_along_x) in [(-1000.0, y, true), (PLACE.x, y, true), (x, PLACE.y, false)] {
        for side in [-1.0, 1.0] {
            let offset = if is_along_x { Vec2::X } else { Vec2::Y } * side * half_gate;
            let position = Vec2::new(x, y) + offset;
            pen.low_solid(position, Vec2::splat(22.0));
            pen.block(position, 0.0, Vec2::splat(22.0), 40.0, STONE);
            pen.taper(
                position,
                40.0,
                Vec2::splat(27.0),
                Vec2::splat(8.0),
                9.0,
                STONE.shaded(1.2),
            );
        }
    }
}

pub fn hedge(pen: &mut Pen, from: Vec2, to: Vec2) {
    let along = to - from;
    let length = along.length();
    let mut pen = pen.at((from + to) / 2.0, along.to_angle());
    pen.low_solid(Vec2::ZERO, Vec2::new(length, 20.0));

    let count = (length / 38.0).ceil() as u32;
    let step = length / count as f32;
    for index in 0..count {
        let x = (index as f32 + 0.5) * step - length / 2.0;
        let height = 23.0 + 7.0 * random(index as f32, from.x + to.y);
        let size = Vec2::new(step + 1.0, 22.0);
        pen.taper(
            Vec2::new(x, 0.0),
            0.0,
            size,
            size - Vec2::new(4.0, 6.0),
            height,
            HEDGE,
        );
    }
}

/// The round place in the middle, with its fountain
fn draw_place(pen: &mut Pen) {
    let mut pen = pen.at(PLACE, 0.0);
    pen.round_floor(Vec2::ZERO, 1.0, 300.0, STONE.shaded(1.1));
    pen.round_floor(Vec2::ZERO, 1.6, 280.0, TERRACE);

    // Fountain, still running
    pen.low_round_solid(Vec2::ZERO, 50.0);
    pen.drum(
        Vec2::ZERO,
        0.0,
        (104.0, 100.0),
        15.0,
        14,
        STONE.shaded(1.25),
    );
    pen.drum(Vec2::ZERO, 15.0, (88.0, 88.0), 0.6, 14, WATER);
    pen.drum(Vec2::ZERO, 15.0, (17.0, 11.0), 22.0, 8, STONE);
    pen.drum(Vec2::ZERO, 37.0, (16.0, 44.0), 6.0, 10, STONE.shaded(1.2));
    pen.drum(Vec2::ZERO, 43.0, (38.0, 38.0), 0.6, 10, WATER);
    pen.effect(EffectKind::Fountain, Vec2::ZERO, 44.0, 1.0);

    for quarter in 0..4 {
        let angle = quarter as f32 * FRAC_PI_2 + FRAC_PI_2 / 2.0;
        let direction = Vec2::from_angle(angle);
        bench(&mut pen.at(direction * 112.0, angle - FRAC_PI_2));
        let position = Vec2::from_angle(angle + 0.42) * 128.0;
        // One of the four is out
        lantern(&mut pen.at(position, 0.0), quarter != 2);
    }
}

/// A small lamp on a post
pub fn lantern(pen: &mut Pen, is_lit: bool) {
    pen.low_round_solid(Vec2::ZERO, 5.0);
    pen.drum(Vec2::ZERO, 0.0, (11.0, 7.0), 7.0, 6, METAL);
    pen.drum(Vec2::ZERO, 7.0, (4.5, 3.5), 62.0, 6, METAL);
    let glass = if is_lit {
        Paint {
            detail: 5.0,
            ..LAMP_LIGHT
        }
    } else {
        GLASS
    };
    pen.drum(Vec2::ZERO, 69.0, (7.0, 11.0), 11.0, 6, glass);
    pen.drum(Vec2::ZERO, 80.0, (15.0, 2.0), 7.0, 6, METAL);
    if is_lit {
        pen.light(LightKind::Lantern, Vec2::ZERO, 78.0);
    }
}

fn draw_playground(pen: &mut Pen) {
    let mut pen = pen.at(PLAYGROUND, 0.0);
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Soft floor in large colored shapes, between wooden beams
    pen.floor(Vec2::ZERO, 1.0, at(500.0, 330.0), BLUE.shaded(0.62));
    pen.stain(at(-150.0, 70.0), 1.4, at(230.0, 190.0), GREEN.shaded(0.9));
    pen.stain(at(120.0, 80.0), 1.4, at(250.0, 180.0), YELLOW.shaded(0.62));
    pen.round_floor(at(0.0, -60.0), 1.8, 170.0, RED.shaded(0.75));
    for (x, y, width, depth) in [
        (-125.0, 166.0, 250.0, 6.0),
        (190.0, 166.0, 120.0, 6.0),
        (-190.0, -166.0, 120.0, 6.0),
        (150.0, -166.0, 200.0, 6.0),
        (-251.0, -90.0, 6.0, 150.0),
        (251.0, -90.0, 6.0, 150.0),
    ] {
        pen.block(at(x, y), 0.0, at(width, depth), 6.0, WOOD);
    }

    slide(&mut pen.at(at(-175.0, 95.0), 0.0));
    swings(&mut pen.at(at(130.0, 95.0), 0.06));
    merry_go_round(&mut pen.at(at(0.0, -60.0), 0.0));
    seesaw(&mut pen.at(at(160.0, -75.0), 0.5));
    sandbox(&mut pen.at(at(-170.0, -85.0), 0.0));
    climbing_dome(&mut pen.at(at(-335.0, 95.0), 0.0));
    spring_horse(&mut pen.at(at(62.0, 20.0), 0.5), RED);
    spring_horse(&mut pen.at(at(225.0, 15.0), 2.4), YELLOW);
}

/// A tower with a roof, a ladder and a slide going along x
fn slide(pen: &mut Pen) {
    let floor = 44.0;
    pen.solid(Vec2::ZERO, Vec2::splat(46.0));
    pen.low_solid(Vec2::new(74.0, 0.0), Vec2::new(102.0, 22.0));

    for x in [-20.0, 20.0] {
        for y in [-20.0, 20.0] {
            pen.block(Vec2::new(x, y), 0.0, Vec2::splat(5.0), 84.0, WOOD);
        }
    }
    pen.block(Vec2::ZERO, floor, Vec2::splat(46.0), 4.0, WOOD);
    for (center, size) in [
        (Vec2::new(0.0, 21.0), Vec2::new(40.0, 2.5)),
        (Vec2::new(0.0, -21.0), Vec2::new(40.0, 2.5)),
    ] {
        pen.block(center, floor + 6.0, size, 16.0, GREEN);
    }
    pen.taper(
        Vec2::ZERO,
        84.0,
        Vec2::splat(62.0),
        Vec2::splat(2.0),
        26.0,
        RED,
    );

    // Slide, with its edges
    let (top, foot) = (
        Vec3::new(21.0, 0.0, floor + 3.0),
        Vec3::new(118.0, 0.0, 7.0),
    );
    for y in [-6.0, 0.0, 6.0] {
        pen.rod(top + Vec3::Y * y, foot + Vec3::Y * y, 6.0, 4, YELLOW);
    }
    for y in [-10.5, 10.5] {
        let edge = Vec3::new(0.0, y, 4.0);
        pen.rod(top + edge, foot + edge, 4.0, 4, YELLOW.shaded(0.8));
    }
    pen.block(
        Vec2::new(122.0, 0.0),
        4.0,
        Vec2::new(16.0, 21.0),
        3.0,
        YELLOW,
    );

    // Ladder
    for y in [-9.0, 9.0] {
        pen.rod(
            Vec3::new(-38.0, y, 0.0),
            Vec3::new(-22.0, y, floor + 14.0),
            3.5,
            4,
            METAL,
        );
    }
    for index in 1..5 {
        let progress = index as f32 / 5.0;
        let position = Vec3::new(-38.0 + 13.0 * progress, 0.0, floor * progress);
        pen.rod(
            position - Vec3::Y * 9.0,
            position + Vec3::Y * 9.0,
            3.0,
            4,
            STEEL,
        );
    }
}

/// Two swings along x, one of them with a broken chain
fn swings(pen: &mut Pen) {
    let (half_length, height) = (72.0, 80.0);
    for side in [-1.0, 1.0] {
        let top = Vec3::new(side * half_length, 0.0, height);
        for y in [-24.0, 24.0] {
            pen.rod(
                Vec3::new(side * (half_length + 6.0), y, 0.0),
                top,
                5.0,
                6,
                RED,
            );
        }
        pen.low_solid(top.xy(), Vec2::new(12.0, 50.0));
    }
    pen.rod(
        Vec3::new(-half_length, 0.0, height),
        Vec3::new(half_length, 0.0, height),
        5.0,
        6,
        STEEL,
    );
    // The first one still moves back, as if somebody had just left it
    for (x, foot_y, is_broken) in [(-32.0, 24.0, false), (32.0, 0.0, true)] {
        for side in [-11.0, 11.0] {
            let end = if is_broken && side > 0.0 { 34.0 } else { 20.0 };
            pen.rod(
                Vec3::new(x + side, 0.0, height),
                Vec3::new(x + side, foot_y, end),
                1.6,
                4,
                STEEL,
            );
        }
        let turn = Quat::from_rotation_y(if is_broken { 0.9 } else { 0.0 });
        let height = if is_broken { 12.0 } else { 18.0 };
        pen.tilted(Vec2::new(x, foot_y), height, turn).block(
            Vec2::ZERO,
            0.0,
            Vec2::new(25.0, 10.0),
            3.0,
            BLUE,
        );
    }
}

fn merry_go_round(pen: &mut Pen) {
    pen.low_round_solid(Vec2::ZERO, 41.0);
    pen.drum(Vec2::ZERO, 2.0, (76.0, 84.0), 7.0, 12, WHITE);
    pen.drum(Vec2::ZERO, 9.0, (66.0, 66.0), 1.0, 12, BLUE);
    pen.drum(Vec2::ZERO, 0.0, (9.0, 7.0), 36.0, 8, YELLOW);
    for index in 0..6 {
        let direction = Vec2::from_angle(index as f32 * TAU / 6.0 + 0.3);
        let paint = [RED, YELLOW, GREEN][index % 3];
        let edge = direction * 34.0;
        pen.rod(edge.extend(9.0), edge.extend(31.0), 3.5, 5, paint);
        pen.rod(edge.extend(31.0), Vec3::new(0.0, 0.0, 34.0), 3.5, 5, paint);
        pen.at(edge * 0.72, direction.to_angle()).block(
            Vec2::ZERO,
            10.0,
            Vec2::new(10.0, 20.0),
            7.0,
            paint,
        );
    }
}

fn seesaw(pen: &mut Pen) {
    pen.low_solid(Vec2::ZERO, Vec2::new(110.0, 14.0));
    pen.taper(
        Vec2::ZERO,
        0.0,
        Vec2::new(22.0, 18.0),
        Vec2::new(6.0, 14.0),
        17.0,
        METAL,
    );
    let (low, high) = (Vec3::new(-56.0, 0.0, 6.0), Vec3::new(56.0, 0.0, 32.0));
    for y in [-4.0, 4.0] {
        pen.rod(low + Vec3::Y * y, high + Vec3::Y * y, 5.0, 4, GREEN);
    }
    for (end, side) in [(low, 1.0), (high, -1.0)] {
        let seat = end + Vec3::new(side * 8.0, 0.0, 3.0);
        pen.block(seat.xy(), seat.z, Vec2::new(16.0, 15.0), 3.0, YELLOW);
        let handle = seat + Vec3::X * side * 14.0;
        pen.rod(handle, handle + Vec3::Z * 15.0, 2.5, 4, STEEL);
    }
}

/// Low enough to walk in
fn sandbox(pen: &mut Pen) {
    let size = Vec2::new(118.0, 92.0);
    pen.floor(Vec2::ZERO, 2.4, size, SAND);
    for side in [-1.0, 1.0] {
        pen.block(
            Vec2::new(0.0, side * size.y / 2.0),
            0.0,
            Vec2::new(size.x + 8.0, 8.0),
            8.0,
            WOOD,
        );
        pen.block(
            Vec2::new(side * size.x / 2.0, 0.0),
            0.0,
            Vec2::new(8.0, size.y - 8.0),
            8.0,
            WOOD,
        );
    }
    // Castle, bucket and shovel
    for (x, y) in [(20.0, 12.0), (38.0, 12.0), (20.0, 28.0), (38.0, 28.0)] {
        pen.drum(Vec2::new(x, y), 2.4, (11.0, 9.0), 11.0, 7, SAND.as_plain());
        pen.drum(Vec2::new(x, y), 13.4, (10.0, 0.0), 6.0, 7, SAND.as_plain());
    }
    pen.block(
        Vec2::new(29.0, 20.0),
        2.4,
        Vec2::new(16.0, 14.0),
        7.0,
        SAND.as_plain(),
    );
    pen.drum(Vec2::new(-26.0, -14.0), 2.4, (8.0, 11.0), 10.0, 8, RED);
    pen.rod(
        Vec3::new(-10.0, -20.0, 3.5),
        Vec3::new(8.0, -26.0, 3.5),
        2.5,
        4,
        BLUE,
    );
    pen.boulder(
        Vec2::new(-34.0, 20.0),
        1.0,
        Vec3::new(38.0, 30.0, 13.0),
        SAND.as_plain(),
    );
}

fn climbing_dome(pen: &mut Pen) {
    pen.low_round_solid(Vec2::ZERO, 48.0);
    let ring = |radius: f32, height: f32, turn: f32| {
        (0..6).map(move |index| {
            (Vec2::from_angle((index as f32 + turn) * TAU / 6.0) * radius).extend(height)
        })
    };
    let rings: Vec<Vec<Vec3>> = vec![
        ring(50.0, 0.0, 0.0).collect(),
        ring(42.0, 28.0, 0.5).collect(),
        ring(22.0, 46.0, 0.0).collect(),
    ];
    for (level, corners) in rings.iter().enumerate() {
        let paint = [RED, YELLOW, BLUE][level];
        for index in 0..6 {
            let next = corners[(index + 1) % 6];
            if level > 0 {
                pen.rod(corners[index], next, 3.2, 5, paint);
            }
            if let Some(above) = rings.get(level + 1) {
                // Each corner is below the middle of a side of the next ring
                let shift = if level == 0 { 5 } else { 1 };
                pen.rod(corners[index], above[index], 3.2, 5, paint);
                pen.rod(corners[index], above[(index + shift) % 6], 3.2, 5, paint);
            }
        }
    }
    for corner in &rings[2] {
        pen.rod(*corner, Vec3::new(0.0, 0.0, 52.0), 3.2, 5, BLUE);
    }
}

/// Too small to stop anybody
fn spring_horse(pen: &mut Pen, paint: Paint) {
    pen.drum(Vec2::ZERO, 0.0, (10.0, 8.0), 11.0, 6, STEEL);
    pen.block(Vec2::ZERO, 11.0, Vec2::new(28.0, 9.0), 11.0, paint);
    pen.block(Vec2::new(14.0, 0.0), 20.0, Vec2::new(8.0, 8.0), 14.0, paint);
    pen.block(
        Vec2::new(19.0, 0.0),
        28.0,
        Vec2::new(13.0, 7.0),
        7.0,
        paint.shaded(1.15),
    );
    pen.rod(
        Vec3::new(9.0, -9.0, 27.0),
        Vec3::new(9.0, 9.0, 27.0),
        2.5,
        4,
        METAL,
    );
}

fn draw_pond(pen: &mut Pen) {
    let mut pen = pen.at(Vec2::new(-1165.0, -745.0), 0.0);
    let size = Vec2::new(290.0, 165.0);
    pen.stain(Vec2::ZERO, 0.4, size + 46.0, EARTH.shaded(0.8));
    pen.stain(Vec2::ZERO, 0.9, size, WATER);
    for (x, radius) in [(-72.0, 52.0), (0.0, 62.0), (72.0, 52.0)] {
        pen.low_round_solid(Vec2::new(x, 0.0), radius);
    }

    for index in 0..17 {
        let direction = Vec2::from_angle(index as f32 * TAU / 17.0);
        let width = 16.0 + 16.0 * random(index as f32, 8.0);
        let position = direction * size * 0.5;
        pen.boulder(
            position,
            -3.0,
            Vec3::new(width, width * 0.8, width * 0.6),
            STONE,
        );
        if index % 3 == 0 {
            for blade in 0..5 {
                let offset = Vec2::from_angle(blade as f32 * 1.3) * 7.0;
                let height = 22.0 + 4.0 * blade as f32;
                pen.drum(position * 0.86 + offset, 0.0, (3.0, 0.8), height, 3, TUFT);
            }
        }
    }
    for (x, y) in [(-50.0, 24.0), (32.0, -30.0), (54.0, 22.0), (-16.0, -14.0)] {
        pen.round_floor(Vec2::new(x, y), 1.4, 20.0, TUFT.shaded(0.8));
    }
    pen.effect(EffectKind::Fireflies, Vec2::new(0.0, 30.0), 24.0, 1.0);
}

/// A leafy tree
pub fn tree(pen: &mut Pen, size: f32) {
    pen.low_round_solid(Vec2::ZERO, 9.0 * size);
    pen.drum(
        Vec2::ZERO,
        0.0,
        (19.0 * size, 11.0 * size),
        48.0 * size,
        6,
        DARK_WOOD,
    );
    for (x, y, bottom, width, paint) in [
        (0.0, 0.0, 36.0, 84.0, LEAVES),
        (17.0, 9.0, 62.0, 60.0, LEAVES.shaded(1.15)),
        (-19.0, -5.0, 56.0, 56.0, LEAVES.shaded(0.9)),
        (0.0, 3.0, 88.0, 44.0, LEAVES.shaded(1.25)),
    ] {
        pen.boulder(
            Vec2::new(x, y) * size,
            bottom * size,
            Vec3::new(width, width, width * 0.7) * size,
            paint,
        );
    }
}

/// A pine tree
pub fn pine(pen: &mut Pen, size: f32) {
    pen.low_round_solid(Vec2::ZERO, 8.0 * size);
    pen.drum(
        Vec2::ZERO,
        0.0,
        (13.0 * size, 9.0 * size),
        32.0 * size,
        6,
        DARK_WOOD,
    );
    for (bottom, diameter, height, shade) in [
        (24.0, 82.0, 48.0, 0.9),
        (52.0, 64.0, 44.0, 1.05),
        (80.0, 44.0, 46.0, 1.2),
    ] {
        pen.drum(
            Vec2::ZERO,
            bottom * size,
            (diameter * size, 2.0),
            height * size,
            8,
            PINE.shaded(shade),
        );
    }
}

/// A tree that lost everything but its branches
pub fn dead_tree(pen: &mut Pen, size: f32) {
    pen.low_round_solid(Vec2::ZERO, 8.0 * size);
    let paint = DARK_WOOD.shaded(0.75);
    let point = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * size;
    pen.drum(
        Vec2::ZERO,
        0.0,
        (16.0 * size, 9.0 * size),
        52.0 * size,
        6,
        paint,
    );
    for (from, to, diameter) in [
        (point(0.0, 0.0, 50.0), point(7.0, 4.0, 96.0), 7.0),
        (point(0.0, 0.0, 44.0), point(-30.0, 8.0, 78.0), 5.5),
        (point(-18.0, 5.0, 65.0), point(-24.0, -14.0, 92.0), 3.5),
        (point(2.0, 1.0, 58.0), point(30.0, -12.0, 88.0), 5.0),
        (point(17.0, -6.0, 74.0), point(38.0, 6.0, 84.0), 3.0),
        (point(5.0, 3.0, 82.0), point(-8.0, 14.0, 112.0), 3.5),
    ] {
        pen.rod(from, to, diameter * size, 5, paint);
    }
}

fn draw_details(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Picnic tables, one with what is left of the meal
    for (x, y, angle) in [(-330.0, -480.0 - 80.0, 0.3), (-770.0, -640.0, -0.2)] {
        let mut pen = pen.at(at(x, y), angle);
        pen.low_solid(Vec2::ZERO, at(74.0, 58.0));
        pen.block(Vec2::ZERO, 24.0, at(74.0, 28.0), 3.5, WOOD);
        for side in [-1.0, 1.0] {
            pen.block(at(0.0, side * 24.0), 13.0, at(74.0, 9.0), 3.0, WOOD);
            let x = side * 26.0;
            pen.rod(
                Vec3::new(x, -25.0, 0.0),
                Vec3::new(x, 9.0, 25.0),
                4.0,
                4,
                DARK_WOOD,
            );
            pen.rod(
                Vec3::new(x, 25.0, 0.0),
                Vec3::new(x, -9.0, 25.0),
                4.0,
                4,
                DARK_WOOD,
            );
        }
        pen.drum(at(-12.0, 3.0), 27.5, (9.0, 12.0), 2.0, 8, WHITE);
        pen.drum(at(13.0, -4.0), 27.5, (4.0, 4.0), 7.0, 6, RED);
    }

    for (x, y) in [(-402.0, -250.0), (-562.0, -375.0), (-712.0, -425.0)] {
        trash_can(pen, at(x, y));
    }
    bench(&mut pen.at(at(-850.0, -262.0), 0.0));
    bench(&mut pen.at(at(-1130.0, -628.0), PI));

    // Flower beds along the paths
    for (x, y) in [
        (-420.0, -300.0),
        (-540.0, -290.0),
        (-300.0, -412.0),
        (-660.0, -528.0),
    ] {
        let mut bed = pen.at(at(x, y), 0.0);
        bed.stain(Vec2::ZERO, 1.0, at(86.0, 42.0), EARTH.shaded(0.7));
        for index in 0..13 {
            let position = at(
                (random(x + index as f32, 1.0) - 0.5) * 62.0,
                (random(x + index as f32, 2.0) - 0.5) * 24.0,
            );
            let paint = [RED, YELLOW, CREAM, PINK_NEON.as_plain().shaded(0.8)][index % 4];
            bed.drum(position, 0.0, (2.0, 1.5), 8.0, 3, TUFT);
            bed.drum(position, 8.0, (3.0, 7.5), 3.5, 5, paint);
        }
    }

    // Tufts and stones, away from the paths and from the playground
    for index in 0..110 {
        let position = at(
            -ARENA_HALF_SIZE.x + random(index as f32, 5.0) * 1220.0,
            -ARENA_HALF_SIZE.y + random(index as f32, 6.0) * 680.0,
        );
        let from_playground = (position - PLAYGROUND).abs();
        let is_on_playground = from_playground.x < 270.0 && from_playground.y < 185.0;
        let is_on_path = (position.y - PLACE.y).abs() < 40.0 || (position.x - PLACE.x).abs() < 40.0;
        if is_on_playground || is_on_path || position.distance(PLACE) < 160.0 {
            continue;
        }
        if index % 6 == 0 {
            pen.boulder(position, -2.0, Vec3::new(14.0, 11.0, 9.0), STONE);
        } else {
            tuft(pen, position);
        }
    }
    pen.effect(EffectKind::Fireflies, at(-350.0, -690.0), 30.0, 1.0);
    pen.effect(EffectKind::Fireflies, at(-1290.0, -330.0), 30.0, 1.0);
}
