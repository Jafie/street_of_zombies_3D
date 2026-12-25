//! How far the player got: the score and the difficulty.

mod difficulty;
mod score;

pub use difficulty::{Difficulty, DIFFICULTY_LEVELS};
#[cfg(test)]
pub use difficulty::{HARD_LEVEL, MAX_DIFFICULTY_LEVEL, STILL_OK_LEVEL};
pub use score::{PointValue, Score};

use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins((score::plugin, difficulty::plugin));
}
