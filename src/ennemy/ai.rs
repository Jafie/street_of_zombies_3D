//! Ennemy behavior: wander around the spawn position and shoot all the time.

use bevy::prelude::*;

use crate::combat::{fire_weapon, Faction, Weapon};
use crate::game::{is_outside_arena, GameSet};
use crate::math::world_to_ground;
use crate::model::ModelAssets;
use crate::physics::Movement;

/// Distance from its spawn position at which an ennemy turns back
const MAXIMUM_WANDER_DISTANCE: f32 = 300.0;
/// Time between two reloads of an ennemy weapon, in seconds
const RELOAD_COOLDOWN_SECS: f32 = 2.5;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        // Turn back first: the attack is aimed in the direction the ennemy now heads
        (turn_back_system, attack_system)
            .chain()
            .in_set(GameSet::Behavior),
    );
}

/// Keeps an ennemy close to where it spawned
#[derive(Component)]
pub(super) struct Wander {
    origin: Vec2,
}

impl Wander {
    pub(super) fn new(origin: Vec2) -> Self {
        Wander { origin }
    }

    /// True when the ennemy shall head back: it is going too far from its origin, or is about to
    /// leave the play area.
    ///
    /// An ennemy already on its way back keeps going. Without this, one still too far a frame
    /// after turning back would turn again, and spin on the spot.
    fn should_turn_back(&self, position: Vec2, direction: Vec2) -> bool {
        let from_origin = position - self.origin;
        let is_going_too_far =
            from_origin.length() > MAXIMUM_WANDER_DISTANCE && from_origin.dot(direction) > 0.;

        is_going_too_far || is_outside_arena(position + direction)
    }
}

/// Reloads an ennemy weapon at a fixed interval, whether it fired or not
#[derive(Component, Default)]
pub(super) struct ReloadCooldown {
    elapsed: f32,
}

impl ReloadCooldown {
    /// Let time pass. True when the weapon shall be reloaded.
    fn tick(&mut self, delta_secs: f32) -> bool {
        self.elapsed += delta_secs;

        if self.elapsed > RELOAD_COOLDOWN_SECS {
            self.elapsed = 0.;
            return true;
        }

        false
    }
}

fn turn_back_system(mut query: Query<(&Wander, &Transform, &mut Movement)>) {
    for (wander, transform, mut movement) in query.iter_mut() {
        if wander.should_turn_back(world_to_ground(transform.translation), movement.direction()) {
            movement.reverse();
        }
    }
}

fn attack_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    mut query: Query<(
        &Transform,
        &Movement,
        &Faction,
        &mut Weapon,
        &mut ReloadCooldown,
    )>,
) {
    for (transform, movement, faction, mut weapon, mut reload_cooldown) in query.iter_mut() {
        fire_weapon(
            &mut commands,
            &models,
            &mut weapon,
            time.delta_secs(),
            *faction,
            world_to_ground(transform.translation),
            movement.direction(),
        );

        if reload_cooldown.tick(time.delta_secs()) {
            weapon.reload();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ennemy_near_origin_keeps_heading() {
        let wander = Wander::new(Vec2::new(15., 20.));

        assert!(!wander.should_turn_back(Vec2::new(60., 40.), Vec2::X));
    }

    #[test]
    fn ennemy_far_from_origin_turns_back() {
        let wander = Wander::new(Vec2::new(-150., 0.));

        assert!(wander.should_turn_back(Vec2::new(200., 0.), Vec2::X));
    }

    #[test]
    fn ennemy_far_from_origin_but_coming_back_keeps_heading() {
        let wander = Wander::new(Vec2::new(-150., 0.));

        assert!(!wander.should_turn_back(Vec2::new(200., 0.), -Vec2::X));
    }

    #[test]
    fn ennemy_leaving_arena_turns_back() {
        let arena_edge = crate::game::clamp_to_arena(Vec2::new(0., 5000.));
        let wander = Wander::new(arena_edge);

        assert!(wander.should_turn_back(arena_edge, Vec2::Y));
    }

    #[test]
    fn reload_waits_for_cooldown() {
        let mut reload_cooldown = ReloadCooldown::default();

        assert!(!reload_cooldown.tick(RELOAD_COOLDOWN_SECS - 0.1));
        assert!(reload_cooldown.tick(0.2));
    }

    #[test]
    fn reload_cooldown_restarts_after_reload() {
        let mut reload_cooldown = ReloadCooldown::default();
        reload_cooldown.tick(RELOAD_COOLDOWN_SECS + 0.1);

        assert!(!reload_cooldown.tick(0.2));
    }
}
