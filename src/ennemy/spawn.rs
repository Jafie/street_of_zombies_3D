//! Random appearance of new ennemies, more frequent as the difficulty rises.

use bevy::prelude::*;
use rand::Rng;

use crate::ennemy::{spawn_ennemy, Ennemy, EnnemyKind};
use crate::game::{random_position_in_arena, GameSet, GameState};
use crate::math::world_to_ground;
use crate::model::ModelAssets;
use crate::player::Player;
use crate::progression::Difficulty;

const MAXIMUM_NUMBER_OF_ENNEMIES: usize = 40;
/// No ennemy appears closer to the player, who would be bitten without seeing it come
const MINIMUM_DISTANCE_FROM_PLAYER: f32 = 200.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        ennemy_spawn_system
            .in_set(GameSet::Spawn)
            // Ennemies are despawned when leaving the game over screen, not the title screen:
            // one spawned behind the title would still be there when the first game starts
            .run_if(not(in_state(GameState::Title))),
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

/// A random position inside the play area, away from the player if there is one
fn random_spawn_position(player_position: Option<Vec2>) -> Vec2 {
    loop {
        let position = random_position_in_arena();
        let is_too_close = player_position
            .is_some_and(|player| player.distance(position) < MINIMUM_DISTANCE_FROM_PLAYER);
        if !is_too_close {
            return position;
        }
    }
}

fn ennemy_spawn_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    difficulty: Res<Difficulty>,
    ennemies: Query<(), With<Ennemy>>,
    player: Query<&Transform, With<Player>>,
) {
    let mut rng = rand::thread_rng();

    if is_spawn_triggered(
        rng.gen::<f32>(),
        time.delta_secs(),
        EnnemyKind::total_spawns_per_second(difficulty.level()),
        ennemies.iter().count(),
    ) {
        let direction = Vec2::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0));
        let player_position = player
            .single()
            .ok()
            .map(|transform| world_to_ground(transform.translation));
        spawn_ennemy(
            &mut commands,
            &models,
            EnnemyKind::random(&mut rng, difficulty.level()),
            random_spawn_position(player_position),
            direction,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_SECS: f32 = 1.0 / 60.0;

    #[test]
    fn ennemies_appear_away_from_the_player() {
        for player in [Vec2::ZERO, Vec2::new(-500., 300.)] {
            for _ in 0..200 {
                let position = random_spawn_position(Some(player));
                assert!(position.distance(player) >= MINIMUM_DISTANCE_FROM_PLAYER);
            }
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
