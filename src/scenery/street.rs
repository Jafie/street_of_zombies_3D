//! What the districts have in common: the grass, the crossroads and everything left on the roads.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::blueprint::{random, Blueprint, EffectKind, LightKind, Pen};
use super::palette::*;
use super::vehicle::{self, State};

/// Half the width of the road going away from the camera
const VERTICAL_ROAD_HALF_WIDTH: f32 = 110.0;
/// Half the width of the road going from left to right
const HORIZONTAL_ROAD_HALF_WIDTH: f32 = 105.0;
const SIDEWALK_WIDTH: f32 = 44.0;
/// Where the districts begin, on each side of the roads
pub const STREET_HALF_SIZE: Vec2 = Vec2::new(
    VERTICAL_ROAD_HALF_WIDTH + SIDEWALK_WIDTH,
    HORIZONTAL_ROAD_HALF_WIDTH + SIDEWALK_WIDTH,
);
/// The roads fade in the fog before their end
const ROAD_HALF_LENGTH: f32 = 2600.0;

// Every layer is a little above the previous one, so they never flicker through each other
const ROAD_HEIGHT: f32 = 0.5;
const MARKING_HEIGHT: f32 = 1.1;
const COVER_HEIGHT: f32 = 1.4;
const SIDEWALK_HEIGHT: f32 = 2.4;

const CROSSWALK_DEPTH: f32 = 46.0;
const DASH_LENGTH: f32 = 30.0;
const DASH_PERIOD: f32 = 62.0;
/// Length of the dashes between the lanes: they are too small to be seen further
const LANES_LENGTH: f32 = 1500.0;

const LAMP_HEIGHT: f32 = 158.0;
const LAMP_ARM_LENGTH: f32 = 52.0;

pub fn draw(blueprint: &mut Blueprint) {
    let mut pen = blueprint.at(Vec2::ZERO, 0.0);
    pen.floor(Vec2::ZERO, 0.0, Vec2::splat(2.0 * ROAD_HALF_LENGTH), GRASS);

    draw_roads(&mut pen);
    draw_sidewalks(&mut pen);
    draw_markings(&mut pen);
    draw_vehicles(&mut pen);
    draw_lamps(&mut pen);
    draw_traffic_lights(&mut pen);
    draw_furniture(&mut pen);
}

fn draw_roads(pen: &mut Pen) {
    let vertical = Vec2::new(2.0 * VERTICAL_ROAD_HALF_WIDTH, 2.0 * ROAD_HALF_LENGTH);
    let horizontal = Vec2::new(2.0 * ROAD_HALF_LENGTH, 2.0 * HORIZONTAL_ROAD_HALF_WIDTH);
    pen.floor(Vec2::ZERO, ROAD_HEIGHT, vertical, ASPHALT);
    pen.floor(Vec2::ZERO, ROAD_HEIGHT + 0.2, horizontal, ASPHALT);

    // Repaired in some places, with a manhole that steams next to it
    for (x, y, width, depth) in [
        (-52.0, -330.0, 84.0, 120.0),
        (62.0, 470.0, 70.0, 150.0),
        (-640.0, 40.0, 190.0, 66.0),
        (520.0, 52.0, 150.0, 60.0),
        (1060.0, -46.0, 120.0, 76.0),
        (-1120.0, -50.0, 170.0, 58.0),
    ] {
        let patch = Vec2::new(width, depth);
        pen.floor(Vec2::new(x, y), 0.95, patch, ASPHALT.shaded(0.78));
    }
    for (x, y) in [
        (-40.0, -160.0),
        (300.0, 26.0),
        (-560.0, -26.0),
        (30.0, 620.0),
    ] {
        let position = Vec2::new(x, y);
        pen.round_floor(position, COVER_HEIGHT, 30.0, METAL.shaded(1.5));
        pen.round_floor(position, COVER_HEIGHT + 0.3, 23.0, METAL);
        pen.effect(EffectKind::Steam, position, 2.0, 1.0);
    }

    // Skid marks, up to the cars that made them
    for (x, y, angle, length) in [
        (170.0, -30.0, -0.12, 240.0),
        (-250.0, 58.0, 0.06, 260.0),
        (56.0, -300.0, 1.45, 220.0),
        (40.0, 300.0, 1.75, 240.0),
    ] {
        let mut skid = pen.at(Vec2::new(x, y), angle);
        for side in [-19.0, 19.0] {
            let size = Vec2::new(length, 7.0);
            skid.floor(
                Vec2::new(0.0, side),
                COVER_HEIGHT,
                size,
                ASPHALT.shaded(0.5),
            );
        }
    }
}

fn draw_sidewalks(pen: &mut Pen) {
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            let quarter = Vec2::new(x, y);
            let corner = quarter * STREET_HALF_SIZE;
            let along_x = ROAD_HALF_LENGTH - STREET_HALF_SIZE.x + SIDEWALK_WIDTH;
            let along_y = ROAD_HALF_LENGTH - STREET_HALF_SIZE.y;
            let half_width = SIDEWALK_WIDTH / 2.0;

            let horizontal =
                corner + quarter * Vec2::new(along_x / 2.0 - SIDEWALK_WIDTH, -half_width);
            let vertical = corner + quarter * Vec2::new(-half_width, along_y / 2.0);
            pen.floor(
                horizontal,
                SIDEWALK_HEIGHT,
                Vec2::new(along_x, SIDEWALK_WIDTH),
                SIDEWALK,
            );
            pen.floor(
                vertical,
                SIDEWALK_HEIGHT,
                Vec2::new(SIDEWALK_WIDTH, along_y),
                SIDEWALK,
            );

            // Curbs on the side of the road
            let curb = SIDEWALK.shaded(1.25).as_plain();
            let curb_corner = corner - quarter * SIDEWALK_WIDTH;
            pen.block(
                curb_corner + quarter * Vec2::new(along_x / 2.0, 0.0),
                0.0,
                Vec2::new(along_x + 5.0, 5.0),
                SIDEWALK_HEIGHT + 0.6,
                curb,
            );
            pen.block(
                curb_corner + quarter * Vec2::new(0.0, (along_y + SIDEWALK_WIDTH) / 2.0),
                0.0,
                Vec2::new(5.0, along_y + SIDEWALK_WIDTH - 5.0),
                SIDEWALK_HEIGHT + 0.6,
                curb,
            );
        }
    }
}

/// Paint the four arms of the crossroads
fn draw_markings(pen: &mut Pen) {
    for (angle, start, half_width) in [
        (0.0, VERTICAL_ROAD_HALF_WIDTH, HORIZONTAL_ROAD_HALF_WIDTH),
        (
            FRAC_PI_2,
            HORIZONTAL_ROAD_HALF_WIDTH,
            VERTICAL_ROAD_HALF_WIDTH,
        ),
        (PI, VERTICAL_ROAD_HALF_WIDTH, HORIZONTAL_ROAD_HALF_WIDTH),
        (
            -FRAC_PI_2,
            HORIZONTAL_ROAD_HALF_WIDTH,
            VERTICAL_ROAD_HALF_WIDTH,
        ),
    ] {
        // Each arm goes along x
        let mut arm = pen.at(Vec2::ZERO, angle);
        let mut line = |x: f32, y: f32, length: f32, width: f32, paint: Paint| {
            arm.floor(
                Vec2::new(x, y),
                MARKING_HEIGHT,
                Vec2::new(length, width),
                paint,
            );
        };

        // Crosswalk
        let stripes = 11;
        let period = 2.0 * half_width / stripes as f32;
        for index in 0..stripes {
            let x = start + 8.0 + CROSSWALK_DEPTH / 2.0;
            let y = -half_width + (index as f32 + 0.5) * period;
            line(x, y, CROSSWALK_DEPTH, period * 0.56, WHITE_MARKING);
        }

        // Stop line, on the side of those who arrive
        let lines_start = start + CROSSWALK_DEPTH + 24.0;
        line(
            lines_start,
            half_width / 2.0,
            7.0,
            half_width - 8.0,
            WHITE_MARKING,
        );

        // Double yellow line in the middle, and a line on both edges
        let length = ROAD_HALF_LENGTH - lines_start;
        let middle = lines_start + length / 2.0;
        for y in [-4.0, 4.0] {
            line(middle, y, length, 3.4, YELLOW_MARKING);
        }
        for y in [8.0 - half_width, half_width - 8.0] {
            line(middle, y, length, 2.4, WHITE_MARKING);
        }

        // Dashes between the lanes
        for index in 0..(LANES_LENGTH / DASH_PERIOD) as u32 {
            let x = lines_start + 34.0 + index as f32 * DASH_PERIOD;
            for y in [-half_width / 2.0, half_width / 2.0] {
                line(x, y, DASH_LENGTH, 4.0, WHITE_MARKING);
            }
        }

        // An arrow in each lane before the stop line
        for y in [half_width * 0.26, half_width * 0.75] {
            let tip = Vec2::new(lines_start + 60.0, y);
            arm.floor(
                tip + Vec2::X * 24.0,
                MARKING_HEIGHT,
                Vec2::new(44.0, 4.5),
                WHITE_MARKING,
            );
            for side in [-1.0, 1.0] {
                arm.at(tip + Vec2::new(6.0, side * 5.0), side * 0.7).floor(
                    Vec2::ZERO,
                    MARKING_HEIGHT,
                    Vec2::new(20.0, 4.5),
                    WHITE_MARKING,
                );
            }
        }
    }
}

/// The crossroads itself stays free: this is where the game starts
fn draw_vehicles(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Away from the camera
    vehicle::car(&mut pen.at(at(74.0, 392.0), 1.85), RED, State::Burning);
    vehicle::car(&mut pen.at(at(-74.0, 484.0), -1.5), BLUE, State::Abandoned);
    vehicle::bus(&mut pen.at(at(30.0, 756.0), 1.25));
    // Towards the camera
    vehicle::taxi(&mut pen.at(at(66.0, -470.0), 1.35), State::Abandoned);
    vehicle::car(&mut pen.at(at(-46.0, -600.0), 0.5), GREEN, State::Burnt);
    vehicle::car(
        &mut pen.at(at(38.0, -782.0), -1.7),
        CREAM,
        State::Overturned,
    );
    // On the left
    vehicle::car(&mut pen.at(at(-430.0, 62.0), 0.18), CREAM, State::Abandoned);
    vehicle::car(&mut pen.at(at(-735.0, -34.0), 2.6), BLUE, State::Burning);
    vehicle::van(&mut pen.at(at(-960.0, 46.0), 0.1), WHITE, true);
    vehicle::car(&mut pen.at(at(-1215.0, -56.0), 3.3), RED, State::Overturned);
    // On the right
    vehicle::police_car(&mut pen.at(at(440.0, -46.0), 2.75));
    vehicle::car(&mut pen.at(at(692.0, 16.0), 0.1), GREEN, State::Burnt);
    vehicle::van(&mut pen.at(at(905.0, -40.0), 3.5), CREAM, false);
    vehicle::car(&mut pen.at(at(1165.0, 40.0), -0.45), RED, State::Burning);
}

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

fn draw_lamps(pen: &mut Pen) {
    let (side_x, side_y) = (
        VERTICAL_ROAD_HALF_WIDTH + 12.0,
        HORIZONTAL_ROAD_HALF_WIDTH + 12.0,
    );
    let (left, right, up, down) = (PI, 0.0, FRAC_PI_2, -FRAC_PI_2);

    // On alternate sides of the roads, each one lighting the road
    for (x, y, angle, kind) in [
        (-side_x, 205.0, right, LightKind::StreetLamp),
        (side_x, 330.0, left, LightKind::StreetLamp),
        (-side_x, 640.0, right, LightKind::BrokenLamp),
        (side_x, -205.0, left, LightKind::StreetLamp),
        (-side_x, -400.0, right, LightKind::StreetLamp),
        (side_x, -660.0, left, LightKind::StreetLamp),
        (-290.0, side_y, down, LightKind::StreetLamp),
        (-620.0, -side_y, up, LightKind::BrokenLamp),
        (-850.0, side_y, down, LightKind::StreetLamp),
        (-1290.0, -side_y, up, LightKind::StreetLamp),
        (330.0, -side_y, up, LightKind::StreetLamp),
        (590.0, side_y, down, LightKind::StreetLamp),
        (1020.0, side_y, down, LightKind::BrokenLamp),
        (1290.0, -side_y, up, LightKind::StreetLamp),
    ] {
        street_lamp(&mut pen.at(Vec2::new(x, y), angle), kind);
    }
}

/// At the four corners of the crossroads, all blinking
fn draw_traffic_lights(pen: &mut Pen) {
    for quarter in 0..4 {
        let angle = quarter as f32 * FRAC_PI_2;
        let corner = Vec2::from_angle(angle + FRAC_PI_2 / 2.0).signum();
        let position = corner
            * Vec2::new(
                VERTICAL_ROAD_HALF_WIDTH + 14.0,
                HORIZONTAL_ROAD_HALF_WIDTH + 14.0,
            );
        // The arm goes over the road
        let mut pen = pen.at(position, angle + PI);

        pen.low_round_solid(Vec2::ZERO, 6.0);
        pen.drum(Vec2::ZERO, 0.0, (12.0, 9.0), 8.0, 6, METAL);
        pen.drum(Vec2::ZERO, 8.0, (5.5, 5.0), 108.0, 6, METAL);
        pen.rod(
            Vec3::new(0.0, 0.0, 113.0),
            Vec3::new(62.0, 0.0, 117.0),
            4.0,
            6,
            METAL,
        );
        for (x, bottom) in [(58.0, 90.0), (0.0, 62.0)] {
            pen.block(
                Vec2::new(x, -4.0),
                bottom,
                Vec2::new(11.0, 9.0),
                31.0,
                YELLOW.shaded(0.75),
            );
            for (index, paint) in [GREEN.shaded(0.5), WARNING_LIGHT, RED.shaded(0.45)]
                .into_iter()
                .enumerate()
            {
                for y in [-9.0, 1.0] {
                    pen.block(
                        Vec2::new(x, y),
                        bottom + 2.5 + index as f32 * 9.5,
                        Vec2::new(7.0, 1.5),
                        7.0,
                        paint,
                    );
                }
            }
        }
    }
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

fn draw_furniture(pen: &mut Pen) {
    let at = |x: f32, y: f32| Vec2::new(x, y);

    // Around the wrecks
    for (x, y) in [
        (310.0, -10.0),
        (326.0, -52.0),
        (318.0, 34.0),
        (-300.0, 8.0),
        (-318.0, 44.0),
        (-24.0, 330.0),
        (12.0, 318.0),
        (-20.0, -372.0),
        (20.0, -384.0),
        (1010.0, 12.0),
        (1022.0, 60.0),
        (-880.0, -30.0),
    ] {
        traffic_cone(pen, at(x, y));
    }
    barrier(&mut pen.at(at(268.0, 62.0), 1.35), 92.0);
    barrier(&mut pen.at(at(-275.0, -62.0), 1.75), 92.0);
    barrier(&mut pen.at(at(-66.0, 262.0), 0.2), 84.0);

    // Bus stop
    let mut stop = pen.at(at(760.0, 147.0), 0.0);
    stop.solid(at(0.0, 8.0), at(120.0, 7.0));
    stop.low_solid(at(0.0, -5.0), at(70.0, 12.0));
    for x in [-58.0, 58.0] {
        stop.block(at(x, 9.0), 0.0, at(4.0, 4.0), 66.0, METAL);
        stop.block(at(x, -2.0), 8.0, at(2.0, 24.0), 46.0, GLASS.shaded(2.2));
    }
    stop.block(at(0.0, 9.0), 10.0, at(112.0, 1.5), 48.0, GLASS.shaded(1.8));
    stop.block(at(0.0, -1.0), 66.0, at(128.0, 34.0), 4.0, METAL);
    stop.block(at(0.0, -5.0), 13.0, at(66.0, 11.0), 3.0, WOOD);
    stop.block(at(43.0, 7.0), 14.0, at(26.0, 2.5), 40.0, COLD_SCREEN);

    // Hydrants, one of them broken by a car
    for (x, y) in [(137.0, 480.0), (-250.0, -132.0), (1130.0, 134.0)] {
        let position = at(x, y);
        pen.low_round_solid(position, 7.0);
        pen.drum(position, 2.0, (13.0, 10.0), 18.0, 8, RED);
        pen.drum(position, 20.0, (12.0, 4.0), 6.0, 8, RED);
        pen.block(position, 12.0, at(18.0, 5.0), 5.0, STEEL);
    }

    for (x, y) in [
        (138.0, 235.0),
        (-138.0, -300.0),
        (-560.0, 134.0),
        (380.0, -136.0),
        (-138.0, 470.0),
    ] {
        trash_can(pen, at(x, y));
    }
    bench(&mut pen.at(at(-700.0, 139.0), 0.0));
    bench(&mut pen.at(at(140.0, -330.0), -FRAC_PI_2));

    // Mailbox
    let mut mailbox = pen.at(at(-139.0, 345.0), 0.0);
    mailbox.low_solid(Vec2::ZERO, Vec2::splat(18.0));
    mailbox.block(Vec2::ZERO, 2.0, at(17.0, 16.0), 26.0, BLUE);
    mailbox.taper(Vec2::ZERO, 28.0, at(17.0, 16.0), at(17.0, 8.0), 7.0, BLUE);

    // Leaves of paper blown by the wind
    for index in 0..70 {
        let position = at(
            (random(index as f32, 1.0) - 0.5) * 2700.0,
            (random(index as f32, 2.0) - 0.5) * 1600.0,
        );
        let is_on_street =
            position.x.abs() < STREET_HALF_SIZE.x || position.y.abs() < STREET_HALF_SIZE.y;
        if is_on_street {
            let turn = random(index as f32, 3.0) * PI;
            let paint = if index % 3 == 0 {
                WOOD
            } else {
                WHITE.shaded(0.8)
            };
            pen.at(position, turn)
                .floor(Vec2::ZERO, 2.9, at(9.0, 6.5), paint);
        }
    }
}
