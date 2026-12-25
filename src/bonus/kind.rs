//! The kinds of bonus, and what each of them gives.

use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::combat::WeaponStats;

const MACHINE_GUN_BONUS_DURATION: f32 = 10.0;

/// The kind of bonus given when a bonus drop is picked up
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BonusKind {
    /// Higher fire rate and faster projectiles
    MachineGun,
    /// A few rockets, with an explosion that hurts all the ennemies around
    Bazooka,
}

impl BonusKind {
    const ALL: [BonusKind; 2] = [BonusKind::MachineGun, BonusKind::Bazooka];

    /// Any kind, each with the same chance
    pub fn random(rng: &mut impl Rng) -> Self {
        *Self::ALL.choose(rng).expect("there are kinds of bonus")
    }

    /// How long the bonus lasts once picked up, in seconds. `None` when it lasts until every
    /// shot of its weapon is fired.
    pub fn duration(self) -> Option<f32> {
        match self {
            BonusKind::MachineGun => Some(MACHINE_GUN_BONUS_DURATION),
            BonusKind::Bazooka => None,
        }
    }

    /// The name of the bonus, displayed in the HUD
    pub fn name(self) -> &'static str {
        match self {
            BonusKind::MachineGun => "MACHINE GUN",
            BonusKind::Bazooka => "BAZOOKA",
        }
    }

    /// The color of the bonus drop on the map
    pub fn color(self) -> Color {
        match self {
            BonusKind::MachineGun => Color::srgb(1.0, 0.84, 0.0),
            BonusKind::Bazooka => Color::srgb(0.2, 0.6, 1.0),
        }
    }

    /// The weapon held while the bonus lasts
    pub fn weapon(self) -> WeaponStats {
        match self {
            BonusKind::MachineGun => WeaponStats::MACHINE_GUN,
            BonusKind::Bazooka => WeaponStats::BAZOOKA,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machine_gun_bonus_duration() {
        assert_eq!(
            BonusKind::MachineGun.duration(),
            Some(MACHINE_GUN_BONUS_DURATION)
        );
    }

    #[test]
    fn machine_gun_bonus_gives_machine_gun() {
        assert_eq!(BonusKind::MachineGun.weapon(), WeaponStats::MACHINE_GUN);
    }

    #[test]
    fn bazooka_bonus_has_three_shots_and_no_duration() {
        assert_eq!(BonusKind::Bazooka.duration(), None);
        assert_eq!(BonusKind::Bazooka.weapon().max_amo, 3);
    }

    #[test]
    fn every_kind_of_bonus_can_be_drawn() {
        let mut rng = rand::thread_rng();
        let drawn: Vec<BonusKind> = (0..200).map(|_| BonusKind::random(&mut rng)).collect();

        assert!(BonusKind::ALL.iter().all(|kind| drawn.contains(kind)));
    }
}
