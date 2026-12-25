//! The player and the zombies. They stand on y = 0, face -Z and are about 65 units tall, but the dog.

mod bodybuilder;
mod dog;
mod look;
mod player;
mod zombie;

pub(super) use bodybuilder::BodybuilderMaterials;
pub(super) use dog::DogMaterials;
pub use look::PlayerLook;
pub(super) use player::PlayerMaterials;
pub use player::{
    player_arm_rest, PlayerPart, PLAYER_GUN_POSITION, PLAYER_SHIN_LENGTH, PLAYER_THIGH_LENGTH,
};
pub use zombie::zombie_arm_rest;
pub(super) use zombie::{ArmedZombieMaterials, ZombieMaterials};

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::{BoxPart, FlashingPart, ModelAssets};
use crate::animation::{Limb, RiseFromGround};

/// Height of the hips, around which the legs turn
const HIP_HEIGHT: f32 = 24.0;
/// Height of the shoulders, around which the arms turn
const SHOULDER_HEIGHT: f32 = 42.0;
/// Deep enough to hide a whole character below the ground
const RISE_DEPTH: f32 = 68.0;
const BLOOD: Color = Color::srgb(0.40, 0.03, 0.03);
/// The light of the eyes of a zombie
const ZOMBIE_EYES: LinearRgba = LinearRgba::rgb(5.0, 0.4, 0.1);

/// A character of the game
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharacterModel {
    Player,
    Zombie,
    /// Darker and angry, with a rifle held in both hands
    ArmedZombie,
    /// On four legs, with its ribs in the open
    ZombieDog,
    /// All muscles, with a bare chest
    Bodybuilder,
}

impl ModelAssets {
    /// Add the model of a character to the entity that carries its gameplay components
    pub fn spawn_character(&self, character: &mut ChildSpawnerCommands, model: CharacterModel) {
        match model {
            CharacterModel::Player => self.spawn_player(character),
            CharacterModel::Zombie => self.spawn_unarmed_zombie(character, &self.zombie),
            CharacterModel::ArmedZombie => self.spawn_armed_zombie(character),
            CharacterModel::ZombieDog => self.spawn_zombie_dog(character),
            CharacterModel::Bodybuilder => self.spawn_bodybuilder(character),
        }
    }

    /// A limb turning around `joint`. The boxes are placed relatively to the joint, the limb
    /// hanging down.
    fn spawn_limb(
        &self,
        body: &mut ChildSpawnerCommands,
        joint: Vec3,
        limb: Limb,
        boxes: &[BoxPart],
    ) {
        body.spawn((
            limb,
            Transform::from_translation(joint).with_rotation(limb.rest),
            Visibility::default(),
        ))
        .with_children(|limb| self.spawn_boxes(limb, boxes));
    }

    /// A box turned by `angle` around the axis the character looks along
    fn spawn_tilted_box(&self, parent: &mut ChildSpawnerCommands, part: BoxPart, angle: f32) {
        let (size, center, material) = part;
        parent
            .spawn((
                self.box_part(part),
                FlashingPart {
                    material: material.clone(),
                },
            ))
            .insert(
                Transform::from_translation(center)
                    .with_rotation(Quat::from_rotation_z(angle))
                    .with_scale(size),
            );
    }

    fn spawn_boxes(&self, parent: &mut ChildSpawnerCommands, boxes: &[BoxPart]) {
        for part in boxes {
            parent.spawn((
                self.box_part(*part),
                FlashingPart {
                    material: part.2.clone(),
                },
            ));
        }
    }
}

/// What carries the boxes of a zombie: it starts below the ground, and climbs out of it
fn rising_body() -> impl Bundle {
    (
        Transform::from_xyz(0., -RISE_DEPTH, 0.),
        Visibility::default(),
        RiseFromGround::new(RISE_DEPTH),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_MODELS: [CharacterModel; 5] = [
        CharacterModel::Player,
        CharacterModel::Zombie,
        CharacterModel::ArmedZombie,
        CharacterModel::ZombieDog,
        CharacterModel::Bodybuilder,
    ];

    /// A world with a single character
    fn world_with(model: CharacterModel) -> World {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<ModelAssets>();
        world.resource_scope(|world, models: Mut<ModelAssets>| {
            world
                .commands()
                .spawn(Transform::default())
                .with_children(|character| models.spawn_character(character, model));
        });
        world.flush();
        world
    }

    #[test]
    fn characters_have_four_limbs() {
        for model in ALL_MODELS {
            let mut world = world_with(model);

            // The body of the dog moves as well
            let expected_count = if model == CharacterModel::ZombieDog {
                5
            } else {
                4
            };
            let count = world.query::<&Limb>().iter(&world).count();
            assert_eq!(count, expected_count, "{model:?}");
        }
    }

    #[test]
    fn whole_body_flashes_on_a_hit() {
        for model in ALL_MODELS {
            let mut world = world_with(model);

            assert!(world.query::<&FlashingPart>().iter(&world).count() > 10);
        }
    }

    #[test]
    fn only_the_player_and_the_armed_zombie_hold_a_gun() {
        for model in ALL_MODELS {
            let mut world = world_with(model);
            let gun = world.resource::<ModelAssets>().gun.clone();

            let has_gun = world
                .query::<&FlashingPart>()
                .iter(&world)
                .any(|part| part.material == gun);
            let is_armed = matches!(model, CharacterModel::Player | CharacterModel::ArmedZombie);
            assert_eq!(has_gun, is_armed, "{model:?}");
        }
    }

    #[test]
    fn only_zombies_rise_from_the_ground() {
        for model in ALL_MODELS {
            let mut world = world_with(model);

            let expected_count = usize::from(model != CharacterModel::Player);
            let count = world.query::<&RiseFromGround>().iter(&world).count();
            assert_eq!(count, expected_count, "{model:?}");
        }
    }
}
