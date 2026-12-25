//! The death of a zombie: the impact of the last projectile throws it on the ground, where it fades
//! out.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{ai, Ennemy, EnnemyKind};
use crate::animation::WalkAnimation;
use crate::combat::{Aim, ContactDamage, Faction, Health, Hit, Weapon};
use crate::game::GameSet;
use crate::math::{facing_rotation, ground_to_world, world_to_ground};
use crate::model::{FlashingPart, ModelAssets};
use crate::physics::{Body, Hitbox, Movement, Obstacles};
use crate::progression::PointValue;
use crate::wander::Wander;

const FALL_DURATION_SECS: f32 = 0.45;
/// Time spent lying on the ground before fading out
const LYING_DURATION_SECS: f32 = 0.35;
const FADE_DURATION_SECS: f32 = 0.6;
/// How far the impact throws the zombie
const KNOCKBACK_DISTANCE: f32 = 50.0;
/// How high the feet leave the ground during the fall
const HOP_HEIGHT: f32 = 14.0;
/// Radius of the feet of a corpse, which stay out of the obstacles
const CORPSE_RADIUS: f32 = 10.0;
/// Half the thickness of a model of normal size: keeps it on the ground, not in it, once it lies down
const LYING_HEIGHT: f32 = 7.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, prepare_fade_system).add_systems(
        Update,
        (
            // Before `Cleanup`, which despawns whatever is dead
            turn_into_corpse_system.in_set(GameSet::Resolution),
            (animate_corpse_system, start_fade_system, fade_system)
                .chain()
                .in_set(GameSet::Presentation),
        ),
    );
}

/// What makes a zombie alive for the rules of the game. Without them it is only a model: nothing
/// hits it, and it makes room for another zombie.
type Life = (
    (Ennemy, EnnemyKind),
    (Movement, Aim),
    (Hitbox, Body),
    Health,
    Faction,
    PointValue,
    ContactDamage,
    (ai::Chase, Wander),
    Weapon,
    ai::ReloadCooldown,
    WalkAnimation,
);

/// A dead zombie, thrown on the ground
#[derive(Component)]
struct Corpse {
    elapsed_secs: f32,
    standing: Transform,
    lying: Transform,
}

impl Corpse {
    /// The corpse of a zombie standing at `standing`, killed by a hit going along `hit_direction`.
    /// The obstacles stop it.
    fn new(
        kind: EnnemyKind,
        standing: Transform,
        hit_direction: Vec2,
        obstacles: &Obstacles,
    ) -> Self {
        let facing = world_to_ground(*standing.forward());
        let impact = hit_direction.normalize_or(-facing);
        let start = world_to_ground(standing.translation);
        let position = obstacles.walk(start, start + impact * KNOCKBACK_DISTANCE, CORPSE_RADIUS);

        // Hit from the front it falls on its back, hit from behind it falls on its face. A dog turns
        // to fall on its side.
        let axis = if kind.falls_on_its_side() {
            impact.perp()
        } else {
            impact
        };
        let facing = if facing.dot(axis) > 0. { axis } else { -axis };
        let tipping_axis = Vec3::Y.cross(ground_to_world(impact, 0.));
        let lying_rotation =
            Quat::from_axis_angle(tipping_axis, FRAC_PI_2) * facing_rotation(facing);

        let lying_height = LYING_HEIGHT * standing.scale.y;

        Corpse {
            elapsed_secs: 0.,
            standing,
            lying: Transform::from_translation(ground_to_world(position, lying_height))
                .with_rotation(lying_rotation),
        }
    }

    /// Where the model is in its fall
    fn transform(&self) -> Transform {
        let progress = (self.elapsed_secs / FALL_DURATION_SECS).min(1.);
        // Thrown at once then slowed down, while it tips over faster and faster
        let slide = 1. - (1. - progress).powi(2);
        let tilt = progress.powi(2);

        let mut translation = self
            .standing
            .translation
            .lerp(self.lying.translation, slide);
        translation.y += HOP_HEIGHT * (progress * PI).sin();

        Transform::from_translation(translation)
            .with_rotation(self.standing.rotation.slerp(self.lying.rotation, tilt))
            .with_scale(self.standing.scale)
    }

    /// From 1 to 0 while it fades out
    fn opacity(&self) -> f32 {
        let fading_secs = self.elapsed_secs - FALL_DURATION_SECS - LYING_DURATION_SECS;

        (1. - fading_secs / FADE_DURATION_SECS).clamp(0., 1.)
    }
}

/// The materials of a single corpse. The other zombies share theirs, which shall stay opaque.
#[derive(Component)]
struct FadingMaterials(Vec<Handle<StandardMaterial>>);

/// Draw something transparent from the launch, hidden below the ground.
///
/// The GPU prepares its transparency shader the first time it is needed. Without this, the first
/// corpse to fade out would disappear until the shader is ready.
fn prepare_fade_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(transparent(StandardMaterial::default()));
    commands.spawn((
        models.box_part((Vec3::ONE, Vec3::NEG_Y * 10., &material)),
        NotShadowCaster,
    ));
}

fn transparent(material: StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        ..material
    }
}

/// Throw the zombies killed this frame on the ground, instead of letting them be despawned
fn turn_into_corpse_system(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    obstacles: Res<Obstacles>,
    ennemies: Query<(&EnnemyKind, &Transform), With<Ennemy>>,
) {
    for hit in hits.read().filter(|hit| hit.is_fatal) {
        if let Ok((kind, transform)) = ennemies.get(hit.target) {
            commands
                .entity(hit.target)
                .remove::<Life>()
                .insert(Corpse::new(*kind, *transform, hit.direction, &obstacles));
        }
    }
}

/// Play the fall, and despawn the corpses that faded out
fn animate_corpse_system(
    mut commands: Commands,
    time: Res<Time>,
    mut corpses: Query<(Entity, &mut Corpse, &mut Transform)>,
) {
    for (entity, mut corpse, mut transform) in corpses.iter_mut() {
        corpse.elapsed_secs += time.delta_secs();
        *transform = corpse.transform();

        if corpse.opacity() == 0. {
            commands.entity(entity).despawn();
        }
    }
}

/// Give its own transparent materials to every corpse that starts to fade out
fn start_fade_system(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    corpses: Query<(Entity, &Corpse), Without<FadingMaterials>>,
    children: Query<&Children>,
    parts: Query<&FlashingPart>,
) {
    for (entity, corpse) in corpses.iter() {
        if corpse.opacity() == 1. {
            continue;
        }

        let mut fading_materials = HashMap::new();
        for descendant in children.iter_descendants(entity) {
            let Ok(part) = parts.get(descendant) else {
                continue;
            };
            let Some(material) = materials.get(&part.material).cloned() else {
                continue;
            };
            let fading_material = fading_materials
                .entry(part.material.id())
                .or_insert_with(|| materials.add(transparent(material)));
            commands
                .entity(descendant)
                .insert((MeshMaterial3d(fading_material.clone()), NotShadowCaster));
        }
        commands
            .entity(entity)
            .insert(FadingMaterials(fading_materials.into_values().collect()));
    }
}

fn fade_system(
    mut materials: ResMut<Assets<StandardMaterial>>,
    corpses: Query<(&Corpse, &FadingMaterials)>,
) {
    for (corpse, fading_materials) in corpses.iter() {
        for handle in &fading_materials.0 {
            if let Some(mut material) = materials.get_mut(handle) {
                material.base_color.set_alpha(corpse.opacity());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::clamp_to_arena;
    use crate::physics::Obstacle;

    const DEATH_DURATION_SECS: f32 = FALL_DURATION_SECS + LYING_DURATION_SECS + FADE_DURATION_SECS;

    /// A corpse `elapsed_secs` after a hit going right, on a zombie looking along `facing`
    fn corpse_after(elapsed_secs: f32, facing: Vec2) -> Corpse {
        let standing = Transform::from_rotation(facing_rotation(facing));

        Corpse {
            elapsed_secs,
            ..Corpse::new(EnnemyKind::Walker, standing, Vec2::X, &Obstacles::default())
        }
    }

    #[test]
    fn fall_starts_from_the_standing_position() {
        let corpse = corpse_after(0., Vec2::Y);

        assert_eq!(corpse.transform().translation, Vec3::ZERO);
        assert!(corpse.transform().up().dot(Vec3::Y) > 0.999);
    }

    #[test]
    fn corpse_is_thrown_along_the_hit_and_lies_down() {
        for facing in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::new(0.3, -0.8)] {
            let transform = corpse_after(FALL_DURATION_SECS, facing).transform();

            let expected_position = Vec3::new(KNOCKBACK_DISTANCE, LYING_HEIGHT, 0.);
            assert!(transform.translation.distance(expected_position) < 1e-2);
            // The head is further along the hit than the feet
            assert!(transform.up().dot(Vec3::X) > 0.999);
        }
    }

    #[test]
    fn corpse_keeps_its_size() {
        let standing = Transform::from_scale(Vec3::splat(1.5));
        let mut corpse = Corpse::new(
            EnnemyKind::Bodybuilder,
            standing,
            Vec2::X,
            &Obstacles::default(),
        );

        assert_eq!(corpse.transform().scale, standing.scale);
        corpse.elapsed_secs = FALL_DURATION_SECS;
        assert_eq!(corpse.transform().scale, standing.scale);
        assert!((corpse.transform().translation.y - LYING_HEIGHT * 1.5).abs() < 1e-3);
    }

    #[test]
    fn zombie_hit_from_the_front_falls_on_its_back() {
        let from_front = corpse_after(FALL_DURATION_SECS, Vec2::NEG_X).transform();
        let from_behind = corpse_after(FALL_DURATION_SECS, Vec2::X).transform();

        assert!(from_front.forward().dot(Vec3::Y) > 0.999);
        assert!(from_behind.forward().dot(Vec3::NEG_Y) > 0.999);
    }

    #[test]
    fn dog_falls_on_its_side() {
        for facing in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::new(0.3, -0.8)] {
            let standing = Transform::from_rotation(facing_rotation(facing));
            let mut dog = Corpse::new(EnnemyKind::Dog, standing, Vec2::X, &Obstacles::default());
            dog.elapsed_secs = FALL_DURATION_SECS;

            // Along the ground, neither its nose nor its tail in the air
            assert!(dog.transform().forward().y.abs() < 1e-3);
            assert!(dog.transform().up().dot(Vec3::X) > 0.999);
        }
    }

    #[test]
    fn slow_hit_throws_as_far_as_a_fast_one() {
        let slow = Corpse::new(
            EnnemyKind::Walker,
            Transform::default(),
            Vec2::new(0.1, 0.),
            &Obstacles::default(),
        );
        let fast = Corpse::new(
            EnnemyKind::Walker,
            Transform::default(),
            Vec2::X,
            &Obstacles::default(),
        );

        assert_eq!(slow.lying.translation, fast.lying.translation);
    }

    #[test]
    fn corpse_stays_inside_the_arena() {
        let edge = clamp_to_arena(Vec2::new(5000., 0.));
        let standing = Transform::from_translation(ground_to_world(edge, 0.));
        let corpse = Corpse::new(EnnemyKind::Walker, standing, Vec2::X, &Obstacles::default());

        assert_eq!(world_to_ground(corpse.lying.translation), edge);
    }

    #[test]
    fn corpse_is_not_thrown_into_a_wall() {
        let wall = Obstacle::block(Vec2::new(40., 0.), Vec2::new(20., 200.), Vec2::X);
        let corpse = Corpse::new(
            EnnemyKind::Walker,
            Transform::default(),
            Vec2::X,
            &Obstacles::new(&[wall]),
        );

        let position = world_to_ground(corpse.lying.translation);
        assert!(
            (position.x - (30. - CORPSE_RADIUS)).abs() < 1e-3,
            "{position}"
        );
    }

    #[test]
    fn corpse_fades_out_after_lying_on_the_ground() {
        let opacity_after = |secs| corpse_after(secs, Vec2::Y).opacity();

        assert_eq!(opacity_after(FALL_DURATION_SECS), 1.);
        let half_faded = opacity_after(DEATH_DURATION_SECS - FADE_DURATION_SECS / 2.);
        assert!((half_faded - 0.5).abs() < 1e-3);
        assert_eq!(opacity_after(DEATH_DURATION_SECS + 0.01), 0.);
    }
}
