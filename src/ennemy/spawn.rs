//! Random appearance of new ennemies, more frequent as the difficulty rises.

use bevy::prelude::*;
use rand::Rng;

use crate::ennemy::{spawn_ennemy, Ennemy};
use crate::game::{random_position_in_arena, GameSet, GameState};
use crate::model::ModelAssets;
use crate::progression::Difficulty;

const MAXIMUM_NUMBER_OF_ENNEMIES: usize = 40;
// The original 2D game rolls a die at every frame. These are its odds, for a game running at
// `REFERENCE_FRAME_RATE`: they are turned into a chance per second, so the horde does not grow
// faster on a faster screen.
const REFERENCE_FRAME_RATE: f32 = 60.0;
/// Number of faces of the die at the lowest difficulty
const SPAWN_ROLL_RANGE: u32 = 1100;
/// How much each difficulty level lowers the number of faces
const SPAWN_ROLL_RANGE_REDUCTION_PER_LEVEL: u32 = 200;
/// Number of faces that spawn an ennemy
const SPAWNING_ROLLS: f32 = 3.0;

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

/// Average number of ennemies spawned per second at a difficulty level
fn spawn_chance_per_second(difficulty_level: u32) -> f32 {
    let roll_range = SPAWN_ROLL_RANGE
        .saturating_sub(SPAWN_ROLL_RANGE_REDUCTION_PER_LEVEL * difficulty_level)
        .max(1);

    SPAWNING_ROLLS / roll_range as f32 * REFERENCE_FRAME_RATE
}

/// True when a new ennemy shall spawn this frame
///
/// # Arguments
///
/// * `roll` - A random number in the range [0, 1)
fn is_spawn_triggered(
    roll: f32,
    delta_secs: f32,
    difficulty_level: u32,
    ennemies_on_map: usize,
) -> bool {
    ennemies_on_map < MAXIMUM_NUMBER_OF_ENNEMIES
        && roll < spawn_chance_per_second(difficulty_level) * delta_secs
}

fn ennemy_spawn_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    time: Res<Time>,
    difficulty: Res<Difficulty>,
    ennemies: Query<(), With<Ennemy>>,
) {
    let mut rng = rand::thread_rng();

    if is_spawn_triggered(
        rng.gen::<f32>(),
        time.delta_secs(),
        difficulty.level(),
        ennemies.iter().count(),
    ) {
        let direction = Vec2::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0));
        spawn_ennemy(
            &mut commands,
            &models,
            random_position_in_arena(),
            direction,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_SECS: f32 = 1.0 / REFERENCE_FRAME_RATE;

    #[test]
    fn spawn_chance_grows_with_difficulty() {
        // 3 rolls out of 1100, 900 and 100, 60 times per second
        assert!((spawn_chance_per_second(0) - 0.1636).abs() < 1e-3);
        assert!((spawn_chance_per_second(1) - 0.2).abs() < 1e-3);
        assert!((spawn_chance_per_second(5) - 1.8).abs() < 1e-3);
    }

    #[test]
    fn spawn_chance_is_finite_past_the_last_level() {
        assert!(spawn_chance_per_second(100).is_finite());
    }

    #[test]
    fn low_roll_spawns_ennemy() {
        assert!(is_spawn_triggered(0.0, FRAME_SECS, 0, 0));
    }

    #[test]
    fn high_roll_does_not_spawn_ennemy() {
        assert!(!is_spawn_triggered(0.5, FRAME_SECS, 0, 0));
    }

    #[test]
    fn spawn_blocked_when_map_is_full() {
        assert!(!is_spawn_triggered(
            0.0,
            FRAME_SECS,
            0,
            MAXIMUM_NUMBER_OF_ENNEMIES
        ));
    }
}
