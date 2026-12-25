//! Damage dealt by simply touching a target, such as the bite of a zombie.

use bevy::prelude::*;

use crate::combat::{Faction, Health, Hit};
use crate::game::GameSet;
use crate::math::world_to_ground;
use crate::physics::Hitbox;

/// How long a target is safe from other contacts after one, so a horde does not kill it at once
const PROTECTION_SECS: f32 = 1.0;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        contact_hit_system
            .in_set(GameSet::Collision)
            // What was just shot dead does not bite
            .after(super::projectile::projectile_hit_system)
            .after(super::explosion::explosion_hit_system)
            .after(super::boomerang::boomerang_hit_system),
    );
}

/// Health points removed from the other side by touching it
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactDamage(pub u32);

/// Makes an entity vulnerable to contacts, and protects it for a moment after each of them
#[derive(Component, Debug, Default)]
pub struct ContactProtection {
    remaining_secs: f32,
}

/// Each target touched by something of the other side is damaged, unless it is still protected
fn contact_hit_system(
    time: Res<Time>,
    attackers: Query<
        (&Transform, &Hitbox, &Faction, &ContactDamage, &Health),
        Without<ContactProtection>,
    >,
    mut targets: Query<(
        Entity,
        &Transform,
        &Hitbox,
        &Faction,
        &mut Health,
        &mut ContactProtection,
    )>,
    mut hits: MessageWriter<Hit>,
) {
    for (target, transform, hitbox, faction, mut health, mut protection) in targets.iter_mut() {
        protection.remaining_secs = (protection.remaining_secs - time.delta_secs()).max(0.);
        if protection.remaining_secs > 0. || health.is_dead() {
            continue;
        }
        let position = world_to_ground(transform.translation);

        let touching = attackers.iter().find(
            |(attacker_transform, attacker_hitbox, attacker_faction, _, attacker_health)| {
                attacker_faction.is_hostile_to(*faction)
                    && !attacker_health.is_dead()
                    && attacker_hitbox.collides_with(
                        world_to_ground(attacker_transform.translation),
                        hitbox,
                        position,
                    )
            },
        );

        if let Some((attacker_transform, _, _, damage, _)) = touching {
            health.take_damage(damage.0);
            protection.remaining_secs = PROTECTION_SECS;
            hits.write(Hit {
                target,
                direction: position - world_to_ground(attacker_transform.translation),
                is_fatal: health.is_dead(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// A world with a player at the center, and biting zombies at the given positions
    fn world_with_zombies(positions: &[Vec2], zombie_health: Health) -> (World, Entity) {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Messages<Hit>>();
        for position in positions {
            world.spawn((
                Transform::from_xyz(position.x, 0., -position.y),
                Hitbox(Vec2::splat(40.)),
                Faction::Ennemy,
                ContactDamage(1),
                zombie_health,
            ));
        }
        let player = world
            .spawn((
                Transform::default(),
                Hitbox(Vec2::splat(40.)),
                Faction::Player,
                Health::new(5),
                ContactProtection::default(),
            ))
            .id();
        (world, player)
    }

    /// The health of the player after some more time in contact
    fn health_after(world: &mut World, player: Entity, secs: f32) -> u32 {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(secs));
        world.run_system_once(contact_hit_system).unwrap();
        world.get::<Health>(player).unwrap().current()
    }

    #[test]
    fn horde_bites_once_then_again_after_the_protection() {
        let (mut world, player) = world_with_zombies(&[Vec2::ZERO; 3], Health::new(3));

        assert_eq!(health_after(&mut world, player, 0.01), 4);
        assert_eq!(health_after(&mut world, player, PROTECTION_SECS / 2.), 4);
        assert_eq!(health_after(&mut world, player, PROTECTION_SECS), 3);
        assert_eq!(world.resource::<Messages<Hit>>().len(), 2);
    }

    #[test]
    fn distant_zombie_does_not_bite() {
        let (mut world, player) = world_with_zombies(&[Vec2::new(60., 0.)], Health::new(3));

        assert_eq!(health_after(&mut world, player, 0.01), 5);
    }

    #[test]
    fn dead_zombie_does_not_bite() {
        let mut dead = Health::new(3);
        dead.take_damage(3);
        let (mut world, player) = world_with_zombies(&[Vec2::ZERO], dead);

        assert_eq!(health_after(&mut world, player, 0.01), 5);
    }
}
