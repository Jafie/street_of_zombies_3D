//! The player and the zombies. They stand on y = 0, face -Z and are about 65 units tall.

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::{glowing, matte, BoxPart, FlashingPart, ModelAssets};
use crate::animation::{Limb, RiseFromGround};

/// Height of the hips, around which the legs turn
const HIP_HEIGHT: f32 = 24.0;
/// Height of the shoulders, around which the arms turn
const SHOULDER_HEIGHT: f32 = 42.0;
/// Deep enough to hide a whole character below the ground
const RISE_DEPTH: f32 = 68.0;

/// A character of the game
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharacterModel {
    Player,
    Zombie,
}

pub(super) struct PlayerMaterials {
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    top: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    shoes: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl PlayerMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        PlayerMaterials {
            skin: materials.add(matte(Color::srgb(0.93, 0.70, 0.55))),
            hair: materials.add(matte(Color::srgb(0.98, 0.80, 0.12))),
            top: materials.add(matte(Color::srgb(0.05, 0.42, 0.14))),
            trousers: materials.add(matte(Color::srgb(0.20, 0.20, 0.25))),
            shoes: materials.add(matte(Color::srgb(0.06, 0.05, 0.06))),
            eyes: materials.add(matte(Color::srgb(0.10, 0.25, 0.55))),
        }
    }
}

pub(super) struct ZombieMaterials {
    skin: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl ZombieMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        ZombieMaterials {
            skin: materials.add(matte(Color::srgb(0.42, 0.62, 0.45))),
            shirt: materials.add(matte(Color::srgb(0.80, 0.80, 0.76))),
            trousers: materials.add(matte(Color::srgb(0.33, 0.17, 0.09))),
            blood: materials.add(matte(Color::srgb(0.40, 0.03, 0.03))),
            eyes: materials.add(glowing(LinearRgba::rgb(5.0, 0.4, 0.1))),
        }
    }
}

impl ModelAssets {
    /// Add the model of a character to the entity that carries its gameplay components
    pub fn spawn_character(&self, character: &mut ChildSpawnerCommands, model: CharacterModel) {
        match model {
            CharacterModel::Player => self.spawn_player(character),
            CharacterModel::Zombie => self.spawn_zombie(character),
        }
    }

    fn spawn_player(&self, character: &mut ChildSpawnerCommands) {
        let PlayerMaterials {
            skin,
            hair,
            top,
            trousers,
            shoes,
            eyes,
        } = &self.player;

        character
            .spawn((Transform::default(), Visibility::default()))
            .with_children(|body| {
                self.spawn_boxes(
                    body,
                    &[
                        // Hips, torso, neck
                        (Vec3::new(18., 7., 11.), Vec3::new(0., 26., 0.), trousers),
                        (Vec3::new(19., 16., 11.), Vec3::new(0., 37., 0.), top),
                        (Vec3::new(6., 4., 6.), Vec3::new(0., 46., 0.), skin),
                        // Head, eyes
                        (Vec3::new(15., 14., 14.), Vec3::new(0., 54., 0.), skin),
                        (Vec3::new(2.5, 3., 1.), Vec3::new(-3.5, 54., -7.), eyes),
                        (Vec3::new(2.5, 3., 1.), Vec3::new(3.5, 54., -7.), eyes),
                        // Hair: top, fringe, back, both sides
                        (Vec3::new(18., 5., 17.), Vec3::new(0., 62., 0.5), hair),
                        (Vec3::new(17., 3., 2.), Vec3::new(0., 59., -7.5), hair),
                        (Vec3::new(18., 24., 5.), Vec3::new(0., 50.5, 7.5), hair),
                        (Vec3::new(3., 18., 11.), Vec3::new(-8.5, 53., 1.), hair),
                        (Vec3::new(3., 18., 11.), Vec3::new(8.5, 53., 1.), hair),
                    ],
                );

                for side in [-1., 1.] {
                    self.spawn_limb(
                        body,
                        Vec3::new(side * 4.8, HIP_HEIGHT, 0.),
                        Limb {
                            rest: Quat::IDENTITY,
                            swing_angle: side * 0.75,
                        },
                        &[
                            (Vec3::new(8., 21., 8.), Vec3::new(0., -10.5, 0.), trousers),
                            (Vec3::new(8., 4., 12.), Vec3::new(0., -22., -1.5), shoes),
                        ],
                    );
                    // Both hands meet on the gun, held in front of the chest
                    self.spawn_limb(
                        body,
                        Vec3::new(side * 11.5, SHOULDER_HEIGHT, 0.),
                        Limb {
                            rest: Quat::from_rotation_y(side * 0.56)
                                * Quat::from_rotation_x(FRAC_PI_2),
                            swing_angle: 0.05,
                        },
                        &[
                            (Vec3::new(6., 7., 6.), Vec3::new(0., -2., 0.), top),
                            (Vec3::new(5., 14., 5.), Vec3::new(0., -12., 0.), skin),
                        ],
                    );
                }

                self.spawn_boxes(
                    body,
                    &[
                        (
                            Vec3::new(3.5, 4.5, 15.),
                            Vec3::new(0., 45., -24.),
                            &self.gun,
                        ),
                        (Vec3::new(3., 7., 4.), Vec3::new(0., 40.5, -19.), &self.gun),
                    ],
                );
            });
    }

    fn spawn_zombie(&self, character: &mut ChildSpawnerCommands) {
        let ZombieMaterials {
            skin,
            shirt,
            trousers,
            blood,
            eyes,
        } = &self.zombie;

        character
            .spawn((
                Transform::from_xyz(0., -RISE_DEPTH, 0.),
                Visibility::default(),
                RiseFromGround::new(RISE_DEPTH),
            ))
            .with_children(|body| {
                self.spawn_boxes(
                    body,
                    &[
                        // Hips, torso, blood on the shirt
                        (Vec3::new(20., 7., 12.), Vec3::new(0., 26., 0.), trousers),
                        (Vec3::new(23., 18., 13.), Vec3::new(0., 38., 0.), shirt),
                        (Vec3::new(9., 11., 1.), Vec3::new(3., 38., -6.6), blood),
                        // Head sunk in the shoulders, jaw, eyes
                        (Vec3::new(16., 15., 15.), Vec3::new(0., 54., -3.), skin),
                        (Vec3::new(10., 2.5, 1.), Vec3::new(0., 49.5, -10.4), blood),
                        (Vec3::new(3., 3., 1.), Vec3::new(-4., 55., -10.4), eyes),
                        (Vec3::new(3., 3., 1.), Vec3::new(4., 55., -10.4), eyes),
                    ],
                );

                for side in [-1., 1.] {
                    self.spawn_limb(
                        body,
                        Vec3::new(side * 5.2, HIP_HEIGHT, 0.),
                        Limb {
                            rest: Quat::IDENTITY,
                            swing_angle: side * 0.6,
                        },
                        &[
                            (Vec3::new(9., 18., 9.), Vec3::new(0., -9., 0.), trousers),
                            (Vec3::new(8., 6., 11.), Vec3::new(0., -21., -1.), skin),
                        ],
                    );
                    // Arms stretched out in front, one higher than the other
                    self.spawn_limb(
                        body,
                        Vec3::new(side * 14., SHOULDER_HEIGHT + 1., 0.),
                        Limb {
                            rest: Quat::from_rotation_x(FRAC_PI_2 - 0.12 + side * 0.15),
                            swing_angle: side * 0.18,
                        },
                        &[
                            (Vec3::new(7., 7., 7.), Vec3::new(0., -2., 0.), shirt),
                            (Vec3::new(6., 20., 6.), Vec3::new(0., -15., 0.), skin),
                        ],
                    );
                }
            });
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn characters_have_two_arms_and_two_legs() {
        for model in [CharacterModel::Player, CharacterModel::Zombie] {
            let mut world = world_with(model);

            assert_eq!(world.query::<&Limb>().iter(&world).count(), 4, "{model:?}");
        }
    }

    #[test]
    fn whole_body_flashes_on_a_hit() {
        for model in [CharacterModel::Player, CharacterModel::Zombie] {
            let mut world = world_with(model);

            assert!(world.query::<&FlashingPart>().iter(&world).count() > 10);
        }
    }

    #[test]
    fn only_zombies_rise_from_the_ground() {
        let mut player = world_with(CharacterModel::Player);
        let mut zombie = world_with(CharacterModel::Zombie);

        assert_eq!(player.query::<&RiseFromGround>().iter(&player).count(), 0);
        assert_eq!(zombie.query::<&RiseFromGround>().iter(&zombie).count(), 1);
    }
}
