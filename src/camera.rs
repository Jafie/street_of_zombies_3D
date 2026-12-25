//! The camera: it looks down on the street from behind the player, and scrolls with them. It comes
//! closer when they turn into a zombie.

use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use crate::game::{GameSet, GameState, ARENA_HALF_SIZE};
use crate::math::{ground_to_world, world_to_ground};
use crate::player::{Player, Transformation};

/// Position of the camera relative to the point it looks at
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 500.0, 480.0);
/// The same at the end of the zoom: closer and lower, in front of their face
const ZOOMED_OFFSET: Vec3 = Vec3::new(0.0, 62.0, 150.0);
/// Height of the point it then looks at
const ZOOMED_FOCUS_HEIGHT: f32 = 30.0;
const ZOOM_IN_SECS: f32 = 1.1;
const ZOOM_OUT_SECS: f32 = 2.0;
/// The camera stops at these distances from the borders of the arena, to not show too much of what
/// is behind them. On the sides, and at the top of the arena.
const SIDE_MARGIN: f32 = 400.0;
const TOP_MARGIN: f32 = 290.0;
/// At the bottom of the arena. Smaller, because the camera sees less on its own side.
const BOTTOM_MARGIN: f32 = 190.0;
/// How fast the camera catches up with the player
const FOLLOW_DECAY_RATE: f32 = 5.0;
/// Beyond the last building of the scenery
const VIEW_DISTANCE: f32 = 4000.0;

/// Color of the night, in which the fog blends whatever is far away
const NIGHT_COLOR: Color = Color::srgb(0.055, 0.07, 0.125);
const FOG_START: f32 = 720.0;
const FOG_END: f32 = 1750.0;

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(NIGHT_COLOR))
        .add_systems(Startup, spawn_camera_system)
        .add_systems(OnEnter(GameState::Playing), reset_zoom_system)
        .add_systems(Update, follow_player_system.in_set(GameSet::Presentation));
}

/// What the camera looks at
#[derive(Component, Default)]
struct CameraFocus {
    /// On the ground
    position: Vec2,
    /// From 0 to 1 at the end of the zoom
    zoom: f32,
}

impl CameraFocus {
    /// Move towards the player, a little closer every frame
    fn follow(&mut self, player_position: Vec2, delta_secs: f32) {
        self.position.smooth_nudge(
            &Self::best_for(player_position),
            FOLLOW_DECAY_RATE,
            delta_secs,
        );
    }

    /// Where to look to have the player in the middle, or as close to it as the borders allow
    fn best_for(player_position: Vec2) -> Vec2 {
        player_position.clamp(
            Vec2::new(SIDE_MARGIN, BOTTOM_MARGIN) - ARENA_HALF_SIZE,
            ARENA_HALF_SIZE - Vec2::new(SIDE_MARGIN, TOP_MARGIN),
        )
    }

    /// Zoom in, or back out, a little more every frame
    fn update_zoom(&mut self, is_zooming_in: bool, delta_secs: f32) {
        let step = if is_zooming_in {
            delta_secs / ZOOM_IN_SECS
        } else {
            -delta_secs / ZOOM_OUT_SECS
        };
        self.zoom = (self.zoom + step).clamp(0., 1.);
    }

    /// Where the camera is. Zoomed in, the player is in the middle, even next to the borders.
    fn camera_transform(&self, player_position: Vec2) -> Transform {
        let zoom = EaseFunction::SmootherStep.sample_clamped(self.zoom);
        let target = ground_to_world(
            self.position.lerp(player_position, zoom),
            ZOOMED_FOCUS_HEIGHT * zoom,
        );
        let offset = CAMERA_OFFSET.lerp(ZOOMED_OFFSET, zoom);

        Transform::from_translation(target + offset).looking_at(target, Vec3::Y)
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
        focus.camera_transform(Vec2::ZERO),
        focus,
        // Makes the projectiles, the windows, the street lamps and the fires glow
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

/// Follow the player, even once they are a zombie. Without a player, on the title screen, the camera
/// stays where it is.
fn follow_player_system(
    time: Res<Time>,
    player: Query<(&Transform, Has<Transformation>), With<Player>>,
    camera: Single<(&mut CameraFocus, &mut Transform), Without<Player>>,
) {
    let Ok((player_transform, is_transforming)) = player.single() else {
        return;
    };
    let player_position = world_to_ground(player_transform.translation);
    let (mut focus, mut camera_transform) = camera.into_inner();

    focus.follow(player_position, time.delta_secs());
    focus.update_zoom(is_transforming, time.delta_secs());
    *camera_transform = focus.camera_transform(player_position);
}

/// A new game can start in the middle of the zoom
fn reset_zoom_system(mut focus: Single<&mut CameraFocus>) {
    focus.zoom = 0.;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_goes_to_the_player() {
        let mut focus = CameraFocus::default();
        focus.follow(Vec2::new(700., -300.), 1000.);

        assert!(focus.position.distance(Vec2::new(700., -300.)) < 0.01);
    }

    #[test]
    fn camera_stops_before_the_borders() {
        for corner in [Vec2::ONE, Vec2::NEG_ONE] {
            let mut focus = CameraFocus::default();
            focus.follow(corner * ARENA_HALF_SIZE, 1000.);

            assert!(focus.position.abs().cmplt(ARENA_HALF_SIZE - 100.).all());
        }
    }

    #[test]
    fn camera_catches_up_progressively() {
        let mut focus = CameraFocus::default();
        focus.follow(Vec2::new(400., 0.), 0.1);

        assert!(focus.position.x > 0.);
        assert!(focus.position.x < 400.);
    }

    #[test]
    fn zoom_brings_the_camera_next_to_the_player_and_back() {
        // In a corner, where the camera does not follow the player to the end
        let player = -ARENA_HALF_SIZE;
        let mut focus = CameraFocus::default();
        focus.follow(player, 1000.);
        let start = focus.camera_transform(player);
        assert_eq!(
            start.translation,
            ground_to_world(focus.position, 0.) + CAMERA_OFFSET
        );

        focus.update_zoom(true, ZOOM_IN_SECS);
        let close = focus.camera_transform(player);
        assert!(close.translation.distance(ground_to_world(player, 0.)) < 200.);

        focus.update_zoom(false, ZOOM_OUT_SECS);
        assert_eq!(focus.camera_transform(player), start);
    }
}
