//! Whether the game is on its title screen, running or over, and starting a new one.

use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;

use crate::game::GameSet;
use crate::mobile::{is_screen_tapped, Device};
use crate::player::Transformation;

/// How long the title screen ignores the taps, in seconds. A phone can freeze while it draws the city
/// for the first time: the taps of an impatient player then arrive all at once, and would start the
/// game before they see anything.
const TAPS_IGNORED_SECS: f32 = 1.0;

/// Whether a game has started and the player is still alive
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// The front page shown at launch. It is left for good when the first game starts.
    #[default]
    Title,
    Playing,
    GameOver,
}

pub fn plugin(app: &mut App) {
    app.init_state::<GameState>().add_systems(
        Update,
        (
            start_game_system
                .run_if(in_state(GameState::Title))
                .run_if(input_just_pressed(KeyCode::Space).or_else(is_start_tapped)),
            start_game_system
                .run_if(in_state(GameState::GameOver))
                .run_if(input_just_pressed(KeyCode::KeyR).or_else(is_restart_tapped)),
        )
            .in_set(GameSet::Input),
    );
}

/// Marks an entity that belongs to a single game: it is despawned when a new game starts.
///
/// Ennemies, projectiles and bonus drops keep living on the game over screen, so they are
/// despawned when leaving it rather than when leaving `Playing`.
pub fn despawn_on_restart() -> DespawnOnExit<GameState> {
    DespawnOnExit(GameState::GameOver)
}

/// Start the first game, or a new one
fn start_game_system(mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Playing);
}

fn is_start_tapped(time: Res<Time>, device: Res<Device>, touches: Res<Touches>) -> bool {
    time.elapsed_secs() > TAPS_IGNORED_SECS && is_screen_tapped(device, touches)
}

/// The player dies with their fingers on the screen, still firing: their taps only restart the game
/// once the game over panel asks for it, when they are a zombie
fn is_restart_tapped(
    device: Res<Device>,
    touches: Res<Touches>,
    transformations: Query<(), With<Transformation>>,
) -> bool {
    transformations.is_empty() && is_screen_tapped(device, touches)
}
