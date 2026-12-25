//! Random appearance of new ennemies around the player, more frequent as the difficulty rises.

use bevy::prelude::*;
use rand::Rng;

use crate::combat::Health;
use crate::ennemy::{spawn_ennemy, Ennemy, EnnemyKind};
use crate::game::{random_position_around, GameSet, GameState};
use crate::math::world_to_ground;
use crate::model::ModelAssets;
use crate::physics::Obstacles;
use crate::player::Player;
use crate::progression::Difficulty;

const MAXIMUM_NUMBER_OF_ENNEMIES: usize = 40;
/// No ennemy appears closer to the player, who would be bitten without seeing it come
const MINIMUM_DISTANCE_FROM_PLAYER: f32 = 200.0;
/// An ennemy left further behind is far out of sight: it comes back closer to the player
const MAXIMUM_DISTANCE_FROM_PLAYER: f32 = 1300.0;
/// Free space around a new ennemy, enough for the largest one
const SPAWN_CLEARANCE: f32 = 30.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (bring_back_ennemies_system, ennemy_spawn_system)
            .chain()
            .in_set(GameSet::Spawn)
            // Not on the game over screen: slow computers have enough to do with those left. Nor
            // behind the title, where they would still be there when the first game starts.
            .run_if(in_state(GameState::Playing)),
    );
}

/// True when a new ennemy shall spawn this frame
///
/// # Arguments
///
/// * `roll` - A random number in the range [0, 1)
/// * `delta_secs` - The time elapsed since the last frame, so the horde does not grow faster on a
///   faster screen
fn is_spawn_triggered(
    roll: f32,
    delta_secs: f32,
    spawns_per_second: f32,
    ennemies_on_map: usize,
) -> bool {
    ennemies_on_map < MAXIMUM_NUMBER_OF_ENNEMIES && roll < spawns_per_second * delta_secs
}

/// A random position around the player, but not too close, and out of the obstacles
fn random_spawn_position(player_position: Vec2, obstacles: &Obstacles) -> Vec2 {
    loop {
        let position = random_position_around(player_position);
        if player_position.distance(position) >= MINIMUM_DISTANCE_FROM_PLAYER
            && obstacles.is_free(position, SPAWN_CLEARANCE)
        {
            return position;
        }
    }
}

/// The map is large, and the player runs faster than most ennemies. Those left far behind dig their
/// way back: they climb out of the ground again around the player, with the health they had.
fn bring_back_ennemies_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    obstacles: Res<Obstacles>,
    player: Query<&Transform, With<Player>>,
    ennemies: Query<(Entity, &EnnemyKind, &Health, &Transform), With<Ennemy>>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = world_to_ground(player_transform.translation);

    for (entity, kind, health, transform) in ennemies.iter() {
        let position = world_to_ground(transform.translation);
        if position.distance(player_position) <= MAXIMUM_DISTANCE_FROM_PLAYER {
            continue;
        }

        commands.entity(entity).despawn();
        let new_position = random_spawn_position(player_position, &obstacles);
        let new_ennemy = spawn_ennemy(
            &mut commands,
            &models,
            *kind,
            new_position,
            (player_position - new_position).normalize(),
        );
        commands.entity(new_ennemy).insert(*health);
    }
}

fn ennemy_spawn_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    difficulty: Res<Difficulty>,
    obstacles: Res<Obstacles>,
    ennemies: Query<(), With<Ennemy>>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = world_to_ground(player_transform.translation);
    let mut rng = rand::thread_rng();

    if is_spawn_triggered(
        rng.gen::<f32>(),
        time.delta_secs(),
        EnnemyKind::total_spawns_per_second(difficulty.level()),
        ennemies.iter().count(),
    ) {
        let direction = Vec2::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0));
        spawn_ennemy(
            &mut commands,
            &models,
            EnnemyKind::random(&mut rng, difficulty.level()),
            random_spawn_position(player_position, &obstacles),
            direction,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Obstacle;

    const FRAME_SECS: f32 = 1.0 / 60.0;

    #[test]
    fn ennemies_appear_away_from_the_player() {
        for player in [Vec2::ZERO, Vec2::new(-1400., 860.)] {
            for _ in 0..200 {
                let position = random_spawn_position(player, &Obstacles::default());
                assert!(position.distance(player) >= MINIMUM_DISTANCE_FROM_PLAYER);
                assert!(position.distance(player) < MAXIMUM_DISTANCE_FROM_PLAYER);
            }
        }
    }

    #[test]
    fn ennemies_do_not_appear_inside_an_obstacle() {
        let building = Obstacle::block(Vec2::new(300., 0.), Vec2::new(300., 500.), Vec2::X);
        let obstacles = Obstacles::new(&[building]);

        for _ in 0..200 {
            let position = random_spawn_position(Vec2::ZERO, &obstacles);
            assert!(obstacles.is_free(position, SPAWN_CLEARANCE));
        }
    }

    #[test]
    fn low_roll_spawns_ennemy() {
        assert!(is_spawn_triggered(0.0, FRAME_SECS, 1.0, 0));
    }

    #[test]
    fn high_roll_does_not_spawn_ennemy() {
        assert!(!is_spawn_triggered(0.5, FRAME_SECS, 1.0, 0));
    }

    #[test]
    fn spawn_blocked_when_map_is_full() {
        assert!(!is_spawn_triggered(
            0.0,
            FRAME_SECS,
            1.0,
            MAXIMUM_NUMBER_OF_ENNEMIES
        ));
    }
}
