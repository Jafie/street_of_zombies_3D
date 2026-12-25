//! The bonus an entity benefits from, and giving back what it replaced when it ends.

use bevy::prelude::*;

use crate::bonus::BonusKind;
use crate::combat::{Weapon, WeaponStats};

/// The bonus an entity currently benefits from, if any.
/// Only entities with a slot can pick up bonus drops.
#[derive(Component, Debug, Default)]
pub struct BonusSlot {
    active: Option<ActiveBonus>,
}

#[derive(Debug)]
struct ActiveBonus {
    kind: BonusKind,
    /// `None` when the bonus lasts until every shot is fired
    remaining_time: Option<f32>,
    /// The weapon held before the bonus, given back when it ends
    replaced_weapon: WeaponStats,
}

/// What is shown of the active bonus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BonusStatus {
    pub name: &'static str,
    pub remaining: BonusRemaining,
}

/// How much is left of the active bonus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonusRemaining {
    /// Rounded up
    Seconds(u32),
    Shots(u32),
}

impl BonusSlot {
    /// Start a bonus. It replaces the active one at once, whatever is left of it.
    pub fn apply(&mut self, kind: BonusKind, weapon: &mut Weapon) {
        // When a bonus is already active, the weapon held is the bonus one: keep the original
        let replaced_weapon = match &self.active {
            Some(active_bonus) => active_bonus.replaced_weapon,
            None => weapon.stats(),
        };

        // Loaded: weapons start empty, and the player only reloads while not firing
        *weapon = Weapon::loaded(kind.weapon());

        self.active = Some(ActiveBonus {
            kind,
            remaining_time: kind.duration(),
            replaced_weapon,
        });
    }

    /// Reduce the time left of the active bonus. When it ends, or when its last shot is fired, the
    /// replaced weapon is given back, loaded.
    pub fn update(&mut self, delta_secs: f32, weapon: &mut Weapon) {
        let Some(active_bonus) = &mut self.active else {
            return;
        };

        let is_over = match &mut active_bonus.remaining_time {
            Some(remaining_time) => {
                *remaining_time -= delta_secs;
                *remaining_time <= 0.0
            }
            None => weapon.amo() == 0,
        };

        if is_over {
            *weapon = Weapon::loaded(active_bonus.replaced_weapon);
            self.active = None;
        }
    }

    /// The active bonus and what is left of it
    ///
    /// # Arguments
    ///
    /// * `weapon` - The weapon held by the entity
    pub fn status(&self, weapon: &Weapon) -> Option<BonusStatus> {
        self.active.as_ref().map(|active_bonus| BonusStatus {
            name: active_bonus.kind.name(),
            remaining: match active_bonus.remaining_time {
                Some(remaining_time) => BonusRemaining::Seconds(remaining_time.ceil() as u32),
                None => BonusRemaining::Shots(weapon.amo()),
            },
        })
    }
}

/// Count down every active bonus, and end those that are over
pub(super) fn bonus_countdown_system(
    time: Res<Time>,
    mut query: Query<(&mut BonusSlot, &mut Weapon)>,
) {
    for (mut bonus_slot, mut weapon) in query.iter_mut() {
        bonus_slot.update(time.delta_secs(), &mut weapon);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MACHINE_GUN_DURATION: f32 = 10.0;

    fn machine_gun_status(remaining_secs: u32) -> Option<BonusStatus> {
        Some(BonusStatus {
            name: "MACHINE GUN",
            remaining: BonusRemaining::Seconds(remaining_secs),
        })
    }

    fn bazooka_status(remaining_shots: u32) -> Option<BonusStatus> {
        Some(BonusStatus {
            name: "BAZOOKA",
            remaining: BonusRemaining::Shots(remaining_shots),
        })
    }

    fn pistol() -> Weapon {
        Weapon::new(WeaponStats::PISTOL)
    }

    #[test]
    fn slot_without_bonus_test() {
        assert_eq!(BonusSlot::default().status(&pistol()), None);
    }

    #[test]
    fn bonus_applied_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);

        assert_eq!(bonus_slot.status(&weapon), machine_gun_status(10));
    }

    #[test]
    fn bonus_countdown_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.update(4.0, &mut weapon);

        assert_eq!(bonus_slot.status(&weapon), machine_gun_status(6));
    }

    #[test]
    fn bonus_ended_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.update(MACHINE_GUN_DURATION + 0.5, &mut weapon);

        assert_eq!(bonus_slot.status(&weapon), None);
    }

    #[test]
    fn bonus_pickup_restarts_timer_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.update(7.0, &mut weapon);
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);

        assert_eq!(bonus_slot.status(&weapon), machine_gun_status(10));
    }

    #[test]
    fn bonus_weapon_loaded_on_pickup_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);

        assert_eq!(weapon, Weapon::loaded(WeaponStats::MACHINE_GUN));
    }

    #[test]
    fn replaced_weapon_restored_loaded_after_bonus_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.update(MACHINE_GUN_DURATION + 0.5, &mut weapon);

        assert_eq!(weapon, Weapon::loaded(WeaponStats::PISTOL));
    }

    #[test]
    fn original_weapon_restored_after_repeated_pickups_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.update(MACHINE_GUN_DURATION + 0.5, &mut weapon);

        assert_eq!(weapon, Weapon::loaded(WeaponStats::PISTOL));
    }

    #[test]
    fn bazooka_lasts_until_its_last_shot_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();
        bonus_slot.apply(BonusKind::Bazooka, &mut weapon);
        // No time limit
        bonus_slot.update(1000.0, &mut weapon);

        for shots_left in [3, 2, 1] {
            assert_eq!(bonus_slot.status(&weapon), bazooka_status(shots_left));
            assert!(weapon.try_fire(1.0));
            bonus_slot.update(1.0, &mut weapon);
        }

        assert_eq!(bonus_slot.status(&weapon), None);
        assert_eq!(weapon, Weapon::loaded(WeaponStats::PISTOL));
    }

    #[test]
    fn new_bonus_replaces_the_active_one_test() {
        let mut bonus_slot = BonusSlot::default();
        let mut weapon = pistol();

        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        bonus_slot.apply(BonusKind::Bazooka, &mut weapon);
        assert_eq!(weapon, Weapon::loaded(WeaponStats::BAZOOKA));
        // The timer of the machine gun is gone
        bonus_slot.update(MACHINE_GUN_DURATION + 0.5, &mut weapon);
        assert_eq!(bonus_slot.status(&weapon), bazooka_status(3));

        weapon.try_fire(1.0);
        bonus_slot.apply(BonusKind::MachineGun, &mut weapon);
        assert_eq!(weapon, Weapon::loaded(WeaponStats::MACHINE_GUN));
        assert_eq!(bonus_slot.status(&weapon), machine_gun_status(10));

        // The weapon from before the first bonus comes back in the end
        bonus_slot.update(MACHINE_GUN_DURATION + 0.5, &mut weapon);
        assert_eq!(weapon, Weapon::loaded(WeaponStats::PISTOL));
    }
}
