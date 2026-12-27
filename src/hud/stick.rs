//! The sticks of a mobile browser, in the bottom corners: the left one moves the player, the right one
//! fires. They are see-through: the zombies also come from there. `player/touch.rs` reads the fingers.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::prelude::*;

use crate::game::{GameSet, GameState};
use crate::mobile::Device;
use crate::player::{Stick, TouchControls, STICK_CENTER, STICK_RADIUS};

const KNOB_RADIUS: f32 = 42.0;
const EDGE_WIDTH: f32 = 3.0;
/// The arrows around the knob
const ARROW_SIZE: f32 = 14.0;
/// From the center of the stick
const ARROW_DISTANCE: f32 = 74.0;

const BASE_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
const EDGE_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);
const MOVE_KNOB_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);
/// Red, like the dot to aim with on a computer
const FIRE_KNOB_COLOR: Color = Color::srgba(1.0, 0.15, 0.1, 0.4);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Startup,
        spawn_sticks_system.run_if(resource_equals(Device::Mobile)),
    )
    .add_systems(OnEnter(GameState::Playing), show_sticks_system)
    .add_systems(OnExit(GameState::Playing), hide_sticks_system)
    .add_systems(Update, move_knobs_system.in_set(GameSet::Presentation));
}

/// Marks the disc in which a knob moves
#[derive(Component)]
struct StickBase;

fn spawn_sticks_system(mut commands: Commands) {
    let from_side = Val::Px(STICK_CENTER.x - STICK_RADIUS);

    spawn_stick(
        &mut commands,
        Stick::Move,
        from_side,
        Val::Auto,
        MOVE_KNOB_COLOR,
    );
    spawn_stick(
        &mut commands,
        Stick::Fire,
        Val::Auto,
        from_side,
        FIRE_KNOB_COLOR,
    );
}

/// # Arguments
///
/// * `left`, `right` - Distance to the side of the window, `Val::Auto` for the other side
fn spawn_stick(commands: &mut Commands, stick: Stick, left: Val, right: Val, knob_color: Color) {
    commands
        .spawn((
            StickBase,
            Node {
                left,
                right,
                bottom: Val::Px(STICK_CENTER.y - STICK_RADIUS),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..disc_node(STICK_RADIUS)
            },
            BackgroundColor(BASE_COLOR),
            BorderColor::all(EDGE_COLOR),
            // Hidden from the start: the game opens on the title screen
            Visibility::Hidden,
        ))
        .with_children(|base| {
            for quarter in 0..4 {
                base.spawn(arrow(quarter as f32 * FRAC_PI_2));
            }
            // The knob, under the thumb
            base.spawn((
                stick,
                disc_node(KNOB_RADIUS),
                UiTransform::default(),
                BackgroundColor(knob_color),
                BorderColor::all(EDGE_COLOR),
            ));
        });
}

/// Without a position, it is in the center of the stick, like the arrows
fn disc_node(radius: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Px(2.0 * radius),
        height: Val::Px(2.0 * radius),
        border: UiRect::all(Val::Px(EDGE_WIDTH)),
        border_radius: BorderRadius::MAX,
        ..Default::default()
    }
}

/// An arrow pointing away from the center: two sides of a square standing on its corner.
///
/// # Arguments
///
/// * `angle` - Where it is and what it points at, clockwise from the right
fn arrow(angle: f32) -> impl Bundle {
    let position = Vec2::from_angle(angle) * ARROW_DISTANCE;

    (
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(ARROW_SIZE),
            height: Val::Px(ARROW_SIZE),
            border: UiRect {
                top: Val::Px(EDGE_WIDTH),
                right: Val::Px(EDGE_WIDTH),
                ..Default::default()
            },
            ..Default::default()
        },
        UiTransform {
            translation: Val2::px(position.x, position.y),
            // The corner between both sides is at the top right
            rotation: Rot2::radians(angle + FRAC_PI_4),
            ..Default::default()
        },
        BorderColor::all(EDGE_COLOR),
    )
}

fn show_sticks_system(mut sticks: Query<&mut Visibility, With<StickBase>>) {
    for mut visibility in &mut sticks {
        *visibility = Visibility::Inherited;
    }
}

fn hide_sticks_system(mut sticks: Query<&mut Visibility, With<StickBase>>) {
    for mut visibility in &mut sticks {
        *visibility = Visibility::Hidden;
    }
}

/// Keep the knobs under the thumbs, and bring them back to the center once released
fn move_knobs_system(controls: Res<TouchControls>, mut knobs: Query<(&Stick, &mut UiTransform)>) {
    for (stick, mut transform) in &mut knobs {
        let position = controls.push(*stick) * STICK_RADIUS;
        let translation = Val2::px(position.x, -position.y);
        // Only write changes, so the sticks are not laid out again every frame
        if transform.translation != translation {
            transform.translation = translation;
        }
    }
}
