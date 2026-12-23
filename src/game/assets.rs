//! Handles to the files under `assets/`, loaded once for the whole run.

use bevy::prelude::*;

const FONT_PATH: &str = "fonts/FiraSans-Bold.ttf";
const SYMBOL_FONT_PATH: &str = "fonts/DejaVuSans-Bold.ttf";
/// From the calmest to the most tense, written by `tools/compose_soundtrack.py`.
/// One layer per difficulty level.
pub const SOUNDTRACK_LAYER_PATHS: [&str; 6] = [
    "music/0_dread.ogg",
    "music/1_heartbeat.ogg",
    "music/2_pursuit.ogg",
    "music/3_swarm.ogg",
    "music/4_assault.ogg",
    "music/5_apocalypse.ogg",
];

pub fn plugin(app: &mut App) {
    // Loaded while the app is built rather than by a startup system, so every schedule can use
    // it: the `OnEnter` of the initial state runs before `PreStartup`.
    app.init_resource::<GameAssets>();
}

/// Every file of the game. Holding the handles keeps the files loaded. The 3D models are not files:
/// see `ModelAssets`.
#[derive(Resource)]
pub struct GameAssets {
    pub font: Handle<Font>,
    /// Has the symbols `font` lacks, such as the hearts of the scoreboard
    pub symbol_font: Handle<Font>,
    /// Layers of the soundtrack, meant to be played together
    pub soundtrack_layers: [Handle<AudioSource>; SOUNDTRACK_LAYER_PATHS.len()],
}

impl FromWorld for GameAssets {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        GameAssets {
            font: asset_server.load(FONT_PATH),
            symbol_font: asset_server.load(SYMBOL_FONT_PATH),
            soundtrack_layers: SOUNDTRACK_LAYER_PATHS.map(|path| asset_server.load(path)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// A missing file only shows up as a silent game or an empty text
    #[test]
    fn every_asset_file_exists() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");

        for path in [FONT_PATH, SYMBOL_FONT_PATH]
            .into_iter()
            .chain(SOUNDTRACK_LAYER_PATHS)
        {
            assert!(assets.join(path).is_file(), "{path} is missing");
        }
    }
}
