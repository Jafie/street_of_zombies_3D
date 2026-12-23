//! The zombies: what they are made of, how they behave, when they appear and how
//! they die.

mod ai;
mod death;
mod spawn;

use bevy::prelude::*;

use crate::animation::WalkAnimation;
use crate::combat::{Faction, Health, HitFlash, Weapon, WeaponStats};
use crate::game::despawn_on_restart;
use crate::math::{facing_rotation, ground_to_world};
use crate::model::{CharacterModel, ModelAssets};
use crate::physics::{Hitbox, Movement};
use crate::progression::PointValue;

const ENNEMY_SPEED: f32 = 200.0;
const ENNEMY_HEALTH: u32 = 3;
const ENNEMY_HITBOX: Hitbox = Hitbox(Vec2::new(40., 50.));
const ENNEMY_POINTS_PER_HIT: u32 = 50;
const ENNEMY_WEAPON: WeaponStats = WeaponStats::ZOMBIE_PISTOL;
const ENNEMY_HIT_FLASH: HitFlash = HitFlash::RED;

pub fn plugin(app: &mut App) {
    app.add_plugins((ai::plugin, death::plugin, spawn::plugin));
}

/// Marks a zombie
#[derive(Component)]
pub struct Ennemy;

/// Spawn a zombie wandering around `position`
pub fn spawn_ennemy(
    commands: &mut Commands,
    models: &ModelAssets,
    position: Vec2,
    direction: Vec2,
) {
    commands
        .spawn((
            Ennemy,
            Transform::from_translation(ground_to_world(position, 0.0))
                .with_rotation(facing_rotation(direction)),
            Visibility::default(),
            Movement::new(ENNEMY_SPEED, direction),
            ENNEMY_HITBOX,
            Health::new(ENNEMY_HEALTH),
            ENNEMY_HIT_FLASH,
            Faction::Ennemy,
            PointValue::new(ENNEMY_POINTS_PER_HIT),
            // Empty: the first shots come after the first reload
            Weapon::new(ENNEMY_WEAPON),
            ai::Wander::new(position),
            ai::ReloadCooldown::default(),
            WalkAnimation::new(position),
            despawn_on_restart(),
        ))
        .with_children(|ennemy| models.spawn_character(ennemy, CharacterModel::Zombie));
}
