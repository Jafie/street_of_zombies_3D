//! The player, and how they look once turned into a zombie.

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::look::{HairColor, PlayerLook, ShirtColor};
use super::{BLOOD, HIP_HEIGHT, SHOULDER_HEIGHT, ZOMBIE_EYES};
use crate::animation::Limb;
use crate::model::{matte, BoxPart, FlashingPart, ModelAssets};

/// Length of the thighs of the player, from the hips to the knees
pub const PLAYER_THIGH_LENGTH: f32 = 10.5;
/// Length of what is below, the shoes included
pub const PLAYER_SHIN_LENGTH: f32 = HIP_HEIGHT - PLAYER_THIGH_LENGTH;
/// Heights around which the chest and the head of the player bend
const PLAYER_WAIST_HEIGHT: f32 = 29.0;
const PLAYER_NECK_HEIGHT: f32 = 46.0;
/// Where the player holds their gun
pub const PLAYER_GUN_POSITION: Vec3 = Vec3::new(0., 45., -22.);

/// The colors of the player, alive then once turned into a zombie. Those of their hair and of their
/// shirt are in their `PlayerLook`. Only their hair stays the same.
const PLAYER_SKIN: [Color; 2] = [Color::srgb(0.93, 0.70, 0.55), Color::srgb(0.47, 0.60, 0.50)];
const PLAYER_TROUSERS: [Color; 2] = [Color::srgb(0.20, 0.20, 0.25), Color::srgb(0.17, 0.14, 0.14)];
const PLAYER_EYES: [Color; 2] = [Color::srgb(0.10, 0.25, 0.55), Color::BLACK];

/// The player is alone to use them, so changing one changes the player only. `paint_player` gives them
/// the colors of their look before each game.
pub struct PlayerMaterials {
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    shoes: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
}

impl PlayerMaterials {
    pub fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        PlayerMaterials {
            skin: materials.add(matte(PLAYER_SKIN[0])),
            hair: materials.add(matte(HairColor::Blonde.color())),
            shirt: materials.add(matte(ShirtColor::Green.color())),
            trousers: materials.add(matte(PLAYER_TROUSERS[0])),
            shoes: materials.add(matte(Color::srgb(0.06, 0.05, 0.06))),
            eyes: materials.add(matte(PLAYER_EYES[0])),
            blood: materials.add(matte(BLOOD)),
        }
    }
}

/// What moves or changes in the model of the player while they turn into a zombie
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum PlayerPart {
    /// Carries everything else
    Body,
    /// The top of the body, around the hips
    Waist,
    /// The head and the hair
    Neck,
    /// An arm, on the left (-1) or on the right (1)
    Arm {
        side: f32,
    },
    Thigh,
    /// What is below the knee
    Shin,
    /// Blood, or skin seen through a tear in the clothes: hidden while the player is alive
    Wound {
        size: Vec3,
    },
    /// The gun in their hands
    Gun,
}

/// How the player holds their gun: both hands meet on it, in front of the chest
pub fn player_arm_rest(side: f32) -> Quat {
    Quat::from_rotation_y(side * 0.56) * Quat::from_rotation_x(FRAC_PI_2)
}

impl ModelAssets {
    /// The player, with more joints than the zombies: they fall on their knees before they turn into
    /// one of them
    pub(super) fn spawn_player(&self, character: &mut ChildSpawnerCommands) {
        let PlayerMaterials {
            skin,
            trousers,
            shoes,
            blood,
            ..
        } = &self.player;

        self.spawn_joint(character, PlayerPart::Body, Vec3::ZERO, |body| {
            self.spawn_boxes(
                body,
                &[(Vec3::new(18., 7., 11.), Vec3::new(0., 26., 0.), trousers)],
            );

            for side in [-1., 1.] {
                body.spawn((
                    PlayerPart::Thigh,
                    Limb {
                        rest: Quat::IDENTITY,
                        swing_angle: side * 0.75,
                    },
                    Transform::from_xyz(side * 4.8, HIP_HEIGHT, 0.),
                    Visibility::default(),
                ))
                .with_children(|thigh| {
                    self.spawn_boxes(
                        thigh,
                        &[(
                            Vec3::new(8., PLAYER_THIGH_LENGTH, 8.),
                            Vec3::new(0., -PLAYER_THIGH_LENGTH / 2., 0.),
                            trousers,
                        )],
                    );
                    let knee = Vec3::new(0., -PLAYER_THIGH_LENGTH, 0.);
                    self.spawn_joint(thigh, PlayerPart::Shin, knee, |shin| {
                        self.spawn_boxes(
                            shin,
                            &[
                                (Vec3::new(8., 10.5, 8.), Vec3::new(0., -5.25, 0.), trousers),
                                (Vec3::new(8., 4., 12.), Vec3::new(0., -11.5, -1.5), shoes),
                            ],
                        );
                        if side > 0. {
                            // Trousers torn at the knee
                            self.spawn_wounds(
                                shin,
                                &[(Vec3::new(5., 5., 1.), Vec3::new(0.5, -3., -3.8), skin)],
                            );
                        }
                    });
                });
            }

            let waist = Vec3::new(0., PLAYER_WAIST_HEIGHT, 0.);
            self.spawn_joint(body, PlayerPart::Waist, waist, |chest| {
                self.spawn_player_chest(chest);
                self.spawn_wounds(
                    chest,
                    &[
                        // Bite at the bottom of the neck, blood running from it, top torn on the side
                        (Vec3::new(7., 2., 8.), Vec3::new(-6., 16.4, -1.), blood),
                        (Vec3::new(5., 10., 1.), Vec3::new(-5., 11.5, -5.3), blood),
                        (Vec3::new(3., 5., 1.), Vec3::new(-1.2, 7., -5.2), blood),
                        (Vec3::new(6., 4., 1.), Vec3::new(5., 3.2, -5.3), skin),
                        (Vec3::new(3., 3., 1.), Vec3::new(3., 6.2, -5.2), skin),
                    ],
                );
            });
        });
    }

    /// What turns around the waist of the player, from which the heights are measured
    fn spawn_player_chest(&self, chest: &mut ChildSpawnerCommands) {
        let PlayerMaterials {
            skin,
            hair,
            shirt,
            eyes,
            blood,
            ..
        } = &self.player;

        self.spawn_boxes(
            chest,
            &[
                // Torso, neck
                (Vec3::new(19., 16., 11.), Vec3::new(0., 8., 0.), shirt),
                (Vec3::new(6., 4., 6.), Vec3::new(0., 17., 0.), skin),
            ],
        );

        let neck = Vec3::new(0., PLAYER_NECK_HEIGHT - PLAYER_WAIST_HEIGHT, 0.);
        self.spawn_joint(chest, PlayerPart::Neck, neck, |head| {
            self.spawn_boxes(
                head,
                &[
                    // Head, eyes
                    (Vec3::new(15., 14., 14.), Vec3::new(0., 8., 0.), skin),
                    (Vec3::new(2.5, 3., 1.), Vec3::new(-3.5, 8., -7.), eyes),
                    (Vec3::new(2.5, 3., 1.), Vec3::new(3.5, 8., -7.), eyes),
                    // Hair: top, fringe, back, both sides
                    (Vec3::new(18., 5., 17.), Vec3::new(0., 16., 0.5), hair),
                    (Vec3::new(17., 3., 2.), Vec3::new(0., 13., -7.5), hair),
                    (Vec3::new(18., 24., 5.), Vec3::new(0., 4.5, 7.5), hair),
                    (Vec3::new(3., 18., 11.), Vec3::new(-8.5, 7., 1.), hair),
                    (Vec3::new(3., 18., 11.), Vec3::new(8.5, 7., 1.), hair),
                ],
            );
            // The mouth, and what runs from it
            self.spawn_wounds(
                head,
                &[
                    (Vec3::new(8., 2.2, 1.), Vec3::new(0., 3.4, -7.), blood),
                    (Vec3::new(2.4, 3., 1.), Vec3::new(2., 2.2, -7.1), blood),
                ],
            );
        });

        for side in [-1., 1.] {
            let shoulder = SHOULDER_HEIGHT - PLAYER_WAIST_HEIGHT;
            let limb = Limb {
                rest: player_arm_rest(side),
                swing_angle: 0.05,
            };
            chest
                .spawn((
                    PlayerPart::Arm { side },
                    limb,
                    Transform::from_xyz(side * 11.5, shoulder, 0.).with_rotation(limb.rest),
                    Visibility::default(),
                ))
                .with_children(|arm| {
                    self.spawn_boxes(
                        arm,
                        &[
                            (Vec3::new(6., 7., 6.), Vec3::new(0., -2., 0.), shirt),
                            (Vec3::new(5., 14., 5.), Vec3::new(0., -12., 0.), skin),
                        ],
                    );
                });
        }

        let gun = PLAYER_GUN_POSITION - Vec3::Y * PLAYER_WAIST_HEIGHT;
        self.spawn_joint(chest, PlayerPart::Gun, gun, |gun| self.spawn_gun(gun));
    }

    /// The gun of the player, around its middle
    pub fn spawn_gun(&self, parent: &mut ChildSpawnerCommands) {
        self.spawn_boxes(
            parent,
            &[
                (Vec3::new(3.5, 4.5, 15.), Vec3::new(0., 0., -2.), &self.gun),
                (Vec3::new(3., 7., 4.), Vec3::new(0., -4.5, 3.), &self.gun),
            ],
        );
    }

    /// Something that turns around `position`, with what is attached to it
    fn spawn_joint(
        &self,
        parent: &mut ChildSpawnerCommands,
        part: PlayerPart,
        position: Vec3,
        spawn_children: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        parent
            .spawn((
                part,
                Transform::from_translation(position),
                Visibility::default(),
            ))
            .with_children(spawn_children);
    }

    /// Boxes that stay hidden until the player turns into a zombie
    fn spawn_wounds(&self, parent: &mut ChildSpawnerCommands, boxes: &[BoxPart]) {
        for part in boxes {
            parent
                .spawn((
                    self.box_part(*part),
                    FlashingPart {
                        material: part.2.clone(),
                    },
                    PlayerPart::Wound { size: part.0 },
                ))
                .insert(Visibility::Hidden);
        }
    }

    /// Paint the player between their colors when alive and those of the zombie they become
    ///
    /// # Arguments
    ///
    /// * `look` - The colors of their hair and of their shirt in this game
    /// * `infection` - From 0, alive, to 1, a zombie
    /// * `eye_glow` - From 0 to 1, how much their eyes shine
    pub fn paint_player(
        &self,
        materials: &mut Assets<StandardMaterial>,
        look: PlayerLook,
        infection: f32,
        eye_glow: f32,
    ) {
        for (material, [alive, zombie]) in [
            (&self.player.skin, PLAYER_SKIN),
            (&self.player.hair, [look.hair.color(); 2]),
            (
                &self.player.shirt,
                [look.shirt.color(), look.shirt.dirty_color()],
            ),
            (&self.player.trousers, PLAYER_TROUSERS),
            (&self.player.eyes, PLAYER_EYES),
        ] {
            if let Some(mut material) = materials.get_mut(material) {
                material.base_color = alive.mix(&zombie, infection);
            }
        }
        if let Some(mut eyes) = materials.get_mut(&self.player.eyes) {
            eyes.emissive = ZOMBIE_EYES * eye_glow;
        }
    }
}
