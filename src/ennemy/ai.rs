//! Ennemy behaviors: chase the player, and shoot at them.

use bevy::prelude::*;

use crate::animation::RISE_DURATION_SECS;
use crate::combat::{fire_weapon, Faction, Weapon};
use crate::game::GameSet;
use crate::math::world_to_ground;
use crate::model::ModelAssets;
use crate::physics::Movement;
use crate::player::Player;

/// Distance from the player at which an ennemy of normal size stops: close enough to touch them from
/// every side
const CHASE_STOP_DISTANCE: f32 = 25.0;
/// Time between two reloads of an ennemy weapon, in seconds
const RELOAD_COOLDOWN_SECS: f32 = 2.5;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        // Chase first: the attack is aimed in the direction the ennemy now faces
        (chase_system, attack_system)
            .chain()
            .in_set(GameSet::Behavior),
    );
}

/// Makes an ennemy face the player, and follow them once it is out of the ground
#[derive(Component, Default)]
pub(super) struct Chase {
    elapsed_secs: f32,
}

impl Chase {
    /// Let time pass. True when the ennemy is out of the ground.
    fn tick(&mut self, delta_secs: f32) -> bool {
        self.elapsed_secs += delta_secs;

        self.elapsed_secs >= RISE_DURATION_SECS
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

/// Face the player and walk to them. Without a player, on the game over screen, stand still.
fn chase_system(
    time: Res<Time>,
    player: Query<&Transform, With<Player>>,
    mut query: Query<(&mut Chase, &Transform, &mut Movement)>,
) {
    let player_position = player
        .single()
        .ok()
        .map(|transform| world_to_ground(transform.translation));

    for (mut chase, transform, mut movement) in query.iter_mut() {
        let is_out = chase.tick(time.delta_secs());
        let to_player = player_position
            .map(|position| position - world_to_ground(transform.translation))
            .unwrap_or_default();

        if let Some(direction) = to_player.try_normalize() {
            movement.start_moving(direction);
        }
        if !is_out || to_player.length() <= CHASE_STOP_DISTANCE * transform.scale.x {
            movement.stop();
        }
    }
}

/// Shoot at the player, whom the ennemies always face. Without a player, hold fire.
fn attack_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    player: Query<(), With<Player>>,
    mut query: Query<(
        &Transform,
        &Movement,
        &Faction,
        &mut Weapon,
        &mut ReloadCooldown,
    )>,
) {
    if player.is_empty() {
        return;
    }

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
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::math::ground_to_world;

    /// The movement of an ennemy at the center, `elapsed_secs` after it appeared
    fn chase_movement(player_position: Option<Vec2>, elapsed_secs: f32) -> Movement {
        let mut world = World::new();
        world.init_resource::<Time>();
        if let Some(position) = player_position {
            world.spawn((
                Player,
                Transform::from_translation(ground_to_world(position, 0.)),
            ));
        }
        let ennemy = world
            .spawn((
                Chase { elapsed_secs },
                Transform::default(),
                Movement::standing(100., Vec2::Y),
            ))
            .id();
        world.run_system_once(chase_system).unwrap();
        *world.get::<Movement>(ennemy).unwrap()
    }

    #[test]
    fn ennemy_heads_towards_the_player_at_full_speed() {
        let movement = chase_movement(Some(Vec2::new(-64., 0.)), RISE_DURATION_SECS);

        assert_eq!(movement, Movement::new(100., Vec2::NEG_X));
    }

    #[test]
    fn ennemy_only_faces_the_player_while_it_climbs_out_of_the_ground() {
        let movement = chase_movement(Some(Vec2::new(300., 0.)), 0.);

        assert_eq!(movement, Movement::standing(100., Vec2::X));
    }

    #[test]
    fn ennemy_next_to_the_player_stands_and_still_faces_them() {
        let movement = chase_movement(Some(Vec2::new(16., 0.)), RISE_DURATION_SECS);

        assert_eq!(movement, Movement::standing(100., Vec2::X));
    }

    #[test]
    fn ennemy_over_the_player_or_without_player_does_not_turn() {
        for player_position in [Some(Vec2::ZERO), None] {
            let movement = chase_movement(player_position, RISE_DURATION_SECS);

            assert_eq!(movement, Movement::standing(100., Vec2::Y));
        }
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
