//! Animation of the characters: they turn towards where they aim or head, swing their limbs while they
//! walk, and the zombies climb out of the ground.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::combat::Aim;
use crate::game::GameSet;
use crate::math::{facing_rotation, world_to_ground};
use crate::physics::Movement;

/// Distance walked during a full cycle, one step of each leg, by a character of normal size
const STRIDE_LENGTH: f32 = 95.0;
/// How fast the limbs start swinging, and come back to rest
const SWING_DECAY_RATE: f32 = 14.0;
/// How fast a character turns towards its direction
const TURN_DECAY_RATE: f32 = 16.0;
/// Time a character takes to climb out of the ground
pub const RISE_DURATION_SECS: f32 = 0.7;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            face_direction_system,
            (advance_walk_system, swing_limbs_system).chain(),
            rise_from_ground_system,
        )
            .in_set(GameSet::Presentation),
    );
}

/// Turns a character towards its aim, or else its direction, and swings its limbs while it moves
#[derive(Component)]
pub struct WalkAnimation {
    /// Position at the last frame, to know how far the character walked since
    last_position: Vec2,
    /// Progress in the walking cycle, in radians
    phase: f32,
    /// From 0 when standing still to 1 when walking
    strength: f32,
    /// Distance walked during a full cycle
    stride_length: f32,
}

impl WalkAnimation {
    /// A new animation, for a character spawned at `position`. One twice as large, of `size` 2, has
    /// legs twice as long.
    pub fn new(position: Vec2, size: f32) -> Self {
        WalkAnimation {
            last_position: position,
            phase: 0.,
            strength: 0.,
            stride_length: STRIDE_LENGTH * size,
        }
    }

    /// Move the cycle by the distance walked since the last call, so the feet don't slide
    /// whatever the speed
    fn advance(&mut self, position: Vec2, delta_secs: f32) {
        let distance = position.distance(self.last_position);
        self.last_position = position;
        self.phase = (self.phase + distance / self.stride_length * TAU) % TAU;

        let target_strength: f32 = if distance > 0. { 1. } else { 0. };
        self.strength
            .smooth_nudge(&target_strength, SWING_DECAY_RATE, delta_secs);
    }

    /// Where the limbs are in their swing, from -1 (back) to 1 (front)
    fn swing(&self) -> f32 {
        self.phase.sin() * self.strength
    }
}

/// An arm or a leg, turning around its joint
#[derive(Component, Debug, Clone, Copy)]
pub struct Limb {
    /// Rotation while standing still
    pub rest: Quat,
    /// Angle reached at the front of the swing, in radians. Limbs of opposite signs alternate.
    pub swing_angle: f32,
}

impl Limb {
    fn rotation(&self, swing: f32) -> Quat {
        self.rest * Quat::from_rotation_x(self.swing_angle * swing)
    }
}

/// Lifts a model from below the ground up to it, once, when it appears
#[derive(Component)]
pub struct RiseFromGround {
    /// How deep the model starts
    depth: f32,
    elapsed_secs: f32,
}

impl RiseFromGround {
    pub fn new(depth: f32) -> Self {
        RiseFromGround {
            depth,
            elapsed_secs: 0.,
        }
    }

    fn update(&mut self, delta_secs: f32) {
        self.elapsed_secs += delta_secs;
    }

    fn is_finished(&self) -> bool {
        self.elapsed_secs >= RISE_DURATION_SECS
    }

    /// Height of the model: negative below the ground, 0 once it is out
    fn height(&self) -> f32 {
        let progress = (self.elapsed_secs / RISE_DURATION_SECS).min(1.);
        -self.depth * (1. - progress).powi(2)
    }
}

fn face_direction_system(
    time: Res<Time>,
    mut query: Query<(&Movement, Option<&Aim>, &mut Transform), With<WalkAnimation>>,
) {
    for (movement, aim, mut transform) in query.iter_mut() {
        let direction = aim.map_or(movement.direction(), |aim| aim.0);
        transform.rotation.smooth_nudge(
            &facing_rotation(direction),
            TURN_DECAY_RATE,
            time.delta_secs(),
        );
    }
}

fn advance_walk_system(time: Res<Time>, mut query: Query<(&Transform, &mut WalkAnimation)>) {
    for (transform, mut animation) in query.iter_mut() {
        animation.advance(world_to_ground(transform.translation), time.delta_secs());
    }
}

fn swing_limbs_system(
    characters: Query<(Entity, &WalkAnimation)>,
    children: Query<&Children>,
    mut limbs: Query<(&Limb, &mut Transform)>,
) {
    for (character, animation) in characters.iter() {
        for part in children.iter_descendants(character) {
            if let Ok((limb, mut transform)) = limbs.get_mut(part) {
                transform.rotation = limb.rotation(animation.swing());
            }
        }
    }
}

fn rise_from_ground_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut RiseFromGround, &mut Transform)>,
) {
    for (entity, mut rise, mut transform) in query.iter_mut() {
        rise.update(time.delta_secs());
        transform.translation.y = rise.height();

        if rise.is_finished() {
            commands.entity(entity).remove::<RiseFromGround>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_swing_while_walking() {
        let mut animation = WalkAnimation::new(Vec2::ZERO, 1.);
        animation.advance(Vec2::new(STRIDE_LENGTH / 4., 0.), 10.);

        // A quarter of the cycle: the limbs are at the end of their swing
        assert!((animation.swing() - 1.).abs() < 1e-3);
    }

    #[test]
    fn limbs_come_back_to_rest_when_standing() {
        let position = Vec2::new(STRIDE_LENGTH / 4., 0.);
        let mut animation = WalkAnimation::new(Vec2::ZERO, 1.);
        animation.advance(position, 10.);
        animation.advance(position, 10.);

        assert!(animation.swing().abs() < 1e-3);
    }

    #[test]
    fn walk_cycle_depends_on_distance_not_on_time() {
        let mut slow = WalkAnimation::new(Vec2::ZERO, 1.);
        let mut fast = WalkAnimation::new(Vec2::ZERO, 1.);
        slow.advance(Vec2::new(5., 0.), 0.1);
        slow.advance(Vec2::new(10., 0.), 0.1);
        fast.advance(Vec2::new(10., 0.), 0.1);

        assert!((slow.phase - fast.phase).abs() < 1e-5);
    }

    #[test]
    fn large_character_takes_longer_steps() {
        let mut normal = WalkAnimation::new(Vec2::ZERO, 1.);
        let mut large = WalkAnimation::new(Vec2::ZERO, 1.5);
        normal.advance(Vec2::new(10., 0.), 0.1);
        large.advance(Vec2::new(15., 0.), 0.1);

        assert!((normal.phase - large.phase).abs() < 1e-5);
    }

    #[test]
    fn opposite_limbs_alternate() {
        let left = Limb {
            rest: Quat::IDENTITY,
            swing_angle: 0.5,
        };
        let right = Limb {
            swing_angle: -0.5,
            ..left
        };

        assert!(left.rotation(1.).angle_between(right.rotation(-1.)) < 1e-3);
        assert!(left.rotation(1.).angle_between(right.rotation(1.)) > 0.9);
    }

    #[test]
    fn model_rises_up_to_the_ground() {
        let mut rise = RiseFromGround::new(60.);
        assert_eq!(rise.height(), -60.);
        assert!(!rise.is_finished());

        rise.update(RISE_DURATION_SECS / 2.);
        assert!(rise.height() > -60. && rise.height() < 0.);

        rise.update(RISE_DURATION_SECS);
        assert_eq!(rise.height(), 0.);
        assert!(rise.is_finished());
    }
}
