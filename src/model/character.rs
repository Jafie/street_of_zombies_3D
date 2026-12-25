//! The player and the zombies. They stand on y = 0, face -Z and are about 65 units tall, but the dog.

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use rand::Rng;

use super::{glowing, matte, BoxPart, FlashingPart, ModelAssets};
use crate::animation::{Limb, RiseFromGround};

/// Height of the hips, around which the legs turn
const HIP_HEIGHT: f32 = 24.0;
/// Height of the shoulders, around which the arms turn
const SHOULDER_HEIGHT: f32 = 42.0;
/// The same for the dog, on its four legs
const DOG_HIP_HEIGHT: f32 = 19.0;
/// Length of the thighs of the player, from the hips to the knees
pub const PLAYER_THIGH_LENGTH: f32 = 10.5;
/// Length of what is below, the shoes included
pub const PLAYER_SHIN_LENGTH: f32 = HIP_HEIGHT - PLAYER_THIGH_LENGTH;
/// Heights around which the chest and the head of the player bend
const PLAYER_WAIST_HEIGHT: f32 = 29.0;
const PLAYER_NECK_HEIGHT: f32 = 46.0;
/// Where the player holds their gun
pub const PLAYER_GUN_POSITION: Vec3 = Vec3::new(0., 45., -22.);
/// Deep enough to hide a whole character below the ground
const RISE_DEPTH: f32 = 68.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HairColor {
    Blonde,
    Brown,
    Black,
    Red,
}

impl HairColor {
    pub const ALL: [HairColor; 4] = [
        HairColor::Blonde,
        HairColor::Brown,
        HairColor::Black,
        HairColor::Red,
    ];

    pub fn color(self) -> Color {
        match self {
            HairColor::Blonde => Color::srgb(0.98, 0.80, 0.12),
            HairColor::Brown => Color::srgb(0.36, 0.19, 0.08),
            // Darker than the road at night, to stand out against it
            HairColor::Black => Color::srgb(0.025, 0.025, 0.04),
            HairColor::Red => Color::srgb(0.74, 0.19, 0.05),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShirtColor {
    Black,
    White,
    Green,
    Red,
    Yellow,
}

impl ShirtColor {
    pub const ALL: [ShirtColor; 5] = [
        ShirtColor::Black,
        ShirtColor::White,
        ShirtColor::Green,
        ShirtColor::Red,
        ShirtColor::Yellow,
    ];

    pub fn color(self) -> Color {
        match self {
            ShirtColor::Black => Color::srgb(0.02, 0.02, 0.025),
            ShirtColor::White => Color::srgb(0.86, 0.86, 0.84),
            ShirtColor::Green => Color::srgb(0.05, 0.42, 0.14),
            ShirtColor::Red => Color::srgb(0.70, 0.05, 0.06),
            ShirtColor::Yellow => Color::srgb(0.90, 0.68, 0.06),
        }
    }

    /// The same shirt on a zombie: as if it came out of the ground
    fn dirty_color(self) -> Color {
        self.color().mix(&DIRT, 0.5)
    }
}

/// What changes in the appearance of the player from one game to the next
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerLook {
    pub hair: HairColor,
    pub shirt: ShirtColor,
}

impl PlayerLook {
    pub fn random(rng: &mut impl Rng) -> Self {
        loop {
            let look = PlayerLook {
                hair: HairColor::ALL[rng.gen_range(0..HairColor::ALL.len())],
                shirt: ShirtColor::ALL[rng.gen_range(0..ShirtColor::ALL.len())],
            };
            if look.is_easy_to_see() {
                return look;
            }
        }
    }

    /// Nobody would find a player all in black at night
    fn is_easy_to_see(self) -> bool {
        (self.hair, self.shirt) != (HairColor::Black, ShirtColor::Black)
    }

    /// Another random one, with neither the same hair nor the same shirt
    pub fn another(self, rng: &mut impl Rng) -> Self {
        loop {
            let look = PlayerLook::random(rng);
            if look.hair != self.hair && look.shirt != self.shirt {
                return look;
            }
        }
    }
}

/// The colors of the player, alive then once turned into a zombie. Those of their hair and of their
/// shirt are in their `PlayerLook`. Only their hair stays the same.
const PLAYER_SKIN: [Color; 2] = [Color::srgb(0.93, 0.70, 0.55), Color::srgb(0.47, 0.60, 0.50)];
const PLAYER_TROUSERS: [Color; 2] = [Color::srgb(0.20, 0.20, 0.25), Color::srgb(0.17, 0.14, 0.14)];
const PLAYER_EYES: [Color; 2] = [Color::srgb(0.10, 0.25, 0.55), Color::BLACK];
/// What makes the shirt of a zombie dirty
const DIRT: Color = Color::srgb(0.10, 0.08, 0.07);
/// The light of the eyes of a zombie
const ZOMBIE_EYES: LinearRgba = LinearRgba::rgb(5.0, 0.4, 0.1);

/// The player is alone to use them, so changing one changes the player only. `paint_player` gives them
/// the colors of their look before each game.
pub(super) struct PlayerMaterials {
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    shoes: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
}

impl PlayerMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        PlayerMaterials {
            skin: materials.add(matte(PLAYER_SKIN[0])),
            hair: materials.add(matte(HairColor::Blonde.color())),
            shirt: materials.add(matte(ShirtColor::Green.color())),
            trousers: materials.add(matte(PLAYER_TROUSERS[0])),
            shoes: materials.add(matte(Color::srgb(0.06, 0.05, 0.06))),
            eyes: materials.add(matte(PLAYER_EYES[0])),
            blood: materials.add(matte(Color::srgb(0.40, 0.03, 0.03))),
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

/// Arms stretched out in front, one higher than the other
pub fn zombie_arm_rest(side: f32) -> Quat {
    Quat::from_rotation_x(FRAC_PI_2 - 0.12 + side * 0.15)
}

pub(super) struct ZombieMaterials {
    skin: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl ZombieMaterials {
    pub(super) fn green(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.42, 0.62, 0.45), Color::srgb(0.80, 0.80, 0.76));
        ZombieMaterials::new(materials, skin, shirt)
    }

    fn new(materials: &mut Assets<StandardMaterial>, skin: Color, shirt: Color) -> Self {
        ZombieMaterials {
            skin: materials.add(matte(skin)),
            shirt: materials.add(matte(shirt)),
            trousers: materials.add(matte(Color::srgb(0.33, 0.17, 0.09))),
            blood: materials.add(matte(Color::srgb(0.40, 0.03, 0.03))),
            eyes: materials.add(glowing(ZOMBIE_EYES)),
        }
    }
}

pub(super) struct ArmedZombieMaterials {
    body: ZombieMaterials,
    brows: Handle<StandardMaterial>,
    teeth: Handle<StandardMaterial>,
}

impl ArmedZombieMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.10, 0.27, 0.11), Color::srgb(0.42, 0.36, 0.24));
        ArmedZombieMaterials {
            body: ZombieMaterials::new(materials, skin, shirt),
            brows: materials.add(matte(Color::srgb(0.02, 0.05, 0.02))),
            teeth: materials.add(matte(Color::srgb(0.90, 0.86, 0.68))),
        }
    }
}

pub(super) struct DogMaterials {
    /// Light enough to see it come at night: it is the fastest of all
    fur: Handle<StandardMaterial>,
    dark_fur: Handle<StandardMaterial>,
    /// Where the fur is gone
    skin: Handle<StandardMaterial>,
    /// Ribs and teeth
    bones: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl DogMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        DogMaterials {
            fur: materials.add(matte(Color::srgb(0.60, 0.40, 0.18))),
            dark_fur: materials.add(matte(Color::srgb(0.17, 0.11, 0.07))),
            skin: materials.add(matte(Color::srgb(0.50, 0.44, 0.34))),
            bones: materials.add(matte(Color::srgb(0.80, 0.74, 0.56))),
            blood: materials.add(matte(Color::srgb(0.40, 0.03, 0.03))),
            eyes: materials.add(glowing(ZOMBIE_EYES)),
        }
    }
}

pub(super) struct BodybuilderMaterials {
    skin: Handle<StandardMaterial>,
    /// Lighter skin, to make the muscles stand out
    muscles: Handle<StandardMaterial>,
    shorts: Handle<StandardMaterial>,
    belt: Handle<StandardMaterial>,
    buckle: Handle<StandardMaterial>,
    mouth: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl BodybuilderMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        BodybuilderMaterials {
            skin: materials.add(matte(Color::srgb(0.42, 0.28, 0.48))),
            muscles: materials.add(matte(Color::srgb(0.58, 0.42, 0.64))),
            shorts: materials.add(matte(Color::srgb(0.55, 0.05, 0.06))),
            belt: materials.add(matte(Color::srgb(0.10, 0.07, 0.05))),
            buckle: materials.add(matte(Color::srgb(0.90, 0.70, 0.15))),
            mouth: materials.add(matte(Color::srgb(0.12, 0.02, 0.05))),
            eyes: materials.add(glowing(ZOMBIE_EYES)),
        }
    }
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

    /// The player, with more joints than the zombies: they fall on their knees before they turn into
    /// one of them
    fn spawn_player(&self, character: &mut ChildSpawnerCommands) {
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

    /// A zombie with its arms stretched out in front
    fn spawn_unarmed_zombie(
        &self,
        character: &mut ChildSpawnerCommands,
        materials: &ZombieMaterials,
    ) {
        let ZombieMaterials {
            skin,
            shirt,
            blood,
            eyes,
            ..
        } = materials;

        self.spawn_zombie_body(character, materials, |body| {
            self.spawn_boxes(
                body,
                &[
                    // Jaw, eyes
                    (Vec3::new(10., 2.5, 1.), Vec3::new(0., 49.5, -10.4), blood),
                    (Vec3::new(3., 3., 1.), Vec3::new(-4., 55., -10.4), eyes),
                    (Vec3::new(3., 3., 1.), Vec3::new(4., 55., -10.4), eyes),
                ],
            );

            for side in [-1., 1.] {
                // One arm higher than the other
                self.spawn_limb(
                    body,
                    Vec3::new(side * 14., SHOULDER_HEIGHT + 1., 0.),
                    Limb {
                        rest: zombie_arm_rest(side),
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

    /// A zombie with an angry face, aiming a rifle held in both hands
    fn spawn_armed_zombie(&self, character: &mut ChildSpawnerCommands) {
        let ArmedZombieMaterials {
            body: materials,
            brows,
            teeth,
        } = &self.armed_zombie;
        let ZombieMaterials {
            skin,
            shirt,
            blood,
            eyes,
            ..
        } = materials;

        self.spawn_zombie_body(character, materials, |body| {
            // Mouth wide open, showing its teeth
            self.spawn_boxes(
                body,
                &[(Vec3::new(12., 5.5, 1.), Vec3::new(0., 49.5, -10.4), blood)],
            );
            for x in [-4.2, -1.4, 1.4, 4.2] {
                self.spawn_boxes(
                    body,
                    &[
                        (Vec3::new(1.8, 1.8, 1.), Vec3::new(x, 51.2, -10.9), teeth),
                        (Vec3::new(1.8, 1.5, 1.), Vec3::new(x, 47.6, -10.9), teeth),
                    ],
                );
            }

            for side in [-1., 1.] {
                // Eyes and thick brows, frowning: they go down towards the nose
                let frown = side * 0.45;
                self.spawn_tilted_box(
                    body,
                    (
                        Vec3::new(5., 2.6, 1.),
                        Vec3::new(side * 4., 55., -10.5),
                        eyes,
                    ),
                    frown,
                );
                self.spawn_tilted_box(
                    body,
                    (
                        Vec3::new(8.5, 2.6, 3.),
                        Vec3::new(side * 4.1, 57.6, -11.),
                        brows,
                    ),
                    frown,
                );

                // One hand on the grip, the other one further along the rifle
                let (turn, forearm_length) = if side > 0. { (0.62, 16.) } else { (0.48, 21.) };
                self.spawn_limb(
                    body,
                    Vec3::new(side * 14., SHOULDER_HEIGHT + 1., 0.),
                    Limb {
                        rest: Quat::from_rotation_y(side * turn) * Quat::from_rotation_x(FRAC_PI_2),
                        swing_angle: 0.05,
                    },
                    &[
                        (Vec3::new(7., 7., 7.), Vec3::new(0., -2., 0.), shirt),
                        (
                            Vec3::new(6., forearm_length, 6.),
                            Vec3::new(0., -5. - forearm_length / 2., 0.),
                            skin,
                        ),
                    ],
                );
            }

            self.spawn_boxes(
                body,
                &[
                    // Stock, body, barrel, magazine
                    (Vec3::new(3.5, 5., 8.), Vec3::new(0., 45., -10.), &self.gun),
                    (Vec3::new(4.5, 6., 18.), Vec3::new(0., 46., -22.), &self.gun),
                    (
                        Vec3::new(2.5, 2.5, 14.),
                        Vec3::new(0., 46.5, -37.),
                        &self.gun,
                    ),
                    (Vec3::new(3., 9., 4.5), Vec3::new(0., 39.5, -21.), &self.gun),
                ],
            );
        });
    }

    /// A large dog, thin and mangy, which gallops with its mouth wide open
    fn spawn_zombie_dog(&self, character: &mut ChildSpawnerCommands) {
        let DogMaterials {
            fur,
            dark_fur,
            skin,
            bones,
            blood,
            eyes,
        } = &self.zombie_dog;

        // The whole body rocks at each bound
        let rocking = Limb {
            rest: Quat::IDENTITY,
            swing_angle: 0.09,
        };
        character
            .spawn((rising_body(), rocking))
            .with_children(|body| {
                self.spawn_boxes(
                    body,
                    &[
                        // Deep chest, hollow belly, rump
                        (Vec3::new(15., 16., 17.), Vec3::new(0., 25., -5.), fur),
                        (Vec3::new(10., 9.5, 13.), Vec3::new(0., 27., 9.), skin),
                        (Vec3::new(13., 12., 11.), Vec3::new(0., 26., 18.5), fur),
                        // Open sides, under the ribs
                        (Vec3::new(15.6, 9., 9.5), Vec3::new(0., 25.5, 0.8), blood),
                        // Hair standing up on the back, from the neck to the tail
                        (Vec3::new(6., 5., 7.), Vec3::new(0., 34.5, -9.), dark_fur),
                        (Vec3::new(5., 4., 6.), Vec3::new(0., 33.5, -1.), dark_fur),
                        (Vec3::new(4., 3., 9.), Vec3::new(0., 32., 8.5), dark_fur),
                        (Vec3::new(5., 2.5, 7.), Vec3::new(0., 32.5, 17.5), dark_fur),
                        // Tail up
                        (Vec3::new(3.5, 3.5, 8.), Vec3::new(0., 31., 26.5), fur),
                        (Vec3::new(2.8, 8., 3.5), Vec3::new(0., 35., 30.5), dark_fur),
                        // Neck stretched forward, bitten at the throat
                        (Vec3::new(10., 11., 10.), Vec3::new(0., 31., -14.5), fur),
                        (Vec3::new(10.6, 4., 7.), Vec3::new(0., 26.5, -15.), blood),
                        // Head, muzzle, nose
                        (Vec3::new(14., 11., 11.), Vec3::new(0., 34.5, -21.), fur),
                        (Vec3::new(8., 5., 10.), Vec3::new(0., 33.5, -30.), dark_fur),
                        (Vec3::new(4., 2.5, 2.), Vec3::new(0., 35.5, -35.), blood),
                        // Mouth, and the lower jaw hanging
                        (Vec3::new(6.5, 5., 8.), Vec3::new(0., 29., -28.), blood),
                        (Vec3::new(7.4, 2.2, 9.5), Vec3::new(0., 26., -29.), dark_fur),
                    ],
                );

                for side in [-1., 1.] {
                    self.spawn_boxes(
                        body,
                        &[
                            (
                                Vec3::new(3.6, 2.8, 1.),
                                Vec3::new(side * 4., 37., -26.7),
                                eyes,
                            ),
                            // Fangs, up and down
                            (
                                Vec3::new(1.5, 3.2, 1.5),
                                Vec3::new(side * 2.8, 29.9, -33.8),
                                bones,
                            ),
                            (
                                Vec3::new(1.3, 2.4, 1.3),
                                Vec3::new(side * 2.6, 28.1, -32.),
                                bones,
                            ),
                        ],
                    );
                    for z in [-2.4, 0.8, 4.] {
                        self.spawn_boxes(
                            body,
                            &[(
                                Vec3::new(1., 9.5, 1.2),
                                Vec3::new(side * 7.9, 25.5, z),
                                bones,
                            )],
                        );
                    }
                    // One ear is torn
                    let ear_height = if side > 0. { 6. } else { 3. };
                    self.spawn_tilted_box(
                        body,
                        (
                            Vec3::new(4.5, ear_height, 3.),
                            Vec3::new(side * 5.8, 39. + ear_height / 2., -18.),
                            dark_fur,
                        ),
                        side * -0.4,
                    );

                    // A gallop: the front legs go together, against the back ones. Those of the left
                    // side reach a little further.
                    let reach = 0.75 - side * 0.12;
                    for (z, thigh, swing_angle) in [
                        (-8., Vec3::new(6., 11., 7.), reach),
                        (18.5, Vec3::new(7., 12., 9.), -reach),
                    ] {
                        self.spawn_limb(
                            body,
                            Vec3::new(side * 5.2, DOG_HIP_HEIGHT, z),
                            Limb {
                                rest: Quat::IDENTITY,
                                swing_angle,
                            },
                            &[
                                (thigh, Vec3::new(0., -3., 0.), fur),
                                (Vec3::new(4.4, 8.5, 4.4), Vec3::new(0., -12., 1.), skin),
                                (
                                    Vec3::new(5.6, 3., 7.5),
                                    Vec3::new(0., -17.5, -0.5),
                                    dark_fur,
                                ),
                            ],
                        );
                    }
                }
            });
    }

    /// A zombie with a small head on huge shoulders, showing off its muscles
    fn spawn_bodybuilder(&self, character: &mut ChildSpawnerCommands) {
        let BodybuilderMaterials {
            skin,
            muscles,
            shorts,
            belt,
            buckle,
            mouth,
            eyes,
        } = &self.bodybuilder;

        character.spawn(rising_body()).with_children(|body| {
            self.spawn_boxes(
                body,
                &[
                    // Hips, belt and its buckle
                    (Vec3::new(21., 7., 13.), Vec3::new(0., 25.5, 0.), shorts),
                    (Vec3::new(21.5, 3.5, 13.5), Vec3::new(0., 30., 0.), belt),
                    (Vec3::new(6., 4.5, 1.), Vec3::new(0., 30., -7.), buckle),
                    // Narrow waist, wide chest, back of the neck
                    (Vec3::new(19., 9., 11.), Vec3::new(0., 35.5, 0.), skin),
                    (Vec3::new(27., 13., 16.), Vec3::new(0., 45.5, 0.), skin),
                    (Vec3::new(17., 5., 11.), Vec3::new(0., 53.5, 0.5), skin),
                    // Small head, square jaw, frowning brows, mouth
                    (Vec3::new(11., 10., 11.), Vec3::new(0., 60.5, -3.), skin),
                    (Vec3::new(12., 5., 12.), Vec3::new(0., 57., -3.5), skin),
                    (Vec3::new(11.5, 2., 2.), Vec3::new(0., 63.2, -9.), muscles),
                    (Vec3::new(7., 1.6, 1.), Vec3::new(0., 57., -9.4), mouth),
                ],
            );

            for side in [-1., 1.] {
                self.spawn_boxes(
                    body,
                    &[
                        (
                            Vec3::new(2.6, 2., 1.),
                            Vec3::new(side * 2.8, 61., -8.7),
                            eyes,
                        ),
                        // Half of the chest, then of the abs
                        (
                            Vec3::new(11.5, 9., 3.),
                            Vec3::new(side * 6.2, 46.5, -8.8),
                            muscles,
                        ),
                        (
                            Vec3::new(6.5, 3., 1.5),
                            Vec3::new(side * 3.8, 38.2, -5.8),
                            muscles,
                        ),
                        (
                            Vec3::new(6.5, 3., 1.5),
                            Vec3::new(side * 3.8, 34.4, -5.8),
                            muscles,
                        ),
                    ],
                );
                self.spawn_limb(
                    body,
                    Vec3::new(side * 6., HIP_HEIGHT, 0.),
                    Limb {
                        rest: Quat::IDENTITY,
                        swing_angle: side * 0.45,
                    },
                    &[
                        (Vec3::new(11.5, 8., 12.5), Vec3::new(0., -3., 0.), shorts),
                        (Vec3::new(10.5, 8., 11.5), Vec3::new(0., -10., 0.), skin),
                        (Vec3::new(8.5, 8., 9.), Vec3::new(0., -17., 0.), skin),
                        (Vec3::new(9.5, 4., 13.), Vec3::new(0., -22., -1.5), skin),
                    ],
                );
                // Thick arms, the forearms bent forward. They stay within the hitbox: a bullet
                // going through them would look like a miss.
                self.spawn_limb(
                    body,
                    Vec3::new(side * 17., SHOULDER_HEIGHT + 6., 0.),
                    Limb {
                        rest: Quat::from_rotation_z(side * 0.1),
                        swing_angle: side * 0.3,
                    },
                    &[
                        // Shoulder, upper arm and its biceps
                        (Vec3::new(12., 11., 14.), Vec3::ZERO, skin),
                        (Vec3::new(9.5, 14., 11.), Vec3::new(0., -11., 0.), skin),
                        (Vec3::new(7.5, 8., 3.), Vec3::new(0., -9., -5.8), muscles),
                        // Forearm, fist
                        (Vec3::new(9., 9., 17.), Vec3::new(0., -17., -10.), skin),
                        (Vec3::new(9.8, 10., 9.), Vec3::new(0., -17., -21.), muscles),
                    ],
                );
            }
        });
    }

    /// What the zombies with a common build share, coming out of the ground: everything but the face and
    /// the arms, added by `spawn_face_and_arms`
    fn spawn_zombie_body(
        &self,
        character: &mut ChildSpawnerCommands,
        materials: &ZombieMaterials,
        spawn_face_and_arms: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        let ZombieMaterials {
            skin,
            shirt,
            trousers,
            blood,
            ..
        } = materials;

        character.spawn(rising_body()).with_children(|body| {
            self.spawn_boxes(
                body,
                &[
                    // Hips, torso, blood on the shirt
                    (Vec3::new(20., 7., 12.), Vec3::new(0., 26., 0.), trousers),
                    (Vec3::new(23., 18., 13.), Vec3::new(0., 38., 0.), shirt),
                    (Vec3::new(9., 11., 1.), Vec3::new(3., 38., -6.6), blood),
                    // Head sunk in the shoulders
                    (Vec3::new(16., 15., 15.), Vec3::new(0., 54., -3.), skin),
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
            }

            spawn_face_and_arms(body);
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
    fn look_always_changes_and_every_color_comes() {
        let mut rng = rand::thread_rng();
        let mut looks = vec![PlayerLook::random(&mut rng)];
        for _ in 0..500 {
            looks.push(looks[looks.len() - 1].another(&mut rng));
        }

        for pair in looks.windows(2) {
            assert_ne!(pair[0].hair, pair[1].hair);
            assert_ne!(pair[0].shirt, pair[1].shirt);
        }
        for hair in HairColor::ALL {
            for shirt in ShirtColor::ALL {
                let look = PlayerLook { hair, shirt };
                assert_eq!(looks.contains(&look), look.is_easy_to_see(), "{look:?}");
            }
        }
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
