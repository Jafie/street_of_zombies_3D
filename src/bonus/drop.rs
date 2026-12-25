//! Bonus drops: they appear at random, and never too late. They wait on the ground, and are picked up
//! on contact.

use std::f32::consts::TAU;
use std::ops::Range;

use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rand::Rng;

use crate::bonus::{BonusKind, BonusSlot};
use crate::combat::Weapon;
use crate::game::{despawn_on_restart, is_outside_arena, random_position_around};
use crate::math::{ground_to_world, world_to_ground};
use crate::model::ModelAssets;
use crate::physics::{Hitbox, Obstacles};
use crate::player::{Player, PLAYER_BODY};

const BONUS_TIME_ON_GROUND: f32 = 8.0;
const BONUS_DROP_HITBOX: Hitbox = Hitbox(Vec2::new(20., 20.));
const MAXIMUM_NUMBER_OF_BONUS_ON_MAP: usize = 1;
const BONUS_SPAWN_CHANCE_PER_SECOND: f32 = 0.05;
/// Longest time the player waits for a drop near them: then one appears for sure
const GUARANTEED_BONUS_SECS: f32 = 15.0;
/// How far from the player it appears: not right on them, but reached within a second
const NEAR_PLAYER: Range<f32> = 120.0..260.0;
/// Places tried near the player before looking further
const NEAR_PLAYER_TRIES: usize = 60;
/// Free space around a new drop, for the player to reach it
const DROP_CLEARANCE: f32 = 25.0;

/// Height at which a drop floats
const FLOATING_HEIGHT: f32 = 28.0;
/// How far a drop goes up and down around its height
const FLOATING_AMPLITUDE: f32 = 4.0;
const FLOATING_PERIOD_SECS: f32 = 1.6;
/// Time a drop takes to turn around itself
const SPIN_PERIOD_SECS: f32 = 2.4;
/// Light thrown on the ground by a drop
const GLOW_INTENSITY: f32 = 2.0e7;
const GLOW_RANGE: f32 = 160.0;

/// A bonus drop waiting on the map to be picked up
#[derive(Component, Debug)]
pub struct BonusDrop {
    kind: BonusKind,
    remaining_time_on_ground: f32,
}

impl BonusDrop {
    fn new(kind: BonusKind) -> Self {
        BonusDrop {
            kind,
            remaining_time_on_ground: BONUS_TIME_ON_GROUND,
        }
    }

    /// Reduce the time left on the ground. True when the drop has expired.
    fn tick_on_ground(&mut self, delta_secs: f32) -> bool {
        self.remaining_time_on_ground -= delta_secs;
        self.remaining_time_on_ground <= 0.0
    }
}

/// True when a new bonus drop shall be spawned this frame
///
/// # Arguments
///
/// * `roll` - A random number in the range [0, 1)
/// * `delta_secs` - The time elapsed since the last frame, so the spawn chance does not depend on the frame rate
/// * `bonus_on_map` - The number of bonus drops currently on the map
fn is_bonus_spawn_triggered(roll: f32, delta_secs: f32, bonus_on_map: usize) -> bool {
    bonus_on_map < MAXIMUM_NUMBER_OF_BONUS_ON_MAP
        && roll < BONUS_SPAWN_CHANCE_PER_SECOND * delta_secs
}

/// Time spent without any new drop near the player
#[derive(Resource, Default)]
pub(super) struct BonusWait(f32);

impl BonusWait {
    /// Let time pass. True when a drop shall appear now, whatever the luck.
    fn tick(&mut self, delta_secs: f32) -> bool {
        self.0 += delta_secs;
        self.0 >= GUARANTEED_BONUS_SECS
    }

    /// Start waiting again if this drop is near enough. One that the player may not see does not
    /// count.
    fn notice_drop(&mut self, distance_from_player: f32) {
        if distance_from_player <= NEAR_PLAYER.end {
            self.0 = 0.;
        }
    }
}

pub(super) fn reset_bonus_wait_system(mut wait: ResMut<BonusWait>) {
    *wait = BonusWait::default();
}

/// Somewhere around the player where they can step
fn random_drop_position(player_position: Vec2, obstacles: &Obstacles) -> Vec2 {
    loop {
        let position = random_position_around(player_position);
        if obstacles.is_free(position, DROP_CLEARANCE) {
            return position;
        }
    }
}

/// A place next to the player, straight ahead if possible: behind a wall, it could be a long way
fn near_drop_position(player_position: Vec2, obstacles: &Obstacles, rng: &mut impl Rng) -> Vec2 {
    let places: Vec<Vec2> = (0..NEAR_PLAYER_TRIES)
        .map(|_| {
            let direction = Vec2::from_angle(rng.gen_range(0.0..TAU));
            player_position + direction * rng.gen_range(NEAR_PLAYER)
        })
        .filter(|place| !is_outside_arena(*place) && obstacles.is_free(*place, DROP_CLEARANCE))
        .collect();

    places
        .iter()
        // The player may be against a wall themselves: only the middle of the way matters
        .find(|place| obstacles.is_way_free(player_position, **place, PLAYER_BODY.0 / 2.))
        .or(places.first())
        .copied()
        .unwrap_or_else(|| random_drop_position(player_position, obstacles))
}

/// Despawn the drops left on the ground for too long
pub(super) fn expire_bonus_drops_system(
    mut commands: Commands,
    time: Res<Time>,
    mut drops: Query<(Entity, &mut BonusDrop)>,
) {
    for (entity, mut drop) in drops.iter_mut() {
        if drop.tick_on_ground(time.delta_secs()) {
            commands.entity(entity).despawn();
        }
    }
}

/// Give the bonus of each drop to the first entity with a bonus slot touching it
pub(super) fn pick_up_bonus_drops_system(
    mut commands: Commands,
    drops: Query<(Entity, &BonusDrop, &Transform, &Hitbox)>,
    mut receivers: Query<(&Transform, &Hitbox, &mut BonusSlot, &mut Weapon)>,
) {
    for (drop_entity, drop, drop_transform, drop_hitbox) in drops.iter() {
        let drop_position = world_to_ground(drop_transform.translation);

        let receiver = receivers
            .iter_mut()
            .find(|(receiver_transform, receiver_hitbox, _, _)| {
                receiver_hitbox.collides_with(
                    world_to_ground(receiver_transform.translation),
                    drop_hitbox,
                    drop_position,
                )
            });

        if let Some((_, _, mut bonus_slot, mut weapon)) = receiver {
            bonus_slot.apply(drop.kind, &mut weapon);
            commands.entity(drop_entity).despawn();
        }
    }
}

/// Randomly drop a new bonus around the player, or next to them when they waited for too long
pub(super) fn spawn_bonus_drops_system(
    mut spawner: DropSpawner,
    time: Res<Time>,
    obstacles: Res<Obstacles>,
    drops: Query<(), With<BonusDrop>>,
    player: Single<&Transform, With<Player>>,
    mut wait: ResMut<BonusWait>,
) {
    let player_position = world_to_ground(player.translation);
    let mut rng = rand::thread_rng();

    let position = if wait.tick(time.delta_secs()) {
        near_drop_position(player_position, &obstacles, &mut rng)
    } else if is_bonus_spawn_triggered(rng.gen::<f32>(), time.delta_secs(), drops.iter().count()) {
        random_drop_position(player_position, &obstacles)
    } else {
        return;
    };

    wait.notice_drop(position.distance(player_position));
    spawn_bonus_drop(&mut spawner, BonusKind::random(&mut rng), position);
}

/// Marks the floating model of a drop
#[derive(Component)]
pub(super) struct FloatingModel;

/// What it takes to spawn a drop
#[derive(SystemParam)]
pub(super) struct DropSpawner<'w, 's> {
    commands: Commands<'w, 's>,
    models: Res<'w, ModelAssets>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

fn spawn_bonus_drop(spawner: &mut DropSpawner, kind: BonusKind, position: Vec2) {
    let DropSpawner {
        commands,
        models,
        materials,
    } = spawner;
    let color = kind.color();
    let material = materials.add(StandardMaterial {
        base_color: color,
        emissive: color.to_linear() * 1.2,
        perceptual_roughness: 0.4,
        ..Default::default()
    });

    commands
        .spawn((
            Transform::from_translation(ground_to_world(position, 0.0)),
            Visibility::default(),
            BonusDrop::new(kind),
            BONUS_DROP_HITBOX,
            despawn_on_restart(),
        ))
        .with_children(|drop| {
            drop.spawn((
                FloatingModel,
                floating_transform(0.0),
                Visibility::default(),
            ))
            .with_children(|model| match kind {
                BonusKind::MachineGun => models.spawn_machine_gun(model, &material),
                BonusKind::Bazooka => models.spawn_bazooka(model, &material),
                BonusKind::Shotgun => models.spawn_shotgun(model, &material),
                BonusKind::Boomerang => models.spawn_boomerang(model, &material),
            });
            // The spot to step on
            drop.spawn((
                Mesh3d(models.ball.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_scale(BONUS_DROP_HITBOX.0.extend(3.0).xzy()),
                NotShadowCaster,
            ));
            drop.spawn((
                PointLight {
                    color,
                    intensity: GLOW_INTENSITY,
                    range: GLOW_RANGE,
                    ..Default::default()
                },
                Transform::from_xyz(0.0, FLOATING_HEIGHT * 1.6, 0.0),
            ));
        });
}

/// Where a drop is in its floating movement, `elapsed_secs` after the launch of the game
fn floating_transform(elapsed_secs: f32) -> Transform {
    let height =
        FLOATING_HEIGHT + FLOATING_AMPLITUDE * (elapsed_secs / FLOATING_PERIOD_SECS * TAU).sin();

    Transform::from_xyz(0.0, height, 0.0)
        .with_rotation(Quat::from_rotation_y(elapsed_secs / SPIN_PERIOD_SECS * TAU))
}

/// Make the drops float and spin, so they stand out
pub(super) fn float_bonus_drops_system(
    time: Res<Time>,
    mut models: Query<&mut Transform, With<FloatingModel>>,
) {
    for mut transform in models.iter_mut() {
        *transform = floating_transform(time.elapsed_secs_wrapped());
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::combat::WeaponStats;
    use crate::game::ARENA_HALF_SIZE;
    use crate::physics::Obstacle;

    #[test]
    fn bonus_drop_keeps_its_kind() {
        assert_eq!(
            BonusDrop::new(BonusKind::MachineGun).kind,
            BonusKind::MachineGun
        );
    }

    #[test]
    fn bonus_not_expired_before_time_on_ground() {
        let mut drop = BonusDrop::new(BonusKind::MachineGun);

        assert!(!drop.tick_on_ground(BONUS_TIME_ON_GROUND - 0.1));
    }

    #[test]
    fn bonus_expired_after_time_on_ground() {
        let mut drop = BonusDrop::new(BonusKind::MachineGun);

        drop.tick_on_ground(BONUS_TIME_ON_GROUND - 0.1);
        assert!(drop.tick_on_ground(0.2));
    }

    #[test]
    fn bonus_spawn_low_roll_triggers() {
        assert!(is_bonus_spawn_triggered(0.0, 0.016, 0));
    }

    #[test]
    fn bonus_spawn_high_roll_not_triggers() {
        assert!(!is_bonus_spawn_triggered(0.5, 0.016, 0));
    }

    #[test]
    fn bonus_spawn_blocked_when_map_is_full() {
        assert!(!is_bonus_spawn_triggered(
            0.0,
            0.016,
            MAXIMUM_NUMBER_OF_BONUS_ON_MAP
        ));
    }

    #[test]
    fn drop_is_guaranteed_after_15_seconds() {
        let mut wait = BonusWait::default();

        assert!(!wait.tick(14.9));
        assert!(wait.tick(0.2));
    }

    #[test]
    fn only_a_drop_near_the_player_restarts_the_wait() {
        let mut wait = BonusWait::default();
        wait.tick(14.9);

        wait.notice_drop(NEAR_PLAYER.end + 1.);
        assert!(wait.tick(0.2));

        wait.notice_drop(NEAR_PLAYER.end - 1.);
        assert!(!wait.tick(14.9));
    }

    #[test]
    fn guaranteed_drop_is_near_the_player_and_out_of_the_obstacles() {
        let wall = Obstacle::block(Vec2::new(100., 0.), Vec2::new(40., 2000.), Vec2::X);
        let obstacles = Obstacles::new(&[wall]);
        let mut rng = rand::thread_rng();

        // Against the wall, and in a corner of the arena
        for player in [Vec2::new(60., 0.), ARENA_HALF_SIZE] {
            for _ in 0..200 {
                let position = near_drop_position(player, &obstacles, &mut rng);

                assert!(NEAR_PLAYER.contains(&position.distance(player)));
                assert!(!is_outside_arena(position));
                assert!(obstacles.is_free(position, DROP_CLEARANCE));
                assert_eq!(position.x > 100., player.x > 100., "behind the wall");
            }
        }
    }

    #[test]
    fn floating_drop_never_touches_the_ground() {
        for step in 0..100 {
            assert!(floating_transform(step as f32 * 0.1).translation.y > 15.0);
        }
    }

    /// A world with a drop at the center, and someone able to pick it up at `position`
    fn world_with_drop(position: Vec2) -> (World, Entity, Entity) {
        let mut world = World::new();
        let drop = world
            .spawn((
                BonusDrop::new(BonusKind::MachineGun),
                Transform::default(),
                BONUS_DROP_HITBOX,
            ))
            .id();
        let receiver = world
            .spawn((
                Transform::from_translation(ground_to_world(position, 0.0)),
                Hitbox(Vec2::splat(35.0)),
                BonusSlot::default(),
                Weapon::new(WeaponStats::PISTOL),
            ))
            .id();
        world.run_system_once(pick_up_bonus_drops_system).unwrap();

        (world, drop, receiver)
    }

    fn has_bonus(world: &World, receiver: Entity) -> bool {
        let weapon = world.get::<Weapon>(receiver).unwrap();
        let bonus_slot = world.get::<BonusSlot>(receiver).unwrap();
        bonus_slot.status(weapon).is_some()
    }

    #[test]
    fn touched_drop_is_picked_up() {
        let (world, drop, receiver) = world_with_drop(Vec2::new(20.0, 0.0));

        assert!(world.get_entity(drop).is_err());
        assert!(has_bonus(&world, receiver));
        assert_eq!(
            world.get::<Weapon>(receiver).unwrap().stats(),
            WeaponStats::MACHINE_GUN
        );
    }

    #[test]
    fn distant_drop_stays_on_the_ground() {
        let (world, drop, receiver) = world_with_drop(Vec2::new(200.0, 0.0));

        assert!(world.get_entity(drop).is_ok());
        assert!(!has_bonus(&world, receiver));
    }
}
