//! What is found in several districts: the street furniture, what is broken, and the plants.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::blueprint::{random, LightKind, Pen};
use super::palette::*;

const LAMP_HEIGHT: f32 = 158.0;
const LAMP_ARM_LENGTH: f32 = 52.0;

/// A street lamp, its arm going along x
pub fn street_lamp(pen: &mut Pen, kind: LightKind) {
    pen.low_round_solid(Vec2::ZERO, 6.0);
    let arm = |x: f32, height: f32| Vec3::new(x, 0.0, height);

    pen.drum(Vec2::ZERO, 0.0, (14.0, 9.0), 12.0, 8, METAL);
    pen.drum(Vec2::ZERO, 12.0, (6.5, 4.5), LAMP_HEIGHT - 32.0, 6, METAL);
    pen.rod(
        arm(0.0, LAMP_HEIGHT - 21.0),
        arm(18.0, LAMP_HEIGHT - 2.0),
        4.5,
        6,
        METAL,
    );
    pen.rod(
        arm(16.0, LAMP_HEIGHT - 2.0),
        arm(LAMP_ARM_LENGTH, LAMP_HEIGHT),
        4.0,
        6,
        METAL,
    );
    let head = Vec2::new(LAMP_ARM_LENGTH, 0.0);
    pen.taper(
        head,
        LAMP_HEIGHT - 5.0,
        Vec2::new(30.0, 14.0),
        Vec2::new(20.0, 8.0),
        8.0,
        METAL,
    );
    let bulb = if kind == LightKind::BrokenLamp {
        Paint {
            surface: Surface::Flicker,
            ..LAMP_LIGHT
        }
    } else {
        LAMP_LIGHT
    };
    pen.block(head, LAMP_HEIGHT - 7.0, Vec2::new(24.0, 10.0), 2.0, bulb);
    pen.light(kind, head, LAMP_HEIGHT - 9.0);
}

pub fn traffic_cone(pen: &mut Pen, position: Vec2) {
    pen.block(position, 0.0, Vec2::splat(13.0), 2.0, ORANGE.shaded(0.7));
    pen.drum(position, 2.0, (9.0, 6.0), 8.0, 7, ORANGE);
    pen.drum(position, 10.0, (6.0, 4.4), 4.0, 7, WHITE);
    pen.drum(position, 14.0, (4.4, 2.0), 6.0, 7, ORANGE);
}

/// A striped barrier along x, with a warning light at each end
pub fn barrier(pen: &mut Pen, length: f32) {
    pen.low_solid(Vec2::ZERO, Vec2::new(length, 9.0));
    let stripes = (length / 14.0) as u32;

    for side in [-1.0, 1.0] {
        let x = side * (length / 2.0 - 7.0);
        for y in [-9.0, 9.0] {
            pen.rod(Vec3::new(x, y, 0.0), Vec3::new(x, 0.0, 31.0), 3.0, 4, METAL);
        }
        pen.drum(Vec2::new(x, 0.0), 31.0, (7.0, 6.0), 7.0, 6, WARNING_LIGHT);
    }
    for index in 0..stripes {
        let x = (index as f32 + 0.5) * length / stripes as f32 - length / 2.0;
        let paint = if index % 2 == 0 { RED } else { WHITE };
        for bottom in [9.0, 21.0] {
            pen.block(
                Vec2::new(x, 0.0),
                bottom,
                Vec2::new(length / stripes as f32, 3.0),
                8.0,
                paint,
            );
        }
    }
}

/// A bench along x, to sit on while looking towards -y
pub fn bench(pen: &mut Pen) {
    pen.low_solid(Vec2::ZERO, Vec2::new(62.0, 18.0));
    for x in [-24.0, 24.0] {
        pen.block(Vec2::new(x, 0.0), 0.0, Vec2::new(4.0, 16.0), 15.0, METAL);
        pen.block(Vec2::new(x, 8.0), 15.0, Vec2::new(4.0, 3.0), 16.0, METAL);
    }
    for y in [-6.0, 0.0, 6.0] {
        pen.block(Vec2::new(0.0, y), 15.0, Vec2::new(62.0, 5.0), 2.5, WOOD);
    }
    for bottom in [21.0, 27.0] {
        pen.block(Vec2::new(0.0, 7.0), bottom, Vec2::new(62.0, 2.5), 4.5, WOOD);
    }
}

pub fn trash_can(pen: &mut Pen, position: Vec2) {
    pen.low_round_solid(position, 9.0);
    pen.drum(position, 0.0, (15.0, 18.0), 24.0, 8, GREEN.shaded(0.7));
    pen.drum(position, 24.0, (20.0, 16.0), 4.0, 8, METAL);
    pen.boulder(
        position + Vec2::new(17.0, 5.0),
        0.0,
        Vec3::new(17.0, 15.0, 13.0),
        RUBBER.shaded(2.0),
    );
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

/// Small pieces scattered around, `reach` being how far
pub fn debris(pen: &mut Pen, reach: f32, paint: Paint) {
    for index in 0..9 {
        let turn = index as f32 * 2.4;
        let position = Vec2::from_angle(turn) * reach * (0.55 + 0.05 * index as f32);
        pen.at(position, turn * 3.0).block(
            Vec2::ZERO,
            0.0,
            Vec2::new(6.0 + index as f32 % 4.0, 4.0),
            2.5,
            paint,
        );
    }
}

/// A few blades of grass
pub fn tuft(pen: &mut Pen, position: Vec2) {
    for (x, y, height) in [
        (0.0, 0.0, 11.0),
        (6.0, 3.0, 8.0),
        (-5.0, -4.0, 9.0),
        (-9.0, 2.0, 6.0),
    ] {
        pen.drum(position + Vec2::new(x, y), 0.0, (4.5, 0.0), height, 3, TUFT);
    }
}

pub fn hedge(pen: &mut Pen, from: Vec2, to: Vec2) {
    let (mut pen, length) = pen.between(from, to);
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
