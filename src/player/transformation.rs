//! The end of the player: they drop their gun, fall on their knees, and slowly turn into a zombie.
//! It then wanders in the city with the others, until the next game.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{Player, PLAYER_SPEED};
use crate::animation::Limb;
use crate::bonus::BonusSlot;
use crate::combat::{Aim, ContactProtection, Faction, Health, Weapon};
use crate::game::{despawn_on_restart, GameSet, GameState};
use crate::math::world_to_ground;
use crate::model::{
    player_arm_rest, zombie_arm_rest, ModelAssets, PlayerPart, PLAYER_GUN_POSITION,
    PLAYER_SHIN_LENGTH, PLAYER_THIGH_LENGTH,
};
use crate::physics::{Hitbox, Movement};
use crate::wander::Wander;

/// Time the player takes to become a zombie
pub const TRANSFORMATION_SECS: f32 = 4.0;
/// When their body jerks, in seconds after their death
pub const SPASMS: [f32; 3] = [1.0, 1.75, 2.45];
/// When they throw their head back
pub const GROWL: f32 = 3.05;
/// As fast as the most common zombie
const ZOMBIE_SPEED: f32 = PLAYER_SPEED * 0.5;

/// A value changing over time: its (seconds, value) points, joined by smooth steps
type Track = &'static [(f32, f32)];

// How the player moves. The seconds are those since their death, the angles are in radians.
/// From 0, standing, to 1, on the knees
const KNEELING: Track = &[(0., 0.), (0.5, 1.), (2.65, 1.), (3.35, 0.)];
/// How much they bend forwards
const HUNCH: Track = &[
    (0., 0.),
    (0.25, -0.15),
    (0.6, 0.3),
    (2.4, 0.4),
    (3.0, 0.3),
    (3.3, -0.12),
    (3.65, -0.12),
    (4., 0.16),
];
/// How much their head hangs. Not too much: their face shall be seen while it changes.
const HEAD_BOW: Track = &[
    (0., 0.),
    (0.2, -0.35),
    (0.65, 0.1),
    (1.0, 0.2),
    (1.45, -0.25),
    (2.0, -0.15),
    (2.5, 0.25),
    (GROWL, 0.2),
    (3.35, -0.5),
    (3.65, -0.5),
    (4., -0.05),
];
/// How much their head leans on a side: as a zombie, they never raise it again
const HEAD_TILT: Track = &[(0.4, 0.), (2.4, 0.12), (3.3, 0.), (4., 0.26)];
/// From 0, holding the gun, to 1, hanging
const ARMS_DOWN: Track = &[(0., 0.), (0.4, 1.)];
/// From 0, hanging, to 1, stretched out
const ARMS_OUT: Track = &[(2.75, 0.), (3.5, 1.)];
/// From 0, alive, to 1, a zombie: the colors of their skin and clothes
const INFECTION: Track = &[(0.6, 0.), (3.2, 1.)];
/// How large the wounds and the tears are
const WOUNDS: Track = &[(0.8, 0.), (2.6, 1.)];
const EYE_GLOW: Track = &[(2.7, 0.), (3.1, 0.25), (3.2, 0.1), (3.4, 1.)];

/// Time the gun takes to fall on the ground
const GUN_FALL_SECS: f32 = 0.38;
/// How far it slides from the hands of the player
const GUN_THROW: Vec3 = Vec3::new(27., 0., -6.);
/// Half the thickness of the gun: it lies on its side
const GUN_LYING_HEIGHT: f32 = 1.8;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Playing), heal_player_colors_system)
        .add_systems(
            Update,
            (
                (
                    advance_transformation_system,
                    pose_player_system,
                    finish_transformation_system,
                )
                    .chain(),
                drop_gun_system,
            )
                .in_set(GameSet::Behavior)
                .run_if(in_state(GameState::GameOver)),
        );
}

/// What makes the player alive for the rules of the game. Without them, nobody can hurt them, they
/// pick nothing up, and the scoreboard shows no life.
type Life = (
    Aim,
    Hitbox,
    Health,
    ContactProtection,
    Faction,
    Weapon,
    BonusSlot,
);

/// The player turning into a zombie. Removed once they are one.
#[derive(Component, Debug, Default)]
pub struct Transformation {
    elapsed_secs: f32,
    /// The same at the last frame
    previous_secs: f32,
}

impl Transformation {
    fn tick(&mut self, delta_secs: f32) {
        self.previous_secs = self.elapsed_secs;
        self.elapsed_secs += delta_secs;
    }

    /// True for a single frame, the one in which that much time went by
    pub fn has_just_reached(&self, secs: f32) -> bool {
        self.previous_secs < secs && secs <= self.elapsed_secs
    }

    fn is_finished(&self) -> bool {
        self.elapsed_secs >= TRANSFORMATION_SECS
    }

    fn value(&self, curve: Track) -> f32 {
        value_at(curve, self.elapsed_secs)
    }

    /// The jerks of the body: from -1 to 1, and 0 at rest
    fn jerk(&self) -> f32 {
        SPASMS
            .iter()
            .map(|spasm| self.elapsed_secs - spasm)
            .filter(|secs| *secs > 0.)
            .map(|secs| (-6. * secs).exp() * (38. * secs).sin())
            .sum()
    }
}

/// The value of a curve at a moment. It is constant before its first point and after its last.
fn value_at(curve: Track, secs: f32) -> f32 {
    let next = curve.partition_point(|(point_secs, _)| *point_secs <= secs);
    if next == 0 {
        return curve[0].1;
    }
    let (start_secs, start) = curve[next - 1];
    let Some((end_secs, end)) = curve.get(next) else {
        return start;
    };
    let progress = (secs - start_secs) / (end_secs - start_secs);

    start.lerp(*end, EaseFunction::SmoothStep.sample_clamped(progress))
}

/// The gun of the player, falling then lying on the ground
#[derive(Component)]
struct DroppedGun {
    elapsed_secs: f32,
    held: Transform,
    lying: Transform,
}

impl DroppedGun {
    /// The gun of a player standing there
    fn new(player: &Transform) -> Self {
        let mut landing = player.transform_point(PLAYER_GUN_POSITION + GUN_THROW);
        landing.y = GUN_LYING_HEIGHT;

        DroppedGun {
            elapsed_secs: 0.,
            held: Transform::from_translation(player.transform_point(PLAYER_GUN_POSITION))
                .with_rotation(player.rotation),
            lying: Transform::from_translation(landing).with_rotation(
                player.rotation * Quat::from_rotation_y(-0.9) * Quat::from_rotation_z(FRAC_PI_2),
            ),
        }
    }

    fn transform(&self) -> Transform {
        let progress = (self.elapsed_secs / GUN_FALL_SECS).min(1.);
        let mut translation = self.held.translation.lerp(self.lying.translation, progress);
        // Faster and faster
        translation.y = self
            .held
            .translation
            .y
            .lerp(self.lying.translation.y, progress * progress);

        Transform::from_translation(translation)
            .with_rotation(self.held.rotation.slerp(self.lying.rotation, progress))
    }
}

/// Start turning the player into a zombie, instead of letting them be despawned. They keep their
/// model, and their hair.
pub(super) fn start_transformation(
    commands: &mut Commands,
    models: &ModelAssets,
    player: Entity,
    transform: &Transform,
) {
    // Three quarters to the camera, on the side they were already looking at
    let side = world_to_ground(*transform.forward()).x.signum();
    let direction = Vec2::new(0.45 * side, -1.).normalize();

    commands
        .entity(player)
        .remove::<Life>()
        .insert((Transformation::default(), Movement::standing(0., direction)));

    let gun = DroppedGun::new(transform);
    commands
        .spawn((
            gun.transform(),
            Visibility::default(),
            gun,
            despawn_on_restart(),
        ))
        .with_children(|gun| models.spawn_gun(gun));
}

fn advance_transformation_system(time: Res<Time>, mut transformation: Single<&mut Transformation>) {
    transformation.tick(time.delta_secs());
}

/// Move, paint and wound the model of the player
fn pose_player_system(
    models: Res<ModelAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    transformation: Single<&Transformation>,
    mut parts: Query<(
        &PlayerPart,
        &mut Transform,
        &mut Visibility,
        Option<&mut Limb>,
    )>,
) {
    let now = transformation.into_inner();
    models.paint_player(&mut materials, now.value(INFECTION), now.value(EYE_GLOW));

    let jerk = now.jerk();
    let legs = Legs::new(now.value(KNEELING));
    let (arms_down, arms_out) = (now.value(ARMS_DOWN), now.value(ARMS_OUT));
    let wounds = now.value(WOUNDS);

    for (part, mut transform, mut visibility, limb) in parts.iter_mut() {
        match *part {
            PlayerPart::Body => {
                transform.translation.y = -legs.drop_height();
                transform.rotation = Quat::from_rotation_z(0.10 * jerk);
            }
            PlayerPart::Waist => {
                transform.rotation = Quat::from_rotation_y(0.16 * jerk)
                    * Quat::from_rotation_x(0.22 * jerk - now.value(HUNCH));
            }
            PlayerPart::Neck => {
                transform.rotation = Quat::from_rotation_z(now.value(HEAD_TILT) + 0.30 * jerk)
                    * Quat::from_rotation_x(0.25 * jerk - now.value(HEAD_BOW));
            }
            PlayerPart::Arm { side } => {
                if let Some(mut limb) = limb {
                    let hanging = Quat::from_rotation_y(side * 0.5)
                        * Quat::from_rotation_x(0.75 + 0.3 * jerk);
                    limb.rest = player_arm_rest(side)
                        .slerp(hanging, arms_down)
                        .slerp(zombie_arm_rest(side), arms_out);
                    // The arms of a zombie move while it walks
                    limb.swing_angle = limb.swing_angle.lerp(side * 0.18, arms_out);
                }
            }
            PlayerPart::Thigh => {
                if let Some(mut limb) = limb {
                    limb.rest = Quat::from_rotation_x(legs.thigh_angle);
                }
            }
            PlayerPart::Shin => {
                transform.rotation = Quat::from_rotation_x(legs.shin_angle - legs.thigh_angle);
            }
            PlayerPart::Wound { size } => {
                if wounds > 0. {
                    visibility.set_if_neq(Visibility::Inherited);
                    // Always as thick, to stay in front of the skin
                    transform.scale = (size * wounds).with_z(size.z);
                }
            }
            // The one that falls is another one
            PlayerPart::Gun => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// The legs of the player while they fall on their knees. The angles are from the vertical.
struct Legs {
    thigh_angle: f32,
    shin_angle: f32,
}

impl Legs {
    /// Half the thickness of a leg, which lies on the ground
    const HALF_THICKNESS: f32 = 4.0;

    fn new(kneeling: f32) -> Self {
        Legs {
            // The knees go forwards on the way down
            thigh_angle: 0.2 * kneeling + 1.6 * kneeling * (1. - kneeling),
            shin_angle: -FRAC_PI_2 * kneeling,
        }
    }

    /// How much lower the hips are, for the legs to touch the ground
    fn drop_height(&self) -> f32 {
        let height = PLAYER_THIGH_LENGTH * self.thigh_angle.cos()
            + PLAYER_SHIN_LENGTH * self.shin_angle.cos()
            - Self::HALF_THICKNESS * self.shin_angle.sin();

        PLAYER_THIGH_LENGTH + PLAYER_SHIN_LENGTH - height
    }
}

/// Now a zombie: let them go
fn finish_transformation_system(
    mut commands: Commands,
    player: Single<(Entity, &Transformation), With<Player>>,
) {
    let (entity, transformation) = player.into_inner();

    if transformation.is_finished() {
        commands
            .entity(entity)
            .remove::<Transformation>()
            .insert(Wander::new(ZOMBIE_SPEED, 0.));
    }
}

fn drop_gun_system(time: Res<Time>, mut guns: Query<(&mut DroppedGun, &mut Transform)>) {
    for (mut gun, mut transform) in guns.iter_mut() {
        if gun.elapsed_secs < GUN_FALL_SECS {
            gun.elapsed_secs += time.delta_secs();
            *transform = gun.transform();
        }
    }
}

/// The colors of the player are those of the zombie they became in the last game
fn heal_player_colors_system(
    models: Res<ModelAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    models.paint_player(&mut materials, 0., 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(secs: f32) -> Transformation {
        let mut transformation = Transformation::default();
        transformation.tick(secs);
        transformation
    }

    #[test]
    fn curve_goes_through_its_points() {
        let curve: Track = &[(1., 0.), (2., 1.), (4., 0.5)];

        for (secs, value) in [
            (0., 0.),
            (1., 0.),
            (1.5, 0.5),
            (2., 1.),
            (4., 0.5),
            (9., 0.5),
        ] {
            assert!((value_at(curve, secs) - value).abs() < 1e-6, "at {secs} s");
        }
    }

    #[test]
    fn player_starts_as_they_were() {
        let start = after(0.);

        for curve in [
            KNEELING, HUNCH, HEAD_BOW, HEAD_TILT, ARMS_DOWN, ARMS_OUT, INFECTION, WOUNDS, EYE_GLOW,
        ] {
            assert_eq!(start.value(curve), 0.);
        }
        assert_eq!(start.jerk(), 0.);
    }

    #[test]
    fn player_ends_standing_as_a_zombie() {
        let end = after(TRANSFORMATION_SECS);

        assert!(end.is_finished());
        assert_eq!(end.value(KNEELING), 0.);
        for curve in [ARMS_OUT, INFECTION, WOUNDS, EYE_GLOW] {
            assert_eq!(end.value(curve), 1.);
        }
        assert!(end.jerk().abs() < 1e-3);
    }

    #[test]
    fn transformation_takes_all_its_time() {
        assert!(!after(TRANSFORMATION_SECS - 0.1).is_finished());
        // Not a sudden change: half a zombie in the middle
        let middle = after(1.9).value(INFECTION);
        assert!((0.3..0.7).contains(&middle), "{middle}");
    }

    #[test]
    fn moment_is_reached_only_once() {
        let mut transformation = Transformation::default();
        let mut count = 0;
        for _ in 0..200 {
            transformation.tick(0.016);
            count += usize::from(transformation.has_just_reached(SPASMS[0]));
        }

        assert_eq!(count, 1);
    }

    #[test]
    fn legs_stay_on_the_ground() {
        assert_eq!(Legs::new(0.).drop_height(), 0.);
        // On the knees, only the thighs are left under the hips
        let height = PLAYER_SHIN_LENGTH - Legs::new(1.).drop_height();
        assert!(height.abs() < Legs::HALF_THICKNESS + 0.5, "{height}");
    }

    #[test]
    fn gun_falls_from_the_hands_to_the_ground() {
        let mut gun = DroppedGun::new(&Transform::from_xyz(100., 0., 50.));
        assert_eq!(
            gun.transform().translation,
            Vec3::new(100., 0., 50.) + PLAYER_GUN_POSITION
        );

        gun.elapsed_secs = GUN_FALL_SECS;
        assert_eq!(gun.transform().translation.y, GUN_LYING_HEIGHT);
    }
}
