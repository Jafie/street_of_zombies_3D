//! The kinds of zombies: when they start to appear, and what makes them different.

use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::model::CharacterModel;
use crate::player::PLAYER_SPEED;
use crate::progression::DIFFICULTY_LEVELS;

/// A kind of zombie
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnnemyKind {
    /// Follows the player slowly, and bites
    Walker,
    /// Follows the player very slowly, and shoots at them all the time
    Gunner,
    /// A dog. Runs to the player as fast as they do, and bites
    Dog,
    /// Large and hard to kill. Follows the player very slowly, and bites
    Bodybuilder,
}

impl EnnemyKind {
    const ALL: [EnnemyKind; 4] = [
        EnnemyKind::Walker,
        EnnemyKind::Gunner,
        EnnemyKind::Dog,
        EnnemyKind::Bodybuilder,
    ];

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
            EnnemyKind::Dog => [0.000, 0.000, 0.000, 0.000, 0.075, 0.225],
            // One for 20 walkers
            EnnemyKind::Bodybuilder => [0.000, 0.040, 0.035, 0.036, 0.060, 0.090],
        };

        rates[difficulty_level as usize]
    }

    pub(super) fn speed(self) -> f32 {
        match self {
            EnnemyKind::Walker => PLAYER_SPEED * 0.5,
            EnnemyKind::Gunner => PLAYER_SPEED * 0.3,
            EnnemyKind::Dog => PLAYER_SPEED,
            EnnemyKind::Bodybuilder => PLAYER_SPEED * 0.3,
        }
    }

    pub(super) fn health(self) -> u32 {
        match self {
            EnnemyKind::Walker | EnnemyKind::Gunner | EnnemyKind::Dog => 3,
            EnnemyKind::Bodybuilder => 10,
        }
    }

    /// How many times larger than a zombie of normal size
    pub(super) fn size(self) -> f32 {
        match self {
            EnnemyKind::Walker | EnnemyKind::Gunner | EnnemyKind::Dog => 1.0,
            EnnemyKind::Bodybuilder => 1.5,
        }
    }

    /// On its four legs, it cannot fall on its back
    pub(super) fn falls_on_its_side(self) -> bool {
        self == EnnemyKind::Dog
    }

    pub(super) fn model(self) -> CharacterModel {
        match self {
            EnnemyKind::Walker => CharacterModel::Zombie,
            EnnemyKind::Gunner => CharacterModel::ArmedZombie,
            EnnemyKind::Dog => CharacterModel::ZombieDog,
            EnnemyKind::Bodybuilder => CharacterModel::Bodybuilder,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progression::{HARD_LEVEL, MAX_DIFFICULTY_LEVEL, STILL_OK_LEVEL};

    /// Every kind met at a difficulty level
    fn kinds_at(difficulty_level: u32) -> Vec<EnnemyKind> {
        let mut rng = rand::thread_rng();
        let drawn: Vec<EnnemyKind> = (0..2000)
            .map(|_| EnnemyKind::random(&mut rng, difficulty_level))
            .collect();

        EnnemyKind::ALL
            .into_iter()
            .filter(|kind| drawn.contains(kind))
            .collect()
    }

    #[test]
    fn new_kinds_appear_as_the_difficulty_rises() {
        use EnnemyKind::{Bodybuilder, Dog, Gunner, Walker};
        let all = [Walker, Gunner, Dog, Bodybuilder];

        assert_eq!(kinds_at(0), [Walker]);
        assert_eq!(kinds_at(HARD_LEVEL - 1), [Walker, Bodybuilder]);
        assert_eq!(kinds_at(HARD_LEVEL), [Walker, Gunner, Bodybuilder]);
        assert_eq!(kinds_at(STILL_OK_LEVEL - 1), [Walker, Gunner, Bodybuilder]);
        assert_eq!(kinds_at(STILL_OK_LEVEL), all);
        assert_eq!(kinds_at(MAX_DIFFICULTY_LEVEL), all);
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
        assert_eq!(EnnemyKind::Dog.speed(), PLAYER_SPEED);
        assert_eq!(EnnemyKind::Bodybuilder.speed(), PLAYER_SPEED * 0.3);
    }

    #[test]
    fn one_bodybuilder_appears_for_about_20_walkers() {
        for level in 1..=MAX_DIFFICULTY_LEVEL {
            let walkers_per_bodybuilder = EnnemyKind::Walker.spawns_per_second(level)
                / EnnemyKind::Bodybuilder.spawns_per_second(level);

            assert!((walkers_per_bodybuilder - 20.).abs() < 0.5);
        }
    }
}
