//! The camera: it looks down on the street from behind the player, and follows them.

use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use crate::game::GameSet;
use crate::math::{ground_to_world, world_to_ground};
use crate::player::Player;

/// Position of the camera relative to the point it looks at
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 500.0, 480.0);
/// How far the camera follows the player away from the center of the arena: at 0 it stays still, at
/// 1 the player is always in the middle. In between, most of the arena stays in sight.
const FOLLOW_RATIO: Vec2 = Vec2::new(0.35, 0.4);
/// How fast the camera catches up with the player
const FOLLOW_DECAY_RATE: f32 = 4.0;
/// Beyond the last building of the scenery
const VIEW_DISTANCE: f32 = 4000.0;

/// Color of the sky, in which the fog blends the far end of the street
const NIGHT_COLOR: Color = Color::srgb(0.045, 0.055, 0.10);
const FOG_START: f32 = 850.0;
const FOG_END: f32 = 1900.0;

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(NIGHT_COLOR))
        .add_systems(Startup, spawn_camera_system)
        .add_systems(Update, follow_player_system.in_set(GameSet::Presentation));
}

/// The ground position the camera looks at
#[derive(Component, Default)]
struct CameraFocus(Vec2);

impl CameraFocus {
    /// Move towards the player, a little closer every frame
    fn follow(&mut self, player_position: Vec2, delta_secs: f32) {
        self.0.smooth_nudge(
            &(player_position * FOLLOW_RATIO),
            FOLLOW_DECAY_RATE,
            delta_secs,
        );
    }

    fn camera_translation(&self) -> Vec3 {
        ground_to_world(self.0, 0.0) + CAMERA_OFFSET
    }
}

fn spawn_camera_system(mut commands: Commands) {
    let focus = CameraFocus::default();

    commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            near: 1.0,
            far: VIEW_DISTANCE,
            ..Default::default()
        }),
        Transform::from_translation(focus.camera_translation()).looking_at(Vec3::ZERO, Vec3::Y),
        focus,
        // Makes the projectiles, the windows and the street lamps glow
        Bloom::NATURAL,
        DistanceFog {
            color: NIGHT_COLOR,
            falloff: FogFalloff::Linear {
                start: FOG_START,
                end: FOG_END,
            },
            ..Default::default()
        },
    ));
}

/// Follow the player. Without a player, on the title and game over screens, the camera stays where
/// it is.
fn follow_player_system(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<CameraFocus>)>,
    camera: Single<(&mut CameraFocus, &mut Transform)>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let (mut focus, mut camera_transform) = camera.into_inner();

    focus.follow(
        world_to_ground(player_transform.translation),
        time.delta_secs(),
    );
    camera_transform.translation = focus.camera_translation();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_goes_part_of_the_way_to_the_player() {
        let mut focus = CameraFocus::default();
        focus.follow(Vec2::new(400., -200.), 1000.);

        assert!(focus.0.distance(Vec2::new(400., -200.) * FOLLOW_RATIO) < 0.01);
    }

    #[test]
    fn camera_catches_up_progressively() {
        let mut focus = CameraFocus::default();
        focus.follow(Vec2::new(400., 0.), 0.1);

        assert!(focus.0.x > 0.);
        assert!(focus.0.x < 400. * FOLLOW_RATIO.x);
    }
}
