//! The vehicles left on the roads. They all head along x before being turned.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::blueprint::{LightKind, Pen};
use super::palette::*;

/// What happened to a car
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Parked,
    /// Left in a hurry, with its lights on
    Abandoned,
    Burning,
    /// Burnt a while ago
    Burnt,
    /// Lying on its roof
    Overturned,
}

/// Length and width of a car
const CAR_SIZE: Vec2 = Vec2::new(122.0, 54.0);
const CAR_HEIGHT: f32 = 47.0;
const WHEEL_DIAMETER: f32 = 22.0;

pub fn car(pen: &mut Pen, paint: Paint, state: State) {
    pen.solid(Vec2::ZERO, CAR_SIZE - 6.0);
    let is_burnt = matches!(state, State::Burning | State::Burnt);
    if is_burnt {
        pen.stain(Vec2::new(4.0, 0.0), 1.2, Vec2::new(190.0, 120.0), ASH);
    }

    if state == State::Overturned {
        let on_the_roof = Quat::from_rotation_x(PI - 0.06);
        car_model(
            &mut pen.tilted(Vec2::ZERO, CAR_HEIGHT, on_the_roof),
            paint,
            state,
        );
        debris(pen, 86.0, GLASS.shaded(3.0));
    } else {
        car_model(pen, paint, state);
    }

    if state == State::Burning {
        pen.fire(Vec2::new(38.0, 4.0), 24.0, 1.0);
        pen.block(
            Vec2::new(40.0, 0.0),
            26.5,
            Vec2::new(28.0, 34.0),
            1.5,
            EMBERS,
        );
    }
}

fn car_model(pen: &mut Pen, paint: Paint, state: State) {
    let is_burnt = matches!(state, State::Burning | State::Burnt);
    let paint = if is_burnt { CHARRED.shaded(1.5) } else { paint };
    let glass = if is_burnt { CHARRED } else { GLASS };
    let body = Vec2::new(CAR_SIZE.x, CAR_SIZE.y - 4.0);

    // Sills, body, bonnet and boot slightly narrower at their top
    pen.block(Vec2::ZERO, 7.0, body, 9.0, paint.shaded(0.75));
    pen.taper(
        Vec2::ZERO,
        16.0,
        body,
        body - Vec2::new(6.0, 5.0),
        11.0,
        paint,
    );
    // Cabin: the windows, then the pillars and the roof over them
    let (cabin, roof) = (Vec2::new(70.0, 45.0), Vec2::new(44.0, 38.0));
    let center = Vec2::new(-7.0, 0.0);
    pen.taper(center, 27.0, cabin, roof, 17.0, glass);
    pen.block(center, 44.0, roof + 2.0, 3.0, paint);
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            let corner = Vec2::new(x, y);
            pen.rod(
                (center + corner * cabin / 2.0).extend(27.0),
                (center + corner * roof / 2.0).extend(45.0),
                3.4,
                4,
                paint,
            );
            wheel(
                pen,
                Vec2::new(x * 36.0, y * (CAR_SIZE.y / 2.0 - 4.0)),
                WHEEL_DIAMETER,
                is_burnt,
            );
        }
        // Middle pillar
        pen.rod(
            (center + Vec2::new(-2.0, x * cabin.y / 2.0)).extend(27.0),
            (center + Vec2::new(-2.0, x * roof.y / 2.0)).extend(45.0),
            3.0,
            4,
            paint,
        );
        pen.block(
            Vec2::new(x * CAR_SIZE.x / 2.0, 0.0),
            8.0,
            Vec2::new(5.0, body.y - 4.0),
            7.0,
            METAL,
        );
    }

    let (front, back) = match state {
        State::Abandoned | State::Overturned => (HEADLIGHT, TAIL_LIGHT),
        State::Parked => (WHITE.shaded(0.6), RED.shaded(0.6)),
        State::Burning | State::Burnt => (CHARRED, CHARRED),
    };
    for y in [-17.0, 17.0] {
        pen.block(
            Vec2::new(CAR_SIZE.x / 2.0 - 1.0, y),
            18.0,
            Vec2::new(3.0, 10.0),
            5.0,
            front,
        );
        pen.block(
            Vec2::new(1.0 - CAR_SIZE.x / 2.0, y),
            18.0,
            Vec2::new(3.0, 10.0),
            5.0,
            back,
        );
    }
}

/// A wheel on the left or on the right of a vehicle going along x
pub fn wheel(pen: &mut Pen, center: Vec2, diameter: f32, is_burnt: bool) {
    // The tyres are the first thing to burn
    let diameter = if is_burnt { diameter * 0.75 } else { diameter };
    let height = diameter / 2.0;
    let outside = Vec2::new(0.0, 5.0f32.copysign(center.y));
    let rod = |pen: &mut Pen, length: f32, diameter: f32, paint: Paint| {
        pen.rod(
            (center - outside * length).extend(height),
            (center + outside * length).extend(height),
            diameter,
            9,
            paint,
        );
    };
    rod(pen, 1.0, diameter, RUBBER);
    rod(
        pen,
        1.12,
        diameter * 0.55,
        if is_burnt { RUST } else { STEEL },
    );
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

pub fn taxi(pen: &mut Pen, state: State) {
    car(pen, YELLOW, state);
    let sign = Paint {
        detail: 1.6,
        ..WARM_WINDOW
    };
    pen.block(Vec2::new(-7.0, 0.0), 47.0, Vec2::new(8.0, 20.0), 6.0, sign);
    for y in [-1.0, 1.0] {
        for index in 0..8 {
            let x = -44.0 + index as f32 * 11.0;
            pen.block(
                Vec2::new(x, y * 24.6),
                20.0,
                Vec2::new(5.5, 1.0),
                4.0,
                METAL,
            );
        }
    }
}

/// With its lights still flashing
pub fn police_car(pen: &mut Pen) {
    car(pen, WHITE, State::Abandoned);
    for x in [-1.0, 1.0] {
        pen.block(
            Vec2::new(x * 47.0 - 2.0, 0.0),
            26.8,
            Vec2::new(24.0, 45.0),
            1.0,
            BLUE.shaded(0.6),
        );
    }
    pen.block(Vec2::new(-7.0, 0.0), 47.0, Vec2::new(8.0, 34.0), 2.5, METAL);
    let blink = |red, green, blue| Paint {
        red,
        green,
        blue,
        ..WARNING_LIGHT
    };
    pen.block(
        Vec2::new(-7.0, -10.0),
        49.5,
        Vec2::new(7.0, 13.0),
        5.0,
        blink(1.0, 0.05, 0.05),
    );
    pen.block(
        Vec2::new(-7.0, 10.0),
        49.5,
        Vec2::new(7.0, 13.0),
        5.0,
        blink(0.08, 0.2, 1.0),
    );
    pen.light(LightKind::Police, Vec2::new(-7.0, 0.0), 78.0);
}

/// A delivery van, or an ambulance with a cross
pub fn van(pen: &mut Pen, paint: Paint, is_ambulance: bool) {
    let size = Vec2::new(150.0, 62.0);
    pen.solid(Vec2::ZERO, size - 6.0);

    pen.block(Vec2::ZERO, 8.0, size, 10.0, METAL);
    // Load, then the cabin in front
    pen.block(
        Vec2::new(-20.0, 0.0),
        18.0,
        Vec2::new(108.0, 60.0),
        54.0,
        paint,
    );
    pen.block(
        Vec2::new(54.0, 0.0),
        18.0,
        Vec2::new(40.0, 58.0),
        16.0,
        paint,
    );
    pen.taper(
        Vec2::new(48.0, 0.0),
        34.0,
        Vec2::new(30.0, 56.0),
        Vec2::new(14.0, 50.0),
        20.0,
        GLASS,
    );
    pen.block(
        Vec2::new(41.0, 0.0),
        54.0,
        Vec2::new(18.0, 52.0),
        4.0,
        paint,
    );
    for y in [-1.0, 1.0] {
        for x in [-44.0, 48.0] {
            wheel(pen, Vec2::new(x, y * 28.0), 25.0, false);
        }
        pen.block(
            Vec2::new(75.0, y * 20.0),
            20.0,
            Vec2::new(3.0, 11.0),
            6.0,
            HEADLIGHT,
        );
        pen.block(
            Vec2::new(-20.0, y * 30.4),
            34.0,
            Vec2::new(100.0, 1.0),
            7.0,
            if is_ambulance { RED } else { paint.shaded(0.6) },
        );
    }
    // Doors open at the back
    for y in [-1.0, 1.0] {
        pen.at(Vec2::new(-74.0, y * 30.0), y * 0.6).block(
            Vec2::new(-13.0, 0.0),
            18.0,
            Vec2::new(26.0, 2.0),
            50.0,
            paint.shaded(0.85),
        );
    }
    pen.block(
        Vec2::new(-73.8, 0.0),
        20.0,
        Vec2::new(1.0, 54.0),
        49.0,
        if is_ambulance { WARM_WINDOW } else { RUBBER },
    );
    if is_ambulance {
        pen.block(Vec2::new(-20.0, 0.0), 72.0, Vec2::new(38.0, 12.0), 1.0, RED);
        pen.block(Vec2::new(-20.0, 0.0), 72.2, Vec2::new(12.0, 38.0), 1.0, RED);
        pen.block(
            Vec2::new(38.0, 0.0),
            58.0,
            Vec2::new(7.0, 34.0),
            5.0,
            WARNING_LIGHT,
        );
    }
}

/// A city bus, stopped across the road
pub fn bus(pen: &mut Pen) {
    let size = Vec2::new(270.0, 68.0);
    pen.solid(Vec2::ZERO, size - 6.0);

    pen.block(Vec2::ZERO, 9.0, size, 11.0, METAL);
    pen.block(Vec2::ZERO, 20.0, size, 18.0, RED);
    pen.block(Vec2::ZERO, 38.0, size - 3.0, 24.0, GLASS);
    pen.block(Vec2::ZERO, 62.0, size, 14.0, RED);
    pen.block(Vec2::ZERO, 31.0, size + 0.8, 3.0, CREAM);
    // Pillars between the windows, a few of them still lit
    for index in 0..9 {
        let x = -128.0 + index as f32 * 32.0;
        for y in [-1.0, 1.0] {
            pen.block(Vec2::new(x, y * 33.2), 38.0, Vec2::new(5.0, 2.0), 24.0, RED);
            if index % 3 == 1 {
                pen.block(
                    Vec2::new(x + 16.0, y * 32.6),
                    41.0,
                    Vec2::new(25.0, 1.2),
                    18.0,
                    WARM_WINDOW.shaded(0.8),
                );
            }
        }
    }
    // On the roof
    for x in [-80.0, 10.0, 88.0] {
        pen.block(
            Vec2::new(x, 0.0),
            76.0,
            Vec2::new(44.0, 34.0),
            6.0,
            CREAM.shaded(0.75),
        );
    }
    for y in [-1.0, 1.0] {
        for x in [-88.0, 84.0] {
            wheel(pen, Vec2::new(x, y * 31.0), 28.0, false);
        }
        pen.block(
            Vec2::new(135.0, y * 24.0),
            24.0,
            Vec2::new(2.0, 11.0),
            7.0,
            HEADLIGHT,
        );
    }
    pen.block(
        Vec2::new(135.4, 0.0),
        64.0,
        Vec2::new(1.5, 42.0),
        9.0,
        Paint {
            detail: 2.5,
            ..LAMP_LIGHT
        },
    );
    debris(pen, 160.0, GLASS.shaded(2.5));
}
