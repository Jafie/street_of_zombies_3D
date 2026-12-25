//! Bonuses: drops appear on the map, and picking one up gives a bonus, which
//! lasts for some time or some shots.
//!
//! To add a bonus, add a `BonusKind` variant in `kind.rs`, with its match arms and its place in
//! `BonusKind::ALL`, and its model in `spawn_bonus_drop`. A bonus that is not a weapon
//! also needs its effect applied and reverted in `BonusSlot`.

mod drop;
mod kind;
mod slot;

#[cfg(test)]
pub use drop::BonusDrop;
pub use kind::BonusKind;
pub use slot::{BonusRemaining, BonusSlot, BonusStatus};

use bevy::prelude::*;

use crate::game::{GameSet, GameState};

pub fn plugin(app: &mut App) {
    app.init_resource::<drop::BonusWait>()
        .add_systems(OnEnter(GameState::Playing), drop::reset_bonus_wait_system)
        .add_systems(
            Update,
            (
                (
                    slot::bonus_countdown_system,
                    drop::expire_bonus_drops_system,
                )
                    .in_set(GameSet::Behavior)
                    .run_if(in_state(GameState::Playing)),
                drop::pick_up_bonus_drops_system
                    .in_set(GameSet::Collision)
                    .run_if(in_state(GameState::Playing)),
                drop::spawn_bonus_drops_system
                    .in_set(GameSet::Spawn)
                    .run_if(in_state(GameState::Playing)),
                drop::float_bonus_drops_system.in_set(GameSet::Presentation),
            ),
        );
}
