//! Boomerangs: they fly to the nearest target, then bounce from one to the next.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::combat::{Faction, Health, Hit, WeaponStats, PROJECTILE_HEIGHT};
use crate::game::{despawn_on_restart, is_outside_arena, GameSet};
use crate::math::{ground_to_world, world_to_ground};
use crate::model::ModelAssets;
use crate::physics::Hitbox;

const BOOMERANG_HITBOX: Hitbox = Hitbox(Vec2::new(24., 24.));
/// Health points removed by each hit
const BOOMERANG_DAMAGE: u32 = 1;
/// Time a boomerang takes to turn around itself
const SPIN_PERIOD_SECS: f32 = 0.35;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            fly_boomerangs_system.in_set(GameSet::Behavior),
            boomerang_hit_system
                .in_set(GameSet::Collision)
                .after(super::projectile::projectile_hit_system),
        ),
    );
}

/// A boomerang in flight
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Boomerang {
    speed: f32,
    /// Where it goes, of length 1
    heading: Vec2,
    /// Distance left to fly while there is nothing to hit
    range: f32,
    /// How many times it can still hit
    hits_left: u32,
    /// Everything it hit, the last one at the end
    already_hit: Vec<Entity>,
}

impl Boomerang {
    fn new(stats: WeaponStats, max_hits: u32, heading: Vec2) -> Self {
        Boomerang {
            speed: stats.projectile_speed,
            heading,
            range: stats.range,
            hits_left: max_hits,
            already_hit: Vec::new(),
        }
    }

    /// The next target, among the entities it can hurt: the nearest of those it has not hit yet,
    /// or else the nearest of the others. Never the one it has just hit.
    fn next_target(
        &self,
        position: Vec2,
        candidates: impl Iterator<Item = (Entity, Vec2)>,
    ) -> Option<(Entity, Vec2)> {
        candidates
            .filter(|(entity, _)| self.already_hit.last() != Some(entity))
            .map(|(entity, target)| {
                let is_already_hit = self.already_hit.contains(&entity);
                (is_already_hit, position.distance(target), entity, target)
            })
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|(_, _, entity, target)| (entity, target))
    }

    /// Fly for a frame, and give the new position. It never goes past its target.
    ///
    /// Without a target it goes straight ahead, up to its range, if it has not hit anything yet.
    /// `None` when it is over.
    fn fly(&mut self, position: Vec2, target: Option<Vec2>, delta_secs: f32) -> Option<Vec2> {
        let distance = self.speed * delta_secs;

        if let Some(target) = target {
            let to_target = target - position;
            self.heading = to_target.try_normalize().unwrap_or(self.heading);
            return Some(position + to_target.clamp_length_max(distance));
        }

        self.range -= distance;
        let next_position = position + self.heading * distance;
        let is_over =
            !self.already_hit.is_empty() || self.range < 0. || is_outside_arena(next_position);
        (!is_over).then_some(next_position)
    }
}

/// Throw a boomerang of the `faction` side
pub(super) fn spawn_boomerang(
    commands: &mut Commands,
    models: &ModelAssets,
    stats: WeaponStats,
    max_hits: u32,
    faction: Faction,
    position: Vec2,
    direction: Vec2,
) {
    commands
        .spawn((
            Transform::from_translation(ground_to_world(position, PROJECTILE_HEIGHT)),
            Visibility::default(),
            Boomerang::new(stats, max_hits, direction.normalize_or(Vec2::Y)),
            BOOMERANG_HITBOX,
            faction,
            despawn_on_restart(),
        ))
        .with_children(|boomerang| models.spawn_flying_boomerang(boomerang));
}

/// Move each boomerang to its next target, and despawn those without any
fn fly_boomerangs_system(
    mut commands: Commands,
    time: Res<Time>,
    mut boomerangs: Query<(Entity, &mut Boomerang, &Faction, &mut Transform)>,
    targets: Query<(Entity, &Transform, &Faction, &Health), Without<Boomerang>>,
) {
    for (entity, mut boomerang, faction, mut transform) in boomerangs.iter_mut() {
        let position = world_to_ground(transform.translation);
        let candidates = targets
            .iter()
            .filter(|(_, _, target_faction, health)| {
                faction.is_hostile_to(**target_faction) && !health.is_dead()
            })
            .map(|(target, transform, _, _)| (target, world_to_ground(transform.translation)));
        let target = boomerang
            .next_target(position, candidates)
            .map(|(_, position)| position);

        match boomerang.fly(position, target, time.delta_secs()) {
            Some(next_position) => {
                transform.translation = ground_to_world(next_position, transform.translation.y);
                transform.rotate_y(time.delta_secs() / SPIN_PERIOD_SECS * TAU);
            }
            None => commands.entity(entity).despawn(),
        }
    }
}

/// Each boomerang touching its target hurts it, and disappears after its last hit
pub(super) fn boomerang_hit_system(
    mut commands: Commands,
    mut boomerangs: Query<(Entity, &mut Boomerang, &Transform, &Hitbox, &Faction)>,
    mut targets: Query<(Entity, &Transform, &Hitbox, &Faction, &mut Health)>,
    mut hits: MessageWriter<Hit>,
) {
    for (entity, mut boomerang, transform, hitbox, faction) in boomerangs.iter_mut() {
        let position = world_to_ground(transform.translation);

        let candidates = targets
            .iter()
            .filter(|(_, _, _, target_faction, health)| {
                faction.is_hostile_to(**target_faction) && !health.is_dead()
            })
            .map(|(target, transform, ..)| (target, world_to_ground(transform.translation)));
        // It goes over anything else on its way, such as what it already hit
        let Some((target, target_position)) = boomerang.next_target(position, candidates) else {
            continue;
        };
        let Ok((_, _, target_hitbox, _, mut health)) = targets.get_mut(target) else {
            continue;
        };

        if hitbox.collides_with(position, target_hitbox, target_position) {
            health.take_damage(BOOMERANG_DAMAGE);
            hits.write(Hit {
                target,
                direction: boomerang.heading,
                is_fatal: health.is_dead(),
            });
            boomerang.already_hit.push(target);
            boomerang.hits_left -= 1;
            if boomerang.hits_left == 0 {
                commands.entity(entity).despawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::combat::weapon::Shot;

    const TOUGH: u32 = 10;

    /// The one of the bonus
    fn boomerang() -> Boomerang {
        let stats = WeaponStats::BOOMERANG;
        let Shot::Boomerang { max_hits } = stats.shot else {
            panic!("the boomerang bonus shall throw boomerangs");
        };
        Boomerang::new(stats, max_hits, Vec2::X)
    }

    /// A world with a boomerang of the player at the center, heading right, and targets of the
    /// `faction` side
    fn world_with(faction: Faction, targets: &[(Vec2, u32)]) -> (World, Vec<Entity>) {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Messages<Hit>>();
        world.spawn((
            boomerang(),
            Transform::default(),
            BOOMERANG_HITBOX,
            Faction::Player,
        ));
        let targets = targets
            .iter()
            .map(|(position, health)| {
                world
                    .spawn((
                        Transform::from_translation(ground_to_world(*position, 0.)),
                        Hitbox(Vec2::splat(40.)),
                        faction,
                        Health::new(*health),
                    ))
                    .id()
            })
            .collect();
        (world, targets)
    }

    fn is_flying(world: &mut World) -> bool {
        world.query::<&Boomerang>().iter(world).count() > 0
    }

    /// Let the boomerang fly until it disappears. The targets hit, in order.
    fn targets_hit(world: &mut World) -> Vec<Entity> {
        for _ in 0..600 {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            world.run_system_once(fly_boomerangs_system).unwrap();
            world.run_system_once(boomerang_hit_system).unwrap();
        }
        assert!(!is_flying(world));

        let mut hits = world.resource_mut::<Messages<Hit>>();
        hits.drain().map(|hit| hit.target).collect()
    }

    #[test]
    fn boomerang_hits_seven_different_ennemies_from_the_nearest() {
        // Each is the nearest of the previous one. The eighth is left alone.
        let positions =
            [100., 220., 340., 460., 580., 700., 820., 940.].map(|x| (Vec2::new(-x, 0.), TOUGH));
        let (mut world, targets) = world_with(Faction::Ennemy, &positions);

        assert_eq!(targets_hit(&mut world), targets[..7]);
        for target in &targets[..7] {
            assert_eq!(world.get::<Health>(*target).unwrap().current(), TOUGH - 1);
        }
    }

    #[test]
    fn new_ennemies_come_before_those_already_hit() {
        // Going back to the first one would be shorter than reaching the third one
        let positions = [100., 200., 600.].map(|x| (Vec2::new(x, 0.), TOUGH));
        let (mut world, targets) = world_with(Faction::Ennemy, &positions);

        let hits = targets_hit(&mut world);

        assert_eq!(hits.len(), 7);
        assert_eq!(hits[..3], targets);
    }

    #[test]
    fn boomerang_goes_back_and_forth_between_two_ennemies() {
        let positions = [(Vec2::new(100., 0.), TOUGH), (Vec2::new(-150., 50.), TOUGH)];
        let (mut world, targets) = world_with(Faction::Ennemy, &positions);
        let (a, b) = (targets[0], targets[1]);

        assert_eq!(targets_hit(&mut world), [a, b, a, b, a, b, a]);
    }

    #[test]
    fn boomerang_disappears_when_only_the_last_ennemy_hit_is_left() {
        let (mut world, targets) = world_with(Faction::Ennemy, &[(Vec2::new(100., 0.), TOUGH)]);
        assert_eq!(targets_hit(&mut world), targets);

        // The first one dies: once the second one is hit, there is nobody else
        let positions = [(Vec2::new(100., 0.), 1), (Vec2::new(200., 0.), TOUGH)];
        let (mut world, targets) = world_with(Faction::Ennemy, &positions);
        assert_eq!(targets_hit(&mut world), targets);
    }

    #[test]
    fn boomerang_without_any_ennemy_flies_straight_then_disappears() {
        let (mut world, _) = world_with(Faction::Player, &[(Vec2::new(100., 0.), TOUGH)]);
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(100));
        world.run_system_once(fly_boomerangs_system).unwrap();

        let transform = world
            .query_filtered::<&Transform, With<Boomerang>>()
            .single(&world)
            .unwrap();
        let position = world_to_ground(transform.translation);
        assert!(position.x > 50. && position.y.abs() < 1e-3);
        assert_eq!(targets_hit(&mut world), []);
    }
}
