//! The stick which moves the player, in the bottom left corner of a mobile browser. It is see-through:
//! the zombies also come from there. `player/touch.rs` reads the fingers.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::prelude::*;

use crate::game::{GameSet, GameState};
use crate::mobile::Device;
use crate::player::{TouchControls, STICK_CENTER, STICK_RADIUS};

const KNOB_RADIUS: f32 = 42.0;
const EDGE_WIDTH: f32 = 3.0;
/// The arrows around the knob
const ARROW_SIZE: f32 = 14.0;
/// From the center of the stick
const ARROW_DISTANCE: f32 = 74.0;

const BASE_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
const EDGE_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);
const KNOB_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Startup,
        spawn_stick_system.run_if(resource_equals(Device::Mobile)),
    )
    .add_systems(OnEnter(GameState::Playing), show_stick_system)
    .add_systems(OnExit(GameState::Playing), hide_stick_system)
    .add_systems(Update, move_knob_system.in_set(GameSet::Presentation));
}

/// Marks the disc in which the knob moves
#[derive(Component)]
struct Stick;

/// Marks the part under the thumb
#[derive(Component)]
struct StickKnob;

fn spawn_stick_system(mut commands: Commands) {
    commands
        .spawn((
            Stick,
            Node {
                left: Val::Px(STICK_CENTER.x - STICK_RADIUS),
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
        .with_children(|stick| {
            for quarter in 0..4 {
                stick.spawn(arrow(quarter as f32 * FRAC_PI_2));
            }
            stick.spawn((
                StickKnob,
                disc_node(KNOB_RADIUS),
                UiTransform::default(),
                BackgroundColor(KNOB_COLOR),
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

fn show_stick_system(mut stick: Single<&mut Visibility, With<Stick>>) {
    **stick = Visibility::Inherited;
}

fn hide_stick_system(mut stick: Single<&mut Visibility, With<Stick>>) {
    **stick = Visibility::Hidden;
}

/// Keep the knob under the thumb, and bring it back to the center once released
fn move_knob_system(
    controls: Res<TouchControls>,
    mut knob: Single<&mut UiTransform, With<StickKnob>>,
) {
    let position = controls.stick_push() * STICK_RADIUS;
    let translation = Val2::px(position.x, -position.y);
    // Only write changes, so the stick is not laid out again every frame
    if knob.translation != translation {
        knob.translation = translation;
    }
}
