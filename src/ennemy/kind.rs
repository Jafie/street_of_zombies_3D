//! The kinds of zombies: when they start to appear, and what makes them different.

use rand::seq::SliceRandom;
use rand::Rng;

use crate::model::CharacterModel;
use crate::player::PLAYER_SPEED;
use crate::progression::DIFFICULTY_LEVELS;

/// A kind of zombie
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnnemyKind {
    /// Follows the player slowly, and bites
    Walker,
    /// Follows the player very slowly, and shoots at them all the time
    Gunner,
    /// Follows the player as fast as they run, and bites
    Runner,
}

impl EnnemyKind {
    const ALL: [EnnemyKind; 3] = [EnnemyKind::Walker, EnnemyKind::Gunner, EnnemyKind::Runner];

    /// Any kind that appears at a difficulty level
    pub(super) fn random(rng: &mut impl Rng, difficulty_level: u32) -> Self {
        *Self::ALL
            .choose_weighted(rng, |kind| kind.spawns_per_second(difficulty_level))
            .expect("walkers appear at every level")
    }

    /// Average number of zombies of any kind appearing per second at a difficulty level
    pub(super) fn total_spawns_per_second(difficulty_level: u32) -> f32 {
        Self::ALL
            .iter()
            .map(|kind| kind.spawns_per_second(difficulty_level))
            .sum()
    }

    /// Average number of zombies of this kind appearing per second at a difficulty level
    fn spawns_per_second(self, difficulty_level: u32) -> f32 {
        // One column per level: EASY, NORMAL, HARD, EXTREME, STILL OK?, !YOU'LL DIE!
        let rates: [f32; DIFFICULTY_LEVELS] = match self {
            EnnemyKind::Walker => [0.65, 0.80, 0.69, 0.72, 1.20, 1.80],
            EnnemyKind::Gunner => [0.00, 0.00, 0.26, 0.27, 0.45, 1.35],
            EnnemyKind::Runner => [0.00, 0.00, 0.00, 0.09, 0.15, 0.45],
        };

        rates[difficulty_level as usize]
    }

    pub(super) fn speed(self) -> f32 {
        match self {
            EnnemyKind::Walker => PLAYER_SPEED * 0.5,
            EnnemyKind::Gunner => PLAYER_SPEED * 0.3,
            EnnemyKind::Runner => PLAYER_SPEED,
        }
    }

    pub(super) fn model(self) -> CharacterModel {
        match self {
            EnnemyKind::Walker => CharacterModel::Zombie,
            EnnemyKind::Gunner => CharacterModel::ArmedZombie,
            EnnemyKind::Runner => CharacterModel::YellowZombie,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progression::{EXTREME_LEVEL, HARD_LEVEL, MAX_DIFFICULTY_LEVEL};

    /// Every kind met at a difficulty level
    fn kinds_at(difficulty_level: u32) -> Vec<EnnemyKind> {
        let mut rng = rand::thread_rng();
        let drawn: Vec<EnnemyKind> = (0..500)
            .map(|_| EnnemyKind::random(&mut rng, difficulty_level))
            .collect();

        EnnemyKind::ALL
            .into_iter()
            .filter(|kind| drawn.contains(kind))
            .collect()
    }

    #[test]
    fn new_kinds_appear_as_the_difficulty_rises() {
        use EnnemyKind::{Gunner, Runner, Walker};

        assert_eq!(kinds_at(0), [Walker]);
        assert_eq!(kinds_at(HARD_LEVEL - 1), [Walker]);
        assert_eq!(kinds_at(HARD_LEVEL), [Walker, Gunner]);
        assert_eq!(kinds_at(EXTREME_LEVEL), [Walker, Gunner, Runner]);
        assert_eq!(kinds_at(MAX_DIFFICULTY_LEVEL), [Walker, Gunner, Runner]);
    }

    #[test]
    fn total_spawn_rate_grows_with_the_difficulty() {
        for level in 0..MAX_DIFFICULTY_LEVEL {
            assert!(
                EnnemyKind::total_spawns_per_second(level)
                    < EnnemyKind::total_spawns_per_second(level + 1)
            );
        }
    }

    #[test]
    fn speeds_are_relative_to_the_player() {
        assert_eq!(EnnemyKind::Walker.speed(), PLAYER_SPEED * 0.5);
        assert_eq!(EnnemyKind::Gunner.speed(), PLAYER_SPEED * 0.3);
        assert_eq!(EnnemyKind::Runner.speed(), PLAYER_SPEED);
    }
}
