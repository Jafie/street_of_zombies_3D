//! Moving entities, detecting contacts between them, and stopping them on the obstacles.

mod collision;
mod movement;
mod obstacle;

pub use collision::Hitbox;
pub use movement::{Body, Movement};
pub use obstacle::{Obstacle, Obstacles};

use bevy::prelude::*;

use crate::game::GameSet;

pub fn plugin(app: &mut App) {
    // No obstacle, until the map gives its own
    app.init_resource::<Obstacles>()
        .add_systems(Update, movement::movement_system.in_set(GameSet::Movement));
}
