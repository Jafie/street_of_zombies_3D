//! Weapons: what they fire, how often, and how many shots they hold.

use bevy::prelude::*;

use crate::combat::explosion::Blast;

/// What leaves a weapon each time it fires. It always costs one amo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shot {
    /// A single bullet
    Bullet,
    /// Several bullets at once, in different directions
    Spread {
        bullets: u32,
        /// Angle between two neighbours, in radians
        angle: f32,
    },
    /// A rocket, which explodes when it hits
    Rocket(Blast),
    /// A boomerang, which bounces from one target to the next
    Boomerang { max_hits: u32 },
}

/// What a weapon fires and how often. The constants are the weapons of the game.
///
/// To add a weapon, add a constant here and give it to an entity with `Weapon::new`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponStats {
    /// Speed of the projectiles
    pub projectile_speed: f32,
    /// Minimum time between two shots, in seconds
    pub fire_rate: f32,
    /// Shots available when loaded
    pub max_amo: u32,
    /// False when the weapon is useless once its shots are fired
    pub is_reloadable: bool,
    /// Distance travelled by a projectile before it disappears
    pub range: f32,
    pub shot: Shot,
}

impl WeaponStats {
    /// Single fire. The player's weapon when no bonus is active.
    pub const PISTOL: Self = WeaponStats {
        projectile_speed: 700.0,
        fire_rate: 0.18,
        max_amo: 800,
        is_reloadable: true,
        range: 700.0,
        shot: Shot::Bullet,
    };

    /// Rapid fire, given by the machine gun bonus
    pub const MACHINE_GUN: Self = WeaponStats {
        projectile_speed: 1200.0,
        fire_rate: 0.06,
        max_amo: 800,
        is_reloadable: true,
        range: 700.0,
        shot: Shot::Bullet,
    };

    /// A few rockets that explode on a hit, given by the bazooka bonus
    pub const BAZOOKA: Self = WeaponStats {
        projectile_speed: 600.0,
        fire_rate: 0.6,
        max_amo: 3,
        is_reloadable: false,
        range: 700.0,
        shot: Shot::Rocket(Blast {
            radius: 130.0,
            damage: 5,
        }),
    };

    /// Five bullets at once, half as often as the pistol, given by the shotgun bonus
    pub const SHOTGUN: Self = WeaponStats {
        projectile_speed: 700.0,
        fire_rate: Self::PISTOL.fire_rate / 0.5,
        max_amo: 10,
        is_reloadable: false,
        range: 700.0,
        shot: Shot::Spread {
            bullets: 5,
            angle: 0.17,
        },
    };

    /// Finds its targets by itself, given by the boomerang bonus
    pub const BOOMERANG: Self = WeaponStats {
        projectile_speed: 900.0,
        fire_rate: 0.6,
        max_amo: 4,
        is_reloadable: false,
        range: 700.0,
        shot: Shot::Boomerang { max_hits: 7 },
    };

    /// Slow projectiles and a few shots per reload. Held by the zombies with a gun.
    pub const ZOMBIE_PISTOL: Self = WeaponStats {
        projectile_speed: 300.0,
        fire_rate: 0.5,
        max_amo: 3,
        is_reloadable: true,
        range: 500.0,
        shot: Shot::Bullet,
    };
}

/// A weapon held by an entity
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Weapon {
    stats: WeaponStats,
    amo: u32,
    /// Time left before the next shot is allowed
    cooldown: f32,
}

impl Weapon {
    /// A new weapon. It starts empty: reload it before firing.
    pub fn new(stats: WeaponStats) -> Self {
        Weapon {
            stats,
            amo: 0,
            cooldown: 0.0,
        }
    }

    /// A new weapon, reloaded and ready to fire
    pub fn loaded(stats: WeaponStats) -> Self {
        Weapon {
            amo: stats.max_amo,
            ..Weapon::new(stats)
        }
    }

    pub fn stats(&self) -> WeaponStats {
        self.stats
    }

    /// Shots left
    pub fn amo(&self) -> u32 {
        self.amo
    }

    /// Refill the weapon, if it can be
    pub fn reload(&mut self) {
        if self.stats.is_reloadable {
            self.amo = self.stats.max_amo;
        }
    }

    /// Release the trigger for a frame lasting `delta_secs`: the weapon reloads. One that cannot be
    /// reloaded gets ready for its next shot instead.
    pub fn release_trigger(&mut self, delta_secs: f32) {
        if self.stats.is_reloadable {
            self.reload();
        } else {
            self.cooldown -= delta_secs;
        }
    }

    /// Pull the trigger for a frame lasting `delta_secs`. True when a shot is fired: the
    /// weapon has amo left and its fire rate allows a new shot. Firing consumes one amo.
    ///
    /// The fire rate cooldown only runs down while the trigger is pulled with amo left, except for
    /// the weapons that cannot be reloaded: see `release_trigger`.
    pub fn try_fire(&mut self, delta_secs: f32) -> bool {
        if self.amo == 0 || !self.is_ready_to_fire(delta_secs) {
            return false;
        }

        self.amo -= 1;
        true
    }

    fn is_ready_to_fire(&mut self, delta_secs: f32) -> bool {
        self.cooldown -= delta_secs;

        if self.cooldown < 0.0 {
            self.cooldown = self.stats.fire_rate;
            return true;
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_weapon_is_empty_test() {
        let mut weapon = Weapon::new(WeaponStats::MACHINE_GUN);

        assert_eq!(weapon.amo, 0);
        assert!(!weapon.try_fire(1.0));
    }

    #[test]
    fn weapon_reload_test() {
        let mut weapon = Weapon::new(WeaponStats::MACHINE_GUN);
        weapon.reload();

        assert_eq!(weapon.amo, WeaponStats::MACHINE_GUN.max_amo);
    }

    #[test]
    fn loaded_weapon_is_full_test() {
        assert_eq!(
            Weapon::loaded(WeaponStats::PISTOL).amo,
            WeaponStats::PISTOL.max_amo
        );
    }

    #[test]
    fn fire_consumes_amo_test() {
        let mut weapon = Weapon::loaded(WeaponStats::ZOMBIE_PISTOL);

        assert!(weapon.try_fire(0.01));
        assert_eq!(weapon.amo, WeaponStats::ZOMBIE_PISTOL.max_amo - 1);
    }

    #[test]
    fn weapon_empty_after_all_shots_test() {
        let mut weapon = Weapon::loaded(WeaponStats::ZOMBIE_PISTOL);

        for _ in 0..WeaponStats::ZOMBIE_PISTOL.max_amo {
            assert!(weapon.try_fire(1.0));
        }

        assert!(!weapon.try_fire(1.0));
    }

    #[test]
    fn bazooka_fires_three_rockets_and_cannot_be_reloaded_test() {
        let mut weapon = Weapon::loaded(WeaponStats::BAZOOKA);

        for _ in 0..3 {
            assert!(weapon.try_fire(1.0));
            weapon.reload();
        }

        assert_eq!(weapon.amo(), 0);
        assert!(!weapon.try_fire(1.0));
    }

    #[test]
    fn bazooka_is_ready_again_after_waiting_with_the_trigger_released_test() {
        let mut weapon = Weapon::loaded(WeaponStats::BAZOOKA);
        assert!(weapon.try_fire(0.01));

        weapon.release_trigger(0.3);
        assert!(!weapon.try_fire(0.01));
        weapon.release_trigger(0.3);
        assert!(weapon.try_fire(0.01));
    }

    #[test]
    fn shotgun_fires_10_times_half_as_often_as_the_pistol_test() {
        let mut shotgun = Weapon::loaded(WeaponStats::SHOTGUN);
        assert!(shotgun.try_fire(0.01));
        assert!(!shotgun.try_fire(WeaponStats::PISTOL.fire_rate * 1.9));
        assert!(shotgun.try_fire(WeaponStats::PISTOL.fire_rate * 0.2));

        for _ in 0..8 {
            assert!(shotgun.try_fire(1.0));
        }
        assert!(!shotgun.try_fire(1.0));
    }

    #[test]
    fn releasing_the_trigger_reloads_the_pistol_test() {
        let mut weapon = Weapon::new(WeaponStats::PISTOL);
        weapon.release_trigger(0.01);

        assert_eq!(weapon, Weapon::loaded(WeaponStats::PISTOL));
    }

    #[test]
    fn machine_gun_fire_rate_test() {
        let mut weapon = Weapon::loaded(WeaponStats::MACHINE_GUN);

        // The cooldown starts at 0: the first shot is immediate
        assert!(weapon.try_fire(0.01));
        // 0.03s elapsed of the 0.06s fire rate
        assert!(!weapon.try_fire(0.03));
        // 0.07s elapsed
        assert!(weapon.try_fire(0.04));
    }

    #[test]
    fn pistol_fires_slower_than_machine_gun_test() {
        let mut pistol = Weapon::loaded(WeaponStats::PISTOL);
        let mut machine_gun = Weapon::loaded(WeaponStats::MACHINE_GUN);
        pistol.try_fire(0.01);
        machine_gun.try_fire(0.01);

        // 0.1s is longer than the machine gun fire rate, shorter than the pistol one
        assert!(machine_gun.try_fire(0.1));
        assert!(!pistol.try_fire(0.1));
    }
}
