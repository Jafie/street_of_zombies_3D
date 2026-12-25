//! Explosions: a red ball that grows on the ground, and hurts everything of the other side it
//! reaches.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::combat::{Faction, Health, Hit};
use crate::game::{despawn_on_restart, GameSet};
use crate::math::{ground_to_world, world_to_ground};
use crate::model::ModelAssets;
use crate::physics::Hitbox;

const EXPLOSION_DURATION_SECS: f32 = 0.5;
/// Radius when it starts: large enough to reach at once whatever set it off
const START_RADIUS: f32 = 20.0;
const EXPLOSION_COLOR: Color = Color::srgb(1.0, 0.06, 0.03);
/// Opacity when it starts. It then fades out as it grows.
const START_OPACITY: f32 = 0.6;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            grow_explosions_system.in_set(GameSet::Behavior),
            // After the projectiles: an explosion hurts from the frame that sets it off
            explosion_hit_system
                .in_set(GameSet::Collision)
                .after(super::projectile::projectile_hit_system),
            (light_explosions_system, show_explosions_system)
                .chain()
                .in_set(GameSet::Presentation),
        ),
    );
}

/// The power of an explosion
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blast {
    /// Distance reached once fully grown
    pub radius: f32,
    /// Health points removed from everything it reaches
    pub damage: u32,
}

/// An explosion in progress
#[derive(Component, Debug)]
pub(super) struct Explosion {
    blast: Blast,
    elapsed_secs: f32,
    /// Everything already hurt: an explosion hurts each target only once
    reached: Vec<Entity>,
}

impl Explosion {
    fn new(blast: Blast) -> Self {
        Explosion {
            blast,
            elapsed_secs: 0.,
            reached: Vec::new(),
        }
    }

    /// From 0 to 1 during the explosion
    fn progress(&self) -> f32 {
        (self.elapsed_secs / EXPLOSION_DURATION_SECS).min(1.)
    }

    /// Distance reached so far: it bursts out, then slows down
    fn radius(&self) -> f32 {
        START_RADIUS.lerp(self.blast.radius, 1. - (1. - self.progress()).powi(3))
    }

    fn opacity(&self) -> f32 {
        START_OPACITY * (1. - self.progress().powi(3))
    }
}

/// Set off an explosion of the `faction` side at a ground position
pub(super) fn spawn_explosion(
    commands: &mut Commands,
    blast: Blast,
    faction: Faction,
    position: Vec2,
) {
    commands.spawn((
        Explosion::new(blast),
        Transform::from_translation(ground_to_world(position, 0.)),
        Visibility::default(),
        faction,
        despawn_on_restart(),
    ));
}

/// Let the explosions grow, and despawn those that are over
fn grow_explosions_system(
    mut commands: Commands,
    time: Res<Time>,
    mut explosions: Query<(Entity, &mut Explosion)>,
) {
    for (entity, mut explosion) in explosions.iter_mut() {
        explosion.elapsed_secs += time.delta_secs();

        if explosion.progress() == 1. {
            commands.entity(entity).despawn();
        }
    }
}

/// Each explosion damages, once, every living target of the other side it has grown up to
pub(super) fn explosion_hit_system(
    mut explosions: Query<(&mut Explosion, &Transform, &Faction)>,
    mut targets: Query<(Entity, &Transform, &Hitbox, &Faction, &mut Health)>,
    mut hits: MessageWriter<Hit>,
) {
    for (mut explosion, transform, faction) in explosions.iter_mut() {
        let center = world_to_ground(transform.translation);

        for (target, target_transform, hitbox, target_faction, mut health) in targets.iter_mut() {
            let target_position = world_to_ground(target_transform.translation);

            if faction.is_hostile_to(*target_faction)
                && !health.is_dead()
                && !explosion.reached.contains(&target)
                && hitbox.touches_circle(target_position, center, explosion.radius())
            {
                explosion.reached.push(target);
                health.take_damage(explosion.blast.damage);
                hits.write(Hit {
                    target,
                    // Thrown away from the explosion
                    direction: target_position - center,
                    is_fatal: health.is_dead(),
                });
            }
        }
    }
}

/// Give a model to the new explosions. Each has its own material, to fade out on its own.
fn light_explosions_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    explosions: Query<Entity, Added<Explosion>>,
) {
    for entity in explosions.iter() {
        let material = materials.add(StandardMaterial {
            base_color: EXPLOSION_COLOR.with_alpha(START_OPACITY),
            alpha_mode: AlphaMode::Blend,
            // The same red everywhere, whatever the light around
            unlit: true,
            ..Default::default()
        });
        commands.entity(entity).insert((
            Mesh3d(models.ball.clone()),
            MeshMaterial3d(material),
            NotShadowCaster,
        ));
    }
}

/// Show the radius reached by the explosions
fn show_explosions_system(
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut explosions: Query<(
        &Explosion,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    for (explosion, mut transform, material) in explosions.iter_mut() {
        // The ball has a diameter of 1
        transform.scale = Vec3::splat(2. * explosion.radius());
        if let Some(mut material) = materials.get_mut(material) {
            material.base_color.set_alpha(explosion.opacity());
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    const BLAST: Blast = Blast {
        radius: 100.,
        damage: 5,
    };

    fn explosion_after(elapsed_secs: f32) -> Explosion {
        Explosion {
            elapsed_secs,
            ..Explosion::new(BLAST)
        }
    }

    /// A world with an explosion of the player at the center, and targets of the `targets` side
    fn world_with_explosion(
        explosion: Explosion,
        targets: Faction,
        positions: &[Vec2],
    ) -> (World, Vec<Entity>) {
        let mut world = World::new();
        world.init_resource::<Messages<Hit>>();
        world.spawn((explosion, Transform::default(), Faction::Player));
        let targets = positions
            .iter()
            .map(|position| {
                world
                    .spawn((
                        Transform::from_translation(ground_to_world(*position, 0.)),
                        Hitbox(Vec2::splat(40.)),
                        targets,
                        Health::new(12),
                    ))
                    .id()
            })
            .collect();
        (world, targets)
    }

    fn health_of(world: &World, targets: &[Entity]) -> Vec<u32> {
        targets
            .iter()
            .map(|target| world.get::<Health>(*target).unwrap().current())
            .collect()
    }

    #[test]
    fn explosion_grows_up_to_its_blast_radius_while_fading_out() {
        let steps: Vec<Explosion> = (0..=10)
            .map(|step| explosion_after(EXPLOSION_DURATION_SECS * step as f32 / 10.))
            .collect();

        assert_eq!(steps[0].radius(), START_RADIUS);
        assert_eq!(steps[10].radius(), BLAST.radius);
        assert_eq!(steps[0].opacity(), START_OPACITY);
        assert_eq!(steps[10].opacity(), 0.);
        for pair in steps.windows(2) {
            assert!(pair[0].radius() < pair[1].radius());
            assert!(pair[0].opacity() > pair[1].opacity());
        }
    }

    #[test]
    fn explosion_removes_its_damage_once_from_everything_around() {
        let around = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|side| side * 80.);
        let (mut world, targets) = world_with_explosion(
            explosion_after(EXPLOSION_DURATION_SECS),
            Faction::Ennemy,
            &around,
        );

        for _ in 0..3 {
            world.run_system_once(explosion_hit_system).unwrap();
        }

        assert_eq!(health_of(&world, &targets), [7; 4]);
        let hits: Vec<Hit> = world.resource_mut::<Messages<Hit>>().drain().collect();
        assert_eq!(hits.len(), 4);
        // Everything is thrown outwards
        for hit in hits {
            let index = targets.iter().position(|target| *target == hit.target);
            assert_eq!(hit.direction, around[index.unwrap()]);
        }
    }

    #[test]
    fn explosion_only_hurts_what_it_has_grown_up_to() {
        let (mut world, targets) = world_with_explosion(
            explosion_after(0.),
            Faction::Ennemy,
            &[Vec2::ZERO, Vec2::new(80., 0.), Vec2::new(200., 0.)],
        );

        world.run_system_once(explosion_hit_system).unwrap();
        assert_eq!(health_of(&world, &targets), [7, 12, 12]);

        let mut explosions = world.query::<&mut Explosion>();
        explosions.single_mut(&mut world).unwrap().elapsed_secs = EXPLOSION_DURATION_SECS;
        world.run_system_once(explosion_hit_system).unwrap();
        assert_eq!(health_of(&world, &targets), [7, 7, 12]);
    }

    #[test]
    fn explosion_does_not_hurt_its_own_side() {
        let (mut world, targets) =
            world_with_explosion(explosion_after(0.), Faction::Player, &[Vec2::ZERO]);

        world.run_system_once(explosion_hit_system).unwrap();

        assert_eq!(health_of(&world, &targets), [12]);
        assert!(world.resource::<Messages<Hit>>().is_empty());
    }
}
