//! Projectiles: launching them, their range, and the damage or the explosion they cause on contact.

use bevy::prelude::*;

use crate::combat::boomerang::spawn_boomerang;
use crate::combat::explosion::{spawn_explosion, Blast};
use crate::combat::weapon::Shot;
use crate::combat::{Faction, Health, Hit, Weapon, WeaponStats};
use crate::game::{despawn_on_restart, is_outside_arena, GameSet};
use crate::math::{facing_rotation, ground_to_world, world_to_ground};
use crate::model::ModelAssets;
use crate::physics::{Hitbox, Movement, Obstacles};

const PROJECTILE_HITBOX: Hitbox = Hitbox(Vec2::new(10., 10.));
/// Height of the guns of the characters. Projectiles fly flat, so it is only visual.
pub const PROJECTILE_HEIGHT: f32 = 45.0;
/// Health points removed by a projectile that does not explode
const PROJECTILE_DAMAGE: u32 = 1;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            despawn_spent_projectiles_system.in_set(GameSet::Behavior),
            projectile_hit_system.in_set(GameSet::Collision),
        ),
    );
}

/// A projectile in flight, which disappears past its range
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Projectile {
    origin: Vec2,
    range: f32,
    /// The explosion it sets off at the end of its flight, whether it hits something or not, if any
    blast: Option<Blast>,
}

impl Projectile {
    pub fn new(origin: Vec2, range: f32, blast: Option<Blast>) -> Self {
        Projectile {
            origin,
            range,
            blast,
        }
    }

    /// True when the projectile went past its range, or is about to leave the play area
    fn is_spent(&self, position: Vec2, direction: Vec2) -> bool {
        self.origin.distance(position) > self.range || is_outside_arena(position + direction)
    }
}

/// Pull the trigger of a weapon for this frame. When it fires, launch its shot from
/// `position` towards `direction`, on the shooter's side.
pub fn fire_weapon(
    commands: &mut Commands,
    models: &ModelAssets,
    weapon: &mut Weapon,
    delta_secs: f32,
    faction: Faction,
    position: Vec2,
    direction: Vec2,
) {
    if !weapon.try_fire(delta_secs) {
        return;
    }
    let stats = weapon.stats();

    match stats.shot {
        Shot::Bullet | Shot::Rocket(_) => {
            spawn_projectile(commands, models, stats, faction, position, direction);
        }
        Shot::Spread { bullets, angle } => {
            for direction in spread(direction, bullets, angle) {
                spawn_projectile(commands, models, stats, faction, position, direction);
            }
        }
        Shot::Boomerang { max_hits } => {
            spawn_boomerang(
                commands, models, stats, max_hits, faction, position, direction,
            );
        }
    }
}

/// The directions of several bullets fired at once, `angle` apart and centered on `direction`
fn spread(direction: Vec2, bullets: u32, angle: f32) -> impl Iterator<Item = Vec2> {
    let middle = (bullets as f32 - 1.) / 2.;

    (0..bullets)
        .map(move |bullet| Vec2::from_angle((bullet as f32 - middle) * angle).rotate(direction))
}

fn spawn_projectile(
    commands: &mut Commands,
    models: &ModelAssets,
    stats: WeaponStats,
    faction: Faction,
    position: Vec2,
    direction: Vec2,
) {
    let blast = match stats.shot {
        Shot::Rocket(blast) => Some(blast),
        _ => None,
    };

    commands
        .spawn((
            Transform::from_translation(ground_to_world(position, PROJECTILE_HEIGHT))
                .with_rotation(facing_rotation(direction)),
            Visibility::default(),
            Projectile::new(position, stats.range, blast),
            Movement::new(stats.projectile_speed, direction),
            PROJECTILE_HITBOX,
            faction,
            despawn_on_restart(),
        ))
        .with_children(|projectile| {
            match faction {
                _ if blast.is_some() => models.spawn_rocket(projectile),
                Faction::Player => {
                    projectile.spawn(models.player_projectile());
                }
                Faction::Ennemy => {
                    projectile.spawn(models.ennemy_projectile());
                }
            };
        });
}

/// Despawn the projectiles past their range, leaving the play area or stopped by an obstacle. Rockets
/// explode there.
fn despawn_spent_projectiles_system(
    mut commands: Commands,
    time: Res<Time>,
    obstacles: Res<Obstacles>,
    query: Query<(Entity, &Projectile, &Movement, &Transform, &Faction)>,
) {
    for (entity, projectile, movement, transform, faction) in query.iter() {
        let position = world_to_ground(transform.translation);
        // Where it was at the last frame: a fast one could go through a wall between two frames
        let last_position = position - movement.step(time.delta_secs());
        let impact = obstacles.projectile_impact(last_position, position);
        if impact.is_none() && !projectile.is_spent(position, movement.direction()) {
            continue;
        }
        let position = impact.unwrap_or(position);

        if let Some(blast) = projectile.blast {
            spawn_explosion(&mut commands, blast, *faction, position);
        }
        commands.entity(entity).despawn();
    }
}

/// Each projectile touching a living target of the other side disappears. It either damages this
/// single target, or sets off an explosion, which does all the damage.
pub(super) fn projectile_hit_system(
    mut commands: Commands,
    projectiles: Query<(
        Entity,
        &Projectile,
        &Transform,
        &Movement,
        &Hitbox,
        &Faction,
    )>,
    mut targets: Query<(Entity, &Transform, &Hitbox, &Faction, &mut Health)>,
    mut hits: MessageWriter<Hit>,
) {
    for (
        projectile_entity,
        projectile,
        projectile_transform,
        movement,
        projectile_hitbox,
        projectile_faction,
    ) in projectiles.iter()
    {
        let projectile_position = world_to_ground(projectile_transform.translation);

        let touched_target = targets.iter_mut().find(
            |(_, target_transform, target_hitbox, target_faction, health)| {
                projectile_faction.is_hostile_to(**target_faction)
                    && !health.is_dead()
                    && projectile_hitbox.collides_with(
                        projectile_position,
                        target_hitbox,
                        world_to_ground(target_transform.translation),
                    )
            },
        );

        if let Some((target_entity, _, _, _, mut health)) = touched_target {
            if let Some(blast) = projectile.blast {
                spawn_explosion(
                    &mut commands,
                    blast,
                    *projectile_faction,
                    projectile_position,
                );
            } else {
                health.take_damage(PROJECTILE_DAMAGE);
                hits.write(Hit {
                    target: target_entity,
                    direction: movement.direction(),
                    is_fatal: health.is_dead(),
                });
            }
            commands.entity(projectile_entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn projectile_out_of_range() {
        let projectile = Projectile::new(Vec2::new(-400., 0.), 500., None);

        assert!(projectile.is_spent(Vec2::new(200., 0.), Vec2::X));
    }

    #[test]
    fn spread_is_centered_on_the_aim() {
        let directions: Vec<Vec2> = spread(Vec2::Y, 5, 0.2).collect();

        assert_eq!(directions.len(), 5);
        assert!(directions[2].distance(Vec2::Y) < 1e-5);
        for pair in directions.windows(2) {
            assert!((pair[0].angle_to(pair[1]) - 0.2).abs() < 1e-5);
        }
    }

    #[test]
    fn projectile_still_in_range() {
        let projectile = Projectile::new(Vec2::new(15., 20.), 500., None);

        assert!(!projectile.is_spent(Vec2::new(50., 20.), Vec2::X));
    }

    #[test]
    fn projectile_leaving_arena_is_spent() {
        let projectile = Projectile::new(Vec2::ZERO, 5000., None);
        let arena_edge = crate::game::clamp_to_arena(Vec2::new(5000., 0.));

        assert!(projectile.is_spent(arena_edge, Vec2::X));
        assert!(!projectile.is_spent(arena_edge, -Vec2::X));
    }

    /// A world with two targets of the `targets` side at the center, both touched by a projectile
    /// of the player, after the hit
    fn world_after_hit_on(targets: Faction) -> World {
        let mut world = World::new();
        world.init_resource::<Messages<Hit>>();
        for _ in 0..2 {
            world.spawn((
                Transform::default(),
                Hitbox(Vec2::splat(40.)),
                targets,
                Health::new(1),
            ));
        }
        world.spawn((
            Transform::default(),
            PROJECTILE_HITBOX,
            Faction::Player,
            Projectile::new(Vec2::ZERO, 500., None),
            Movement::new(1000., Vec2::X),
        ));
        world.run_system_once(projectile_hit_system).unwrap();
        world
    }

    fn count_dead(world: &mut World) -> usize {
        let mut query = world.query::<&Health>();
        query.iter(world).filter(|health| health.is_dead()).count()
    }

    fn count_projectiles(world: &mut World) -> usize {
        world.query::<&Projectile>().iter(world).count()
    }

    #[test]
    fn projectile_hits_a_single_ennemy_and_disappears() {
        let mut world = world_after_hit_on(Faction::Ennemy);

        assert_eq!(count_dead(&mut world), 1);
        assert_eq!(count_projectiles(&mut world), 0);
        let mut hits = world.resource_mut::<Messages<Hit>>();
        let hits: Vec<Hit> = hits.drain().collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].is_fatal);
        assert_eq!(hits[0].direction, Vec2::X);
    }

    #[test]
    fn projectile_goes_through_its_own_side() {
        let mut world = world_after_hit_on(Faction::Player);

        assert_eq!(count_dead(&mut world), 0);
        assert_eq!(count_projectiles(&mut world), 1);
    }
}
