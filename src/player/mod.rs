//! The character controlled by the player.

mod input;
mod touch;
mod transformation;

pub use input::FIRE_BUTTON;
pub use touch::{Stick, TouchControls, STICK_CENTER, STICK_RADIUS};
pub use transformation::{Transformation, GROWL, SPASMS};

use bevy::prelude::*;

use crate::animation::WalkAnimation;
use crate::bonus::BonusSlot;
use crate::combat::{Aim, ContactProtection, Faction, Health, HitFlash, Weapon, WeaponStats};
use crate::game::{despawn_on_restart, GameSet, GameState};
use crate::math::{facing_rotation, ground_to_world};
use crate::model::{CharacterModel, ModelAssets, PlayerLook};
use crate::physics::{Body, Hitbox, Movement};

const PLAYER_START_POSITION: Vec2 = Vec2::new(0.0, -215.0);
const PLAYER_START_DIRECTION: Vec2 = Vec2::Y;
pub const PLAYER_SPEED: f32 = 350.0;
const PLAYER_HEALTH: u32 = 5;
const PLAYER_HITBOX: Hitbox = Hitbox(Vec2::new(35., 40.));
pub const PLAYER_BODY: Body = Body(17.);
const PLAYER_WEAPON: WeaponStats = WeaponStats::PISTOL;
const PLAYER_HIT_FLASH: HitFlash = HitFlash::WHITE;

pub fn plugin(app: &mut App) {
    app.add_plugins((input::plugin, transformation::plugin))
        .insert_resource(PlayerLook::random(&mut rand::thread_rng()))
        .add_systems(
            OnEnter(GameState::Playing),
            (spawn_player_system, change_look_system),
        )
        .add_systems(
            Update,
            game_over_on_death_system
                .in_set(GameSet::Resolution)
                .run_if(in_state(GameState::Playing)),
        );
}

/// Marks the character controlled by the player. It keeps this mark as a zombie, on the game over
/// screen: the camera and the lights still follow it.
#[derive(Component)]
pub struct Player;

fn spawn_player_system(mut commands: Commands, models: Res<ModelAssets>) {
    commands
        .spawn((
            Player,
            Transform::from_translation(ground_to_world(PLAYER_START_POSITION, 0.0))
                .with_rotation(facing_rotation(PLAYER_START_DIRECTION)),
            Visibility::default(),
            Movement::standing(PLAYER_SPEED, PLAYER_START_DIRECTION),
            Aim(PLAYER_START_DIRECTION),
            (PLAYER_HITBOX, PLAYER_BODY),
            Health::new(PLAYER_HEALTH),
            PLAYER_HIT_FLASH,
            ContactProtection::default(),
            Faction::Player,
            Weapon::new(PLAYER_WEAPON),
            BonusSlot::default(),
            WalkAnimation::new(PLAYER_START_POSITION, 1.0),
            despawn_on_restart(),
        ))
        .with_children(|player| models.spawn_character(player, CharacterModel::Player));
}

/// Other hair and another shirt for each game. This also removes the colors of the zombie they became
/// in the last one.
fn change_look_system(
    models: Res<ModelAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut look: ResMut<PlayerLook>,
) {
    *look = look.another(&mut rand::thread_rng());
    models.paint_player(&mut materials, *look, 0., 0.);
}

/// End the game when the player dies, and turn them into a zombie. Before `Cleanup`, which despawns
/// whatever is dead.
fn game_over_on_death_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    player: Query<(Entity, &Health, &Transform), With<Player>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (entity, health, transform) in player.iter() {
        if health.is_dead() {
            transformation::start_transformation(&mut commands, &models, entity, transform);
            next_state.set(GameState::GameOver);
        }
    }
}
