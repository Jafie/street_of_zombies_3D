//! Wiring shared by every feature: the order of the systems in a frame, the game state, the
//! loaded assets and the play area.

mod arena;
mod assets;
mod schedule;
mod state;
#[cfg(test)]
mod tests;

pub use arena::{clamp_to_arena, is_outside_arena, random_position_around, ARENA_HALF_SIZE};
pub use assets::GameAssets;
#[cfg(test)]
pub use assets::SOUNDTRACK_LAYER_PATHS;
pub use schedule::GameSet;
pub use state::{despawn_on_restart, GameState};

use bevy::prelude::*;

use crate::{
    animation, bonus, camera, combat, ennemy, hud, mobile, model, physics, player, progression,
    scenery, soundtrack, voices, volume, wander,
};

/// Register the whole game: the shared wiring first, then every feature.
pub fn plugin(app: &mut App) {
    app.add_plugins((
        gameplay_plugin,
        scenery::plugin,
        hud::plugin,
        soundtrack::plugin,
        voices::plugin,
        volume::plugin,
    ));
}

/// The rules of the game, the characters and the obstacles, without the look of the city, the HUD and
/// the sound
fn gameplay_plugin(app: &mut App) {
    app.add_plugins((
        schedule::plugin,
        state::plugin,
        assets::plugin,
        mobile::plugin,
        model::plugin,
    ))
    .add_plugins((
        physics::plugin,
        scenery::map_plugin,
        animation::plugin,
        combat::plugin,
        progression::plugin,
        player::plugin,
        ennemy::plugin,
        wander::plugin,
        bonus::plugin,
        camera::plugin,
    ));
}
