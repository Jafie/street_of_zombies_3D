mod animation;
mod bonus;
mod camera;
mod combat;
mod ennemy;
mod game;
mod hud;
mod math;
mod model;
mod physics;
mod player;
mod progression;
mod scenery;
mod soundtrack;
mod voices;
mod volume;
mod wander;

use bevy::prelude::*;
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::window::{CursorOptions, WindowPlugin, WindowResizeConstraints};

// Resolution
const GAME_RESOLUTION_WIDTH: u32 = 1280;
const GAME_RESOLUTION_HEIGHT: u32 = 720;
/// Smallest window in which the whole scoreboard fits
const MINIMUM_WINDOW_WIDTH: f32 = 1024.0;
const MINIMUM_WINDOW_HEIGHT: f32 = 640.0;

// Vulkan on desktop; the browser only has WebGL2 (Bevy's default `webgl2` feature).
#[cfg(not(target_arch = "wasm32"))]
const RENDER_BACKENDS: Backends = Backends::VULKAN;
#[cfg(target_arch = "wasm32")]
const RENDER_BACKENDS: Backends = Backends::GL;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Street of Zombies 3D".to_string(),
                        resolution: (GAME_RESOLUTION_WIDTH, GAME_RESOLUTION_HEIGHT).into(),
                        resize_constraints: WindowResizeConstraints {
                            min_width: MINIMUM_WINDOW_WIDTH,
                            min_height: MINIMUM_WINDOW_HEIGHT,
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                    // The game draws its own: see `hud/cursor.rs`
                    primary_cursor_options: Some(CursorOptions {
                        visible: false,
                        ..Default::default()
                    }),
                    ..Default::default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                        backends: Some(RENDER_BACKENDS),
                        ..Default::default()
                    })),
                    ..Default::default()
                }),
        )
        .add_plugins(game::plugin)
        .run();
}
