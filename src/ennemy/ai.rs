//! Ennemy behaviors: chase the player around the obstacles, and shoot at them. Once the game is over,
//! they have nobody left to hunt, and wander.

use bevy::prelude::*;

use crate::animation::RISE_DURATION_SECS;
use crate::combat::{fire_weapon, Aim, Faction, Weapon};
use crate::ennemy::path::Paths;
use crate::ennemy::EnnemyKind;
use crate::game::{GameSet, GameState};
use crate::math::world_to_ground;
use crate::model::ModelAssets;
use crate::physics::{Body, Movement, Obstacles};
use crate::player::{Player, Transformation};
use crate::wander::Wander;

/// Distance from the player at which an ennemy of normal size stops: close enough to touch them from
/// every side
const CHASE_STOP_DISTANCE: f32 = 25.0;
/// Time between two reloads of an ennemy weapon, in seconds
const RELOAD_COOLDOWN_SECS: f32 = 2.5;
/// The ennemies leave this space to the player who turns into one of them: a disc around them, and
/// up to the camera, to not hide them
const TRANSFORMATION_ROOM_CENTER: Vec2 = Vec2::new(0., -80.);
const TRANSFORMATION_ROOM_RADIUS: f32 = 190.0;
/// Then only enough to still see them in the middle of the others
const WANDER_ROOM_CENTER: Vec2 = Vec2::new(0., -25.);
const WANDER_ROOM_RADIUS: f32 = 65.0;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Paths>()
        .add_systems(OnEnter(GameState::GameOver), stop_hunting_system)
        .add_systems(
            Update,
            (
                find_paths_system.run_if(resource_changed::<Obstacles>),
                // Chase first: the attack is aimed in the direction the ennemy now faces
                (chase_system, attack_system)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
                make_way_system.run_if(in_state(GameState::GameOver)),
            )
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

fn find_paths_system(obstacles: Res<Obstacles>, mut paths: ResMut<Paths>) {
    *paths = Paths::new(&obstacles);
}

/// Walk to the player, around the obstacles
fn chase_system(
    time: Res<Time>,
    obstacles: Res<Obstacles>,
    mut paths: ResMut<Paths>,
    player: Query<&Transform, With<Player>>,
    mut query: Query<(
        &mut Chase,
        &Transform,
        &Body,
        &mut Movement,
        Option<&mut Aim>,
    )>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = world_to_ground(player_transform.translation);

    for (mut chase, transform, Body(radius), mut movement, aim) in query.iter_mut() {
        let is_out = chase.tick(time.delta_secs());
        let position = world_to_ground(transform.translation);
        let stop_distance = CHASE_STOP_DISTANCE * transform.scale.x;

        let next_stop = paths.next_stop(
            &obstacles,
            position,
            player_position,
            *radius,
            stop_distance,
        );
        if let Some(direction) = (next_stop - position).try_normalize() {
            movement.start_moving(direction);
        }
        if !is_out || position.distance(player_position) <= stop_distance {
            movement.stop();
        }

        let to_player = (player_position - position).try_normalize();
        if let (Some(mut aim), Some(direction)) = (aim, to_player) {
            aim.0 = direction;
        }
    }
}

/// Shoot at the player, at whom the ennemies always aim
fn attack_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    mut query: Query<(&Transform, &Aim, &Faction, &mut Weapon, &mut ReloadCooldown)>,
) {
    for (transform, aim, faction, mut weapon, mut reload_cooldown) in query.iter_mut() {
        fire_weapon(
            &mut commands,
            &models,
            &mut weapon,
            time.delta_secs(),
            *faction,
            world_to_ground(transform.translation),
            aim.0,
        );

        if reload_cooldown.tick(time.delta_secs()) {
            weapon.reload();
        }
    }
}

/// The player is dead: walk around without any goal. Those climbing out of the ground finish first.
fn stop_hunting_system(mut commands: Commands, ennemies: Query<(Entity, &EnnemyKind, &Chase)>) {
    for (entity, kind, chase) in ennemies.iter() {
        let delay_secs = (RISE_DURATION_SECS - chase.elapsed_secs).max(0.);
        commands
            .entity(entity)
            .remove::<(Chase, Aim)>()
            .insert(Wander::new(kind.speed(), delay_secs));
    }
}

/// Give some room to the player who turns into a zombie, and a little less once they are one
fn make_way_system(
    player: Single<(&Transform, Has<Transformation>), With<Player>>,
    mut query: Query<(&mut Wander, &Transform), With<EnnemyKind>>,
) {
    let (player_transform, is_transforming) = player.into_inner();
    let (center, radius) = if is_transforming {
        (TRANSFORMATION_ROOM_CENTER, TRANSFORMATION_ROOM_RADIUS)
    } else {
        (WANDER_ROOM_CENTER, WANDER_ROOM_RADIUS)
    };
    let room_center = world_to_ground(player_transform.translation) + center;

    for (mut wander, transform) in query.iter_mut() {
        let position = world_to_ground(transform.translation);
        if position.distance(room_center) < radius {
            wander.make_way(position, room_center, is_transforming);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::math::ground_to_world;

    /// The movement of an ennemy at the center, `elapsed_secs` after it appeared
    fn chase_movement(player_position: Vec2, elapsed_secs: f32) -> Movement {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Obstacles>();
        world.init_resource::<Paths>();
        world.spawn((
            Player,
            Transform::from_translation(ground_to_world(player_position, 0.)),
        ));
        let ennemy = world
            .spawn((
                Chase { elapsed_secs },
                Transform::default(),
                Body(17.),
                Movement::standing(100., Vec2::Y),
            ))
            .id();
        world.run_system_once(chase_system).unwrap();
        *world.get::<Movement>(ennemy).unwrap()
    }

    #[test]
    fn ennemy_heads_towards_the_player_at_full_speed() {
        let movement = chase_movement(Vec2::new(-64., 0.), RISE_DURATION_SECS);

        assert_eq!(movement, Movement::new(100., Vec2::NEG_X));
    }

    #[test]
    fn ennemy_only_faces_the_player_while_it_climbs_out_of_the_ground() {
        let movement = chase_movement(Vec2::new(300., 0.), 0.);

        assert_eq!(movement, Movement::standing(100., Vec2::X));
    }

    #[test]
    fn ennemy_next_to_the_player_stands_and_still_faces_them() {
        let movement = chase_movement(Vec2::new(16., 0.), RISE_DURATION_SECS);

        assert_eq!(movement, Movement::standing(100., Vec2::X));
    }

    #[test]
    fn ennemy_over_the_player_does_not_turn() {
        let movement = chase_movement(Vec2::ZERO, RISE_DURATION_SECS);

        assert_eq!(movement, Movement::standing(100., Vec2::Y));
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
