//! The zombies: what they are made of, how they behave, when they appear and how
//! they die.

mod ai;
mod death;
mod kind;
mod path;
mod spawn;

pub use kind::EnnemyKind;

use bevy::prelude::*;

use crate::animation::WalkAnimation;
use crate::combat::{Aim, ContactDamage, Faction, Health, HitFlash, Weapon, WeaponStats};
use crate::game::despawn_on_restart;
use crate::math::{facing_rotation, ground_to_world};
use crate::model::ModelAssets;
use crate::physics::{Body, Hitbox, Movement};
use crate::progression::PointValue;

/// Footprint of a zombie of normal size
const ENNEMY_FOOTPRINT: Vec2 = Vec2::new(40., 50.);
/// Radius of a zombie of normal size: how close it walks to the obstacles
const ENNEMY_BODY_RADIUS: f32 = 17.;
const ENNEMY_POINTS_PER_HIT: u32 = 50;
const ENNEMY_WEAPON: WeaponStats = WeaponStats::ZOMBIE_PISTOL;
const ENNEMY_BITE: ContactDamage = ContactDamage(1);
const ENNEMY_HIT_FLASH: HitFlash = HitFlash::RED;

pub fn plugin(app: &mut App) {
    app.add_plugins((ai::plugin, death::plugin, spawn::plugin));
}

/// Marks a zombie
#[derive(Component)]
pub struct Ennemy;

/// Spawn a zombie at `position`, facing `direction`
pub fn spawn_ennemy(
    commands: &mut Commands,
    models: &ModelAssets,
    kind: EnnemyKind,
    position: Vec2,
    direction: Vec2,
) -> Entity {
    let mut ennemy = commands.spawn((
        (Ennemy, kind),
        Transform::from_translation(ground_to_world(position, 0.0))
            .with_rotation(facing_rotation(direction))
            .with_scale(Vec3::splat(kind.size())),
        Visibility::default(),
        (
            Hitbox(ENNEMY_FOOTPRINT * kind.size()),
            Body(ENNEMY_BODY_RADIUS * kind.size()),
        ),
        Health::new(kind.health()),
        ENNEMY_HIT_FLASH,
        Faction::Ennemy,
        PointValue::new(ENNEMY_POINTS_PER_HIT),
        Movement::standing(kind.speed(), direction),
        ai::Chase::default(),
        WalkAnimation::new(position, kind.size()),
        despawn_on_restart(),
    ));
    ennemy.with_children(|ennemy| models.spawn_character(ennemy, kind.model()));

    match kind {
        EnnemyKind::Walker | EnnemyKind::Runner | EnnemyKind::Bodybuilder => {
            ennemy.insert(ENNEMY_BITE)
        }
        EnnemyKind::Gunner => ennemy.insert((
            // Empty: the first shots come after the first reload
            Weapon::new(ENNEMY_WEAPON),
            ai::ReloadCooldown::default(),
            // Looks at the player, even while it walks around an obstacle
            Aim(direction),
        )),
    };

    ennemy.id()
}
