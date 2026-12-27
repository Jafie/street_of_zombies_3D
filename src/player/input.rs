//! Control of the player: ZQSD to move, the mouse to aim, its left button to fire. In a mobile browser,
//! a stick to move and another one to fire: see `touch.rs`.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::combat::{fire_weapon, Aim, Faction, Weapon, PROJECTILE_HEIGHT};
use crate::game::{GameSet, GameState};
use crate::math::{ground_to_world, world_to_ground};
use crate::mobile::Device;
use crate::model::ModelAssets;
use crate::physics::Movement;
use crate::player::touch::{read_touches_system, TouchControls};
use crate::player::Player;

/// The keys that move the player, and where to.
///
/// A `KeyCode` is the position of a key, named after what it types on a QWERTY keyboard. These four
/// are WASD on QWERTY, ZQSD on AZERTY, and the same place on every other layout.
const MOVE_KEYS: [(KeyCode, Vec2); 4] = [
    (KeyCode::KeyW, Vec2::Y),
    (KeyCode::KeyA, Vec2::NEG_X),
    (KeyCode::KeyS, Vec2::NEG_Y),
    (KeyCode::KeyD, Vec2::X),
];
pub const FIRE_BUTTON: MouseButton = MouseButton::Left;
/// Closer than this to the player, the cursor does not change the aim: it would spin around
const MINIMUM_AIM_DISTANCE: f32 = 5.0;
/// How far from the player the fire stick aims, in pixels of the window. Any distance gives the same
/// direction.
const STICK_AIM_DISTANCE: f32 = 50.0;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<TouchControls>().add_systems(
        Update,
        // Aim first: a shot leaves towards the current position of the cursor
        (
            read_touches_system.run_if(resource_equals(Device::Mobile)),
            aim_input_system,
            fire_input_system,
            movement_input_system,
        )
            .chain()
            .in_set(GameSet::Input)
            .run_if(in_state(GameState::Playing)),
    );
}

/// Aim where the fire stick is pushed, or else at the mouse cursor. Without any of them, keep the last
/// aim.
fn aim_input_system(
    touch_controls: Res<TouchControls>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut player: Query<(&Transform, &mut Aim), With<Player>>,
) {
    let (Ok(window), Ok((camera, camera_transform)), Ok((transform, mut aim))) =
        (window.single(), camera.single(), player.single_mut())
    else {
        return;
    };

    let player_position = world_to_ground(transform.translation);

    let target = match touch_controls.fire_direction() {
        Some(direction) => stick_target(camera, camera_transform, player_position, direction),
        None => window.cursor_position(),
    };
    let direction = target
        .and_then(|target| camera.viewport_to_world(camera_transform, target).ok())
        .and_then(|ray| aim_direction(ray, player_position));
    if let Some(direction) = direction {
        aim.0 = direction;
    }
}

/// The point of the window at which the fire stick aims: next to the player, in the direction in which
/// it is pushed on the screen.
///
/// The camera looks at the ground from the side, so the same direction on the ground looks a little
/// different. The bullets shall go where the thumb shows.
fn stick_target(
    camera: &Camera,
    camera_transform: &GlobalTransform,
    player_position: Vec2,
    direction: Vec2,
) -> Option<Vec2> {
    let gun = ground_to_world(player_position, PROJECTILE_HEIGHT);
    let gun = camera.world_to_viewport(camera_transform, gun).ok()?;

    // In the window, y goes down
    Some(gun + Vec2::new(direction.x, -direction.y) * STICK_AIM_DISTANCE)
}

/// The direction from the player to what the cursor points at, of length 1.
///
/// The cursor points at the height of the projectiles, not at the ground, so they pass right
/// through it on the screen.
///
/// # Arguments
///
/// * `cursor_ray` - The line of sight going through the cursor
fn aim_direction(cursor_ray: Ray3d, player_position: Vec2) -> Option<Vec2> {
    let target = cursor_ray
        .plane_intersection_point(Vec3::Y * PROJECTILE_HEIGHT, InfinitePlane3d::new(Vec3::Y))?;
    let to_target = world_to_ground(target) - player_position;

    (to_target.length() > MINIMUM_AIM_DISTANCE).then(|| to_target.normalize())
}

/// Fire while the left mouse button or the fire stick is held, reload while it is released (except the
/// weapons that cannot be).
///
/// Weapons start empty, so reloading on release is what makes the first shot of the mouse possible.
fn fire_input_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    touch_controls: Res<TouchControls>,
    mut player: Query<(&Transform, &Aim, &Faction, &mut Weapon), With<Player>>,
) {
    let Ok((transform, aim, faction, mut weapon)) = player.single_mut() else {
        return;
    };

    let is_stick_held = touch_controls.fire_direction().is_some();
    // Nobody lifts their thumb to reload: it can stay on the stick for a whole game, from the tap which
    // starts it
    if is_stick_held && weapon.amo() == 0 {
        weapon.reload();
    }

    if mouse_input.pressed(FIRE_BUTTON) || is_stick_held {
        fire_weapon(
            &mut commands,
            &models,
            &mut weapon,
            time.delta_secs(),
            *faction,
            world_to_ground(transform.translation),
            aim.0,
        );
    } else {
        weapon.release_trigger(time.delta_secs());
    }
}

/// Move the player along the pressed keys or the stick, and stop when there is none
fn movement_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    touch_controls: Res<TouchControls>,
    mut player: Query<&mut Movement, With<Player>>,
) {
    let Ok(mut movement) = player.single_mut() else {
        return;
    };

    match direction_from_keys(&keyboard_input).or(touch_controls.move_direction()) {
        Some(direction) => movement.start_moving(direction),
        None => movement.stop(),
    }
}

/// The direction requested by the move keys. Always of length 1, so the player is as fast in
/// diagonal. `None` when no key is pressed, or when the pressed keys cancel each other.
fn direction_from_keys(keyboard_input: &ButtonInput<KeyCode>) -> Option<Vec2> {
    MOVE_KEYS
        .into_iter()
        .filter(|(key, _)| keyboard_input.pressed(*key))
        .map(|(_, direction)| direction)
        .sum::<Vec2>()
        .try_normalize()
}

#[cfg(test)]
mod tests {
    use bevy::camera::{CameraProjection, RenderTargetInfo};

    use super::*;

    fn direction_with(keys: &[KeyCode]) -> Option<Vec2> {
        let mut keyboard_input = ButtonInput::default();
        for key in keys {
            keyboard_input.press(*key);
        }
        direction_from_keys(&keyboard_input)
    }

    /// Aim from a player position, with the cursor over a point at the height of the projectiles
    fn aim_at(target: Vec2, player_position: Vec2) -> Option<Vec2> {
        let camera = Vec3::new(30., 500., 480.);
        let target = ground_to_world(target, PROJECTILE_HEIGHT);
        let ray = Ray3d::new(camera, Dir3::new(target - camera).unwrap());

        aim_direction(ray, player_position)
    }

    #[test]
    fn no_move_key_gives_no_direction() {
        assert_eq!(direction_with(&[]), None);
        assert_eq!(direction_with(&[KeyCode::Space, KeyCode::ArrowUp]), None);
    }

    #[test]
    fn each_key_moves_its_own_way() {
        assert_eq!(direction_with(&[KeyCode::KeyW]), Some(Vec2::Y));
        assert_eq!(direction_with(&[KeyCode::KeyA]), Some(Vec2::NEG_X));
        assert_eq!(direction_with(&[KeyCode::KeyS]), Some(Vec2::NEG_Y));
        assert_eq!(direction_with(&[KeyCode::KeyD]), Some(Vec2::X));
    }

    #[test]
    fn diagonal_is_as_fast_as_a_straight_line() {
        let direction = direction_with(&[KeyCode::KeyW, KeyCode::KeyD]).unwrap();

        assert!((direction.length() - 1.).abs() < 1e-5);
        assert!(direction.x > 0. && direction.x == direction.y);
    }

    #[test]
    fn opposite_keys_cancel_each_other() {
        assert_eq!(direction_with(&[KeyCode::KeyA, KeyCode::KeyD]), None);
        assert_eq!(
            direction_with(&[KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyS]),
            Some(Vec2::NEG_Y)
        );
    }

    #[test]
    fn player_aims_at_the_cursor() {
        let player = Vec2::new(100., -50.);

        for direction in [Vec2::X, Vec2::NEG_Y, Vec2::new(-0.6, 0.8)] {
            for distance in [20., 200.] {
                let aim = aim_at(player + direction * distance, player).unwrap();
                assert!(aim.distance(direction) < 1e-3, "{aim} for {direction}");
            }
        }
    }

    #[test]
    fn bullets_go_where_the_stick_is_pushed_on_the_screen() {
        const SCREEN: UVec2 = UVec2::new(844, 390);
        let projection = PerspectiveProjection {
            aspect_ratio: SCREEN.x as f32 / SCREEN.y as f32,
            ..Default::default()
        };
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: SCREEN,
            scale_factor: 1.,
        });
        let camera_transform = GlobalTransform::from(
            Transform::from_xyz(0., 500., 480.).looking_at(Vec3::ZERO, Vec3::Y),
        );
        // In the middle of the screen, and away from it like next to the borders of the arena
        for player in [Vec2::ZERO, Vec2::new(-250., 120.)] {
            let on_screen = |position| {
                camera
                    .world_to_viewport(
                        &camera_transform,
                        ground_to_world(position, PROJECTILE_HEIGHT),
                    )
                    .unwrap()
            };

            for push in [
                Vec2::X,
                Vec2::NEG_Y,
                Vec2::new(0.6, 0.8),
                Vec2::new(-0.8, 0.6),
            ] {
                let target = stick_target(&camera, &camera_transform, player, push).unwrap();
                let ray = camera.viewport_to_world(&camera_transform, target).unwrap();
                let aim = aim_direction(ray, player).unwrap();

                let flight = on_screen(player + aim * 100.) - on_screen(player);
                let flight = Vec2::new(flight.x, -flight.y).normalize();
                assert!(flight.distance(push) < 1e-2, "{flight} for {push}");
            }
        }
    }

    #[test]
    fn cursor_over_the_player_does_not_change_the_aim() {
        assert_eq!(aim_at(Vec2::new(1., 1.), Vec2::ZERO), None);
    }

    #[test]
    fn cursor_over_the_sky_does_not_change_the_aim() {
        let ray = Ray3d::new(Vec3::Y * 500., Dir3::new(Vec3::new(0., 0.1, -1.)).unwrap());

        assert_eq!(aim_direction(ray, Vec2::ZERO), None);
    }
}
