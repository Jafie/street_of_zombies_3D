//! The café, at the bottom right. It lost its roof, so the fight stays visible inside, but its neon
//! sign still works.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::blueprint::{random, Blueprint, EffectKind, LightKind, Pen};
use super::house::fallen_chair;
use super::palette::*;
use super::park::{hedge, tree};
use super::street::{bench, trash_can, tuft, STREET_HALF_SIZE};
use super::vehicle::{self, State};
use crate::game::ARENA_HALF_SIZE;

/// Middle of the building
const CAFE: Vec2 = Vec2::new(620.0, -400.0);
const SIZE: Vec2 = Vec2::new(380.0, 240.0);
const WALL_THICKNESS: f32 = 12.0;
const BACK_WALL_HEIGHT: f32 = 74.0;
/// The wall on the side of the camera, low enough to see over it
const FRONT_WALL_HEIGHT: f32 = 26.0;
const DOOR_WIDTH: f32 = 120.0;

const PARKING: Vec2 = Vec2::new(1130.0, -480.0);

/// The letters of the sign, one string per row
const SIGN: [&str; 7] = [
    "...............#.",
    ".................",
    ".###..##..###.###",
    "#....#..#.#...#..",
    "#....####.##..##.",
    "#....#..#.#...#..",
    ".###.#..#.#...###",
];
const SIGN_PIXEL: f32 = 8.0;

pub fn draw(blueprint: &mut Blueprint) {
    let mut pen = blueprint.at(Vec2::ZERO, 0.0);
    draw_surroundings(&mut pen);

    let mut cafe = pen.at(CAFE, 0.0);
    draw_walls(&mut cafe);
    draw_room(&mut cafe);
    draw_terrace(&mut cafe);
    draw_parking(&mut pen.at(PARKING, 0.0));
}

fn draw_walls(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    let half = SIZE / 2.0;
    pen.block(Vec2::ZERO, 0.0, SIZE + 16.0, 1.6, CONCRETE);
    pen.floor(Vec2::ZERO, 2.0, SIZE, KITCHEN_TILES);

    // Wall at the back, with the shelves
    let wall = CREAM;
    pen.solid(at(0.0, half.y), at(SIZE.x + WALL_THICKNESS, WALL_THICKNESS));
    pen.block(
        at(0.0, half.y),
        0.0,
        at(SIZE.x + WALL_THICKNESS, WALL_THICKNESS),
        BACK_WALL_HEIGHT,
        wall,
    );
    pen.block(
        at(0.0, half.y - 0.6),
        2.0,
        at(SIZE.x - WALL_THICKNESS, WALL_THICKNESS),
        26.0,
        GREEN,
    );
    pen.block(
        at(0.0, half.y),
        BACK_WALL_HEIGHT,
        at(SIZE.x + 22.0, WALL_THICKNESS + 8.0),
        5.0,
        DARK_WOOD,
    );

    // The walls on the sides go down towards the camera. The right one has the second door.
    for (side, parts) in [
        (
            -1.0,
            [(75.0, 90.0, 74.0), (-5.0, 70.0, 54.0), (-78.0, 76.0, 34.0)],
        ),
        (
            1.0,
            [(85.0, 70.0, 74.0), (-62.0, 36.0, 54.0), (-98.0, 36.0, 34.0)],
        ),
    ] {
        for (y, length, height) in parts {
            let (center, size) = (at(side * half.x, y), at(WALL_THICKNESS, length));
            if height > 44.0 {
                pen.solid(center, size);
            } else {
                pen.low_solid(center, size);
            }
            pen.block(center, 0.0, size, height, wall);
            pen.block(center, 2.0, size + at(1.2, -2.0), height * 0.36, GREEN);
            pen.block(center, height, size + at(6.0, 2.0), 4.0, DARK_WOOD);
        }
    }

    // On both sides of the door, large windows with their glass broken
    for side in [-1.0, 1.0] {
        let length = (SIZE.x - DOOR_WIDTH) / 2.0;
        let center = at(side * (DOOR_WIDTH + length) / 2.0, -half.y);
        pen.low_solid(center, at(length + WALL_THICKNESS, WALL_THICKNESS));
        pen.block(
            center,
            0.0,
            at(length + WALL_THICKNESS, WALL_THICKNESS),
            FRONT_WALL_HEIGHT,
            GREEN,
        );
        pen.block(
            center,
            FRONT_WALL_HEIGHT,
            at(length + 16.0, WALL_THICKNESS + 5.0),
            4.0,
            DARK_WOOD,
        );
        for index in 0..6 {
            let x = center.x - 52.0 + index as f32 * 21.0;
            let height = 5.0 + 12.0 * random(index as f32, side);
            pen.taper(
                at(x, -half.y),
                FRONT_WALL_HEIGHT + 4.0,
                at(19.0, 1.5),
                at(3.0, 1.5),
                height,
                GLASS.shaded(3.0),
            );
        }
        // Door posts with a lantern each
        let post = at(side * DOOR_WIDTH / 2.0, -half.y);
        pen.block(post, 0.0, Vec2::splat(15.0), 52.0, DARK_WOOD);
        pen.drum(
            post,
            52.0,
            (8.0, 11.0),
            11.0,
            6,
            Paint {
                detail: 5.0,
                ..LAMP_LIGHT
            },
        );
        pen.drum(post, 63.0, (15.0, 3.0), 6.0, 6, METAL);
    }
    pen.floor(at(0.0, -half.y - 4.0), 2.4, at(84.0, 34.0), RED.shaded(0.7));

    draw_sign(&mut pen.at(at(0.0, half.y), 0.0));
}

/// The name of the café in neon lights, above the wall and facing the camera
fn draw_sign(pen: &mut Pen) {
    let columns = SIGN[0].len() as f32;
    let bottom = BACK_WALL_HEIGHT + 12.0;
    // The letters have a margin of one pixel around them
    let size = Vec2::new(columns + 2.0, SIGN.len() as f32 + 2.0) * SIGN_PIXEL;

    for x in [-0.42, 0.42] {
        let position = Vec2::new(x * size.x, 3.0);
        pen.block(position, BACK_WALL_HEIGHT, Vec2::splat(5.0), 16.0, METAL);
    }
    pen.block(
        Vec2::new(0.0, 3.0),
        bottom,
        Vec2::new(size.x, 5.0),
        size.y,
        METAL.shaded(0.7),
    );
    for (row, pixels) in SIGN.iter().enumerate() {
        // Neighbors make a single tube
        let mut column = 0;
        for tube in pixels.as_bytes().chunk_by(|a, b| a == b) {
            let length = tube.len() as f32;
            let x = (column as f32 + length / 2.0 - columns / 2.0) * SIGN_PIXEL;
            column += tube.len();
            if tube[0] != b'#' {
                continue;
            }
            pen.block(
                Vec2::new(x, -1.2),
                bottom + (SIGN.len() - row) as f32 * SIGN_PIXEL + 0.3,
                Vec2::new(length * SIGN_PIXEL - 0.6, 3.0),
                SIGN_PIXEL - 0.6,
                PINK_NEON,
            );
        }
    }
    pen.light(LightKind::Neon, Vec2::new(0.0, -46.0), bottom + 18.0);
}

/// The counter, the shelves and the tables
fn draw_room(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Counter, with the coffee machine and the cakes nobody will eat
    let counter = at(-70.0, 62.0);
    pen.low_solid(counter, at(190.0, 24.0));
    pen.block(counter, 2.0, at(188.0, 22.0), 26.0, DARK_WOOD);
    // Its end goes back to the wall: only the staff goes behind
    let end = at(16.0, 94.0);
    pen.low_solid(at(-80.0, 94.0), at(214.0, 44.0));
    pen.block(end, 2.0, at(20.0, 42.0), 26.0, DARK_WOOD);
    pen.block(end, 28.0, at(24.0, 42.0), 4.0, STONE.shaded(1.3));
    pen.block(counter, 28.0, at(194.0, 27.0), 4.0, STONE.shaded(1.3));
    for index in 0..7 {
        let x = counter.x - 78.0 + index as f32 * 26.0;
        pen.block(at(x, counter.y - 11.4), 5.0, at(20.0, 1.0), 19.0, WOOD);
    }
    let machine = counter + at(-62.0, 2.0);
    pen.block(machine, 32.0, at(34.0, 18.0), 18.0, STEEL);
    pen.block(machine + at(0.0, -9.4), 35.0, at(26.0, 1.0), 5.0, METAL);
    pen.drum(machine, 50.0, (12.0, 12.0), 4.0, 8, METAL);
    pen.effect(EffectKind::Steam, machine, 52.0, 0.35);
    let cakes = counter + at(38.0, 0.0);
    pen.block(cakes, 32.0, at(56.0, 18.0), 4.0, METAL);
    pen.block(cakes, 36.0, at(52.0, 14.0), 1.0, WARM_WINDOW);
    pen.block(cakes, 50.0, at(56.0, 18.0), 2.5, METAL);
    for (x, paint) in [(-16.0, RED), (0.0, CREAM), (16.0, DARK_WOOD)] {
        pen.drum(cakes + at(x, 0.0), 37.0, (11.0, 10.0), 6.0, 8, paint);
    }

    // Stools
    for (index, x) in [-140.0, -104.0, -68.0, -32.0].into_iter().enumerate() {
        let stool = at(x, 32.0);
        if index == 2 {
            let mut fallen = pen.tilted(
                stool + at(6.0, -14.0),
                7.0,
                Quat::from_rotation_y(FRAC_PI_2),
            );
            fallen.drum(Vec2::ZERO, -10.0, (3.5, 3.5), 18.0, 6, STEEL);
            fallen.drum(Vec2::ZERO, 8.0, (15.0, 15.0), 4.0, 8, RED);
            continue;
        }
        pen.drum(stool, 2.0, (13.0, 4.0), 3.0, 8, STEEL);
        pen.drum(stool, 5.0, (3.5, 3.5), 15.0, 6, STEEL);
        pen.drum(stool, 20.0, (15.0, 15.0), 4.0, 8, RED);
    }

    // Shelves full of bottles under the menu
    for bottom in [38.0, 54.0] {
        pen.block(at(-70.0, 108.0), bottom, at(180.0, 9.0), 2.0, WOOD);
        for index in 0..15 {
            if random(index as f32, bottom) < 0.2 {
                continue;
            }
            let position = at(-154.0 + index as f32 * 12.0, 108.0);
            let paint = [GREEN, RED, CREAM, BLUE, WOOD][index % 5].shaded(1.1);
            pen.drum(position, bottom + 2.0, (5.5, 3.0), 9.0, 6, paint);
        }
    }
    pen.block(at(98.0, 112.6), 32.0, at(92.0, 2.0), 32.0, METAL);
    pen.block(
        at(98.0, 111.2),
        34.0,
        at(86.0, 1.0),
        28.0,
        COLD_SCREEN.shaded(0.45),
    );
    for row in 0..3 {
        let bottom = 38.0 + row as f32 * 8.0;
        pen.block(at(84.0, 110.4), bottom, at(44.0, 1.0), 3.0, WARM_WINDOW);
        pen.block(at(128.0, 110.4), bottom, at(14.0, 1.0), 3.0, WARM_WINDOW);
    }

    // Fridge with the drinks
    let fridge = at(163.0, 96.0);
    pen.solid(fridge, at(34.0, 30.0));
    pen.block(fridge, 2.0, at(34.0, 30.0), 62.0, METAL);
    pen.block(
        fridge + at(0.0, -15.4),
        8.0,
        at(27.0, 1.0),
        50.0,
        COLD_SCREEN,
    );

    // Tables
    for (x, y, angle, is_fallen) in [
        (-100.0, -40.0, 0.2, false),
        (136.0, -84.0, -0.2, true),
        (128.0, 36.0, 1.2, false),
    ] {
        cafe_table(&mut pen.at(at(x, y), angle), is_fallen);
    }
    pen.light(LightKind::Room, at(-20.0, -10.0), 92.0);

    // The lamps hang over the counter from a rail between the walls
    pen.rod(
        Vec3::new(-190.0, 62.0, BACK_WALL_HEIGHT + 2.0),
        Vec3::new(190.0, 62.0, BACK_WALL_HEIGHT + 2.0),
        2.6,
        4,
        METAL,
    );
    for x in [-130.0, -70.0, -10.0, 60.0] {
        pen.rod(
            Vec3::new(x, 62.0, 64.0),
            Vec3::new(x, 62.0, 76.0),
            1.4,
            4,
            METAL,
        );
        pen.drum(at(x, 62.0), 56.0, (17.0, 5.0), 9.0, 8, RED);
        pen.drum(at(x, 62.0), 53.5, (8.0, 8.0), 3.0, 6, LAMP_LIGHT);
    }
}

/// A round table with two chairs
fn cafe_table(pen: &mut Pen, is_fallen: bool) {
    if is_fallen {
        pen.low_solid(Vec2::ZERO, Vec2::new(40.0, 20.0));
        let mut table = pen.tilted(Vec2::ZERO, 19.0, Quat::from_rotation_x(1.45));
        table.drum(Vec2::ZERO, 9.0, (40.0, 40.0), 3.0, 10, WOOD);
        table.drum(Vec2::ZERO, -14.0, (4.0, 4.0), 23.0, 6, METAL);
        fallen_chair(&mut pen.at(Vec2::new(-34.0, -20.0), 0.6));
        return;
    }
    pen.low_round_solid(Vec2::ZERO, 20.0);
    pen.drum(Vec2::ZERO, 1.5, (20.0, 5.0), 3.0, 8, METAL);
    pen.drum(Vec2::ZERO, 4.0, (4.0, 4.0), 20.0, 6, METAL);
    pen.drum(Vec2::ZERO, 24.0, (40.0, 40.0), 3.0, 10, WOOD);
    pen.drum(Vec2::new(-8.0, 4.0), 27.0, (5.0, 6.5), 5.0, 7, WHITE);
    pen.drum(Vec2::new(9.0, -5.0), 27.0, (5.0, 6.5), 5.0, 7, WHITE);
    for side in [-1.0, 1.0] {
        let mut chair = pen.at(
            Vec2::new(side * 32.0, 0.0),
            if side > 0.0 { 0.0 } else { PI },
        );
        for x in [-6.0, 6.0] {
            for y in [-6.0, 6.0] {
                chair.block(Vec2::new(x, y), 0.0, Vec2::splat(2.2), 15.0, METAL);
            }
        }
        chair.block(Vec2::ZERO, 15.0, Vec2::new(16.0, 16.0), 2.5, GREEN);
        chair.block(Vec2::new(7.0, 0.0), 17.5, Vec2::new(2.5, 16.0), 16.0, GREEN);
    }
}

/// In front of the café, under strings of lights
fn draw_terrace(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    let (width, depth) = (SIZE.x + 110.0, 190.0);
    let mut pen = pen.at(at(0.0, -SIZE.y / 2.0 - depth / 2.0 - 8.0), 0.0);
    pen.floor(Vec2::ZERO, 1.6, at(width, depth), TERRACE);

    for (x, y, angle, paint, is_open) in [
        (-150.0, 18.0, 0.1, RED, true),
        (146.0, 22.0, -0.2, RED, true),
        (-86.0, -58.0, 0.5, CREAM, false),
        (74.0, -62.0, -0.1, RED, true),
    ] {
        let mut place = pen.at(at(x, y), angle);
        cafe_table(&mut place, false);
        place.drum(Vec2::ZERO, 27.0, (3.5, 3.0), 45.0, 6, WOOD);
        if is_open {
            place.drum(Vec2::ZERO, 60.0, (84.0, 4.0), 17.0, 8, paint);
            place.drum(Vec2::ZERO, 57.0, (84.0, 84.0), 3.0, 8, paint.shaded(0.8));
        } else {
            place.drum(Vec2::ZERO, 40.0, (17.0, 5.0), 38.0, 8, paint);
        }
    }

    // Strings of lights between four posts
    let posts = [
        at(-width / 2.0 + 10.0, 84.0),
        at(-width / 2.0 + 10.0, -84.0),
        at(width / 2.0 - 10.0, -84.0),
        at(width / 2.0 - 10.0, 84.0),
    ];
    for post in posts {
        pen.low_round_solid(post, 5.0);
        pen.drum(post, 0.0, (5.0, 4.0), 74.0, 6, DARK_WOOD);
    }
    for pair in posts.windows(2) {
        let count = (pair[0].distance(pair[1]) / 34.0) as u32;
        let point = |index: u32| {
            let progress = index as f32 / count as f32;
            let sag = 4.0 * progress * (1.0 - progress) * 20.0;
            pair[0].lerp(pair[1], progress).extend(73.0 - sag)
        };
        for index in 0..count {
            pen.rod(point(index), point(index + 1), 1.0, 3, METAL);
            if index > 0 {
                let bulb = point(index);
                pen.drum(bulb.xy(), bulb.z - 5.0, (4.5, 2.0), 5.0, 5, LAMP_LIGHT);
            }
        }
    }
    pen.light(LightKind::Lantern, at(-120.0, -30.0), 74.0);
    pen.light(LightKind::Lantern, at(120.0, -30.0), 74.0);

    // Board with the menu of the day
    let mut board = pen.at(at(76.0, 74.0), 0.2);
    board.low_solid(Vec2::ZERO, at(26.0, 14.0));
    for y in [-1.0, 1.0] {
        board.rod(
            Vec3::new(-11.0, y * 7.0, 0.0),
            Vec3::new(-11.0, 0.0, 33.0),
            2.5,
            4,
            WOOD,
        );
        board.rod(
            Vec3::new(11.0, y * 7.0, 0.0),
            Vec3::new(11.0, 0.0, 33.0),
            2.5,
            4,
            WOOD,
        );
    }
    board
        .tilted(at(0.0, -5.0), 6.0, Quat::from_rotation_x(-0.2))
        .block(Vec2::ZERO, 0.0, at(23.0, 2.0), 25.0, RUBBER);
}

fn draw_surroundings(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    let (left, top) = (STREET_HALF_SIZE.x, -STREET_HALF_SIZE.y);
    let (right, bottom) = (ARENA_HALF_SIZE.x, -ARENA_HALF_SIZE.y);

    // A small square between the street and the café
    let size = at(660.0, 162.0);
    pen.floor(
        at(left + size.x / 2.0, top - 40.0),
        0.8,
        at(size.x, 80.0),
        TERRACE,
    );
    pen.floor(at(left + 125.0, -430.0), 0.8, at(250.0, 420.0), TERRACE);

    // Planters along the streets, with ways between them
    for (from, to) in [(250.0, 400.0), (520.0, 700.0)] {
        planter(pen, at(from, top - 18.0), at(to, top - 18.0));
    }
    for (from, to) in [(-262.0, -390.0), (-520.0, -650.0)] {
        planter(pen, at(left + 18.0, from), at(left + 18.0, to));
    }
    hedge(pen, at(left + 18.0, -770.0), at(left + 18.0, bottom));
    hedge(pen, at(left + 130.0, -742.0), at(385.0, -742.0));
    hedge(pen, at(926.0, -330.0), at(926.0, -660.0));

    // Statue of a coffee cup, the pride of the owner
    let mut cup = pen.at(at(300.0, -420.0), 0.0);
    cup.low_round_solid(Vec2::ZERO, 32.0);
    cup.drum(Vec2::ZERO, 0.0, (66.0, 60.0), 12.0, 10, STONE.shaded(1.2));
    cup.drum(Vec2::ZERO, 12.0, (34.0, 54.0), 4.0, 12, WHITE);
    cup.drum(Vec2::ZERO, 16.0, (26.0, 44.0), 30.0, 12, WHITE);
    cup.drum(Vec2::ZERO, 46.0, (38.0, 38.0), 0.6, 12, DARK_WOOD);
    for (from, to) in [
        (Vec3::new(19.0, 0.0, 40.0), Vec3::new(31.0, 0.0, 38.0)),
        (Vec3::new(31.0, 0.0, 39.0), Vec3::new(31.0, 0.0, 27.0)),
        (Vec3::new(31.0, 0.0, 28.0), Vec3::new(17.0, 0.0, 23.0)),
    ] {
        cup.rod(from, to, 5.0, 6, WHITE);
    }
    cup.effect(EffectKind::Steam, Vec2::ZERO, 46.0, 0.6);
    cup.light(LightKind::Lantern, at(0.0, -52.0), 60.0);

    for (x, y, size) in [
        (232.0, -720.0, 1.0),
        (330.0, -800.0, 1.1),
        (960.0, -790.0, 1.0),
        (590.0, -805.0, 0.9),
    ] {
        tree(&mut pen.at(at(x, y), x), size);
    }
    bench(&mut pen.at(at(334.0, -560.0), FRAC_PI_2));
    bench(&mut pen.at(at(300.0, -300.0), PI));
    trash_can(pen, at(334.0, -615.0));

    // Behind the café: dustbins and crates
    let mut dumpster = pen.at(at(738.0, -234.0), 0.05);
    dumpster.low_solid(Vec2::ZERO, at(74.0, 40.0));
    dumpster.taper(Vec2::ZERO, 5.0, at(68.0, 34.0), at(76.0, 42.0), 32.0, GREEN);
    dumpster
        .tilted(at(0.0, 20.0), 37.0, Quat::from_rotation_x(0.7))
        .block(at(0.0, -21.0), 0.0, at(76.0, 42.0), 3.0, METAL);
    for (x, y) in [(-52.0, -8.0), (50.0, 14.0), (58.0, -12.0)] {
        dumpster.boulder(
            at(x, y),
            -2.0,
            Vec3::new(24.0, 20.0, 20.0),
            RUBBER.shaded(2.0),
        );
    }
    for (x, y, bottom) in [
        (500.0, -258.0, 0.0),
        (526.0, -256.0, 0.0),
        (512.0, -258.0, 16.0),
    ] {
        pen.block(at(x, y), bottom, at(24.0, 18.0), 15.0, WOOD);
    }
    pen.low_solid(at(513.0, -257.0), at(52.0, 20.0));

    for index in 0..70 {
        let position = at(
            left + 40.0 + random(index as f32, 35.0) * (right - left - 60.0),
            bottom + 10.0 + random(index as f32, 36.0) * 120.0,
        );
        tuft(pen, position);
    }
}

/// A box of flowers between two points
fn planter(pen: &mut Pen, from: Vec2, to: Vec2) {
    let along = to - from;
    let length = along.length();
    let mut pen = pen.at((from + to) / 2.0, along.to_angle());
    let size = Vec2::new(length, 22.0);
    pen.low_solid(Vec2::ZERO, size);
    pen.block(Vec2::ZERO, 0.0, size, 17.0, DARK_WOOD);
    pen.block(Vec2::ZERO, 17.0, size - 5.0, 0.8, EARTH.as_plain());

    let count = (length / 17.0) as u32;
    for index in 0..count {
        let x = (index as f32 + 0.5) * length / count as f32 - length / 2.0;
        let width = 19.0 + 6.0 * random(x, from.y);
        pen.boulder(Vec2::new(x, 0.0), 14.0, Vec3::new(width, 18.0, 15.0), HEDGE);
        if index % 2 == 0 {
            let paint = if index % 4 == 0 { RED } else { CREAM };
            pen.drum(Vec2::new(x, -3.0), 27.0, (4.0, 8.0), 4.0, 5, paint);
        }
    }
}

fn draw_parking(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    pen.floor(at(10.0, 0.0), 0.8, at(400.0, 430.0), ASPHALT.shaded(1.15));
    // Its way to the street
    pen.floor(
        at(-60.0, 274.0),
        0.8,
        at(120.0, 120.0),
        ASPHALT.shaded(1.15),
    );

    // Parking spaces on both sides
    for index in 0..5 {
        let y = -180.0 + index as f32 * 84.0;
        for x in [-130.0, 150.0] {
            pen.floor(at(x, y), 1.4, at(120.0, 4.0), WHITE_MARKING);
        }
    }
    for x in [-190.0, 210.0] {
        for index in 0..4 {
            let y = -138.0 + index as f32 * 84.0;
            pen.block(at(x, y), 0.0, at(9.0, 50.0), 7.0, CONCRETE);
        }
    }

    vehicle::car(
        &mut pen.at(at(148.0, 114.0), PI + 0.03),
        BLUE,
        State::Parked,
    );
    vehicle::car(&mut pen.at(at(146.0, -54.0), PI - 0.05), RED, State::Parked);
    vehicle::car(&mut pen.at(at(-120.0, -138.0), 0.12), WHITE, State::Burnt);
    vehicle::car(&mut pen.at(at(20.0, -60.0), 1.1), YELLOW, State::Abandoned);

    // Drinks machines at the entrance
    for (y, paint) in [(172.0, RED), (212.0, BLUE)] {
        let mut machine = pen.at(at(-196.0, y), 0.0);
        machine.solid(Vec2::ZERO, at(28.0, 34.0));
        machine.block(Vec2::ZERO, 0.0, at(28.0, 34.0), 60.0, paint);
        machine.block(at(1.0, -17.2), 22.0, at(20.0, 1.0), 32.0, COLD_SCREEN);
        machine.block(at(14.4, 0.0), 14.0, at(1.0, 26.0), 40.0, COLD_SCREEN);
    }

    // Shopping trolley
    let mut trolley = pen.at(at(40.0, 150.0), 2.1);
    trolley.low_round_solid(Vec2::ZERO, 13.0);
    for bottom in [14.0, 21.0, 28.0] {
        for (center, size) in [
            (at(0.0, 9.0), at(32.0, 1.4)),
            (at(0.0, -9.0), at(32.0, 1.4)),
            (at(16.0, 0.0), at(1.4, 18.0)),
            (at(-16.0, 0.0), at(1.4, 18.0)),
        ] {
            trolley.block(center, bottom, size, 1.6, STEEL);
        }
    }
    trolley.block(Vec2::ZERO, 12.0, at(32.0, 18.0), 1.4, STEEL);
    for (x, y) in [(-14.0, -8.0), (14.0, -8.0), (-14.0, 8.0), (14.0, 8.0)] {
        trolley.block(at(x, y), 0.0, at(3.0, 2.0), 30.0, STEEL);
    }

    super::street::street_lamp(
        &mut pen.at(at(10.0, -212.0), FRAC_PI_2),
        LightKind::StreetLamp,
    );
}
