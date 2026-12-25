//! Hurting and killing: health, sides, weapons, the projectiles they fire, their
//! explosions, boomerangs, and bites.

mod boomerang;
mod contact;
mod explosion;
mod health;
mod hit_flash;
mod projectile;
mod weapon;

#[cfg(test)]
pub use boomerang::Boomerang;
pub use contact::{ContactDamage, ContactProtection};
pub use health::Health;
pub use hit_flash::HitFlash;
#[cfg(test)]
pub use projectile::Projectile;
pub use projectile::{fire_weapon, PROJECTILE_HEIGHT};
pub use weapon::{Weapon, WeaponStats};

use bevy::prelude::*;

use crate::game::GameSet;

pub fn plugin(app: &mut App) {
    app.add_message::<Hit>()
        .add_plugins((
            projectile::plugin,
            explosion::plugin,
            boomerang::plugin,
            contact::plugin,
            hit_flash::plugin,
        ))
        .add_systems(Update, despawn_dead_system.in_set(GameSet::Cleanup));
}

/// The side an entity fights on. Attacks only hurt the other side.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faction {
    Player,
    Ennemy,
}

impl Faction {
    /// True when an attack from this side can hurt an entity of the `target` side
    fn is_hostile_to(self, target: Faction) -> bool {
        self != target
    }

    /// True when an attack from this side can hurt an entity of the `target` side, which is still alive
    fn can_hurt(self, target: Faction, health: &Health) -> bool {
        self.is_hostile_to(target) && !health.is_dead()
    }
}

/// Where an entity looks and fires, on the ground, when it is not where it moves. Of length 1.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Aim(pub Vec2);

/// Sent when an entity takes damage
#[derive(Message, Debug, Clone, Copy)]
pub struct Hit {
    pub target: Entity,
    /// Where the attack was heading, on the ground. Not always of length 1.
    pub direction: Vec2,
    /// True when this hit killed the target
    pub is_fatal: bool,
}

/// Remove health points from a target, and tell everyone about it
///
/// # Arguments
///
/// * `direction` - Where the attack was heading, on the ground
fn hurt(
    target: Entity,
    health: &mut Health,
    damage: u32,
    direction: Vec2,
    hits: &mut MessageWriter<Hit>,
) {
    health.take_damage(damage);
    hits.write(Hit {
        target,
        direction,
        is_fatal: health.is_dead(),
    });
}

/// Despawn every entity whose health reached zero
fn despawn_dead_system(mut commands: Commands, query: Query<(Entity, &Health)>) {
    for (entity, health) in query.iter() {
        if health.is_dead() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_attack_hurts_ennemy() {
        assert!(Faction::Player.is_hostile_to(Faction::Ennemy));
    }

    #[test]
    fn ennemy_attack_hurts_player() {
        assert!(Faction::Ennemy.is_hostile_to(Faction::Player));
    }

    #[test]
    fn attack_does_not_hurt_own_side() {
        assert!(!Faction::Player.is_hostile_to(Faction::Player));
        assert!(!Faction::Ennemy.is_hostile_to(Faction::Ennemy));
    }
}
