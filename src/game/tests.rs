//! Plays the game without a window, to check that the systems work together.

use std::time::Duration;

use bevy::audio::AudioSource;
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::{gameplay_plugin, GameState};
use crate::combat::{Faction, Health, Hit};
use crate::ennemy::{spawn_ennemy, Ennemy};
use crate::hud;
use crate::math::{ground_to_world, world_to_ground};
use crate::model::ModelAssets;
use crate::physics::Hitbox;
use crate::player::Player;
use crate::progression::{PointValue, Score};
use crate::soundtrack::MusicSwitch;

const FRAME: Duration = Duration::from_millis(16);
const FRAMES_PER_SECOND: usize = 60;

/// The game on its title screen. There is no `InputPlugin`: the tests press the keys themselves.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Font>()
        .init_asset::<AudioSource>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<Key>>()
        .init_resource::<MusicSwitch>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .add_plugins((gameplay_plugin, hud::plugin));
    app.update();
    app
}

fn started_game() -> App {
    let mut app = game();
    tap(&mut app, KeyCode::Space);
    app
}

fn run(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
    }
}

fn hold(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
}

/// Press and release a key, then let the state it may change settle
fn tap(app: &mut App, key: KeyCode) {
    hold(app, key);
    run(app, 1);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
    run(app, 1);
}

fn state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

fn player(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<Player>>()
        .single(app.world())
        .expect("there should be one player")
}

fn position_of(app: &App, entity: Entity) -> Vec2 {
    world_to_ground(app.world().get::<Transform>(entity).unwrap().translation)
}

/// Spawn a zombie and kill it at once, with a hit going right
fn kill_a_zombie(app: &mut App) -> Entity {
    let world = app.world_mut();
    let others: Vec<Entity> = world
        .query_filtered::<Entity, With<Ennemy>>()
        .iter(world)
        .collect();
    world.resource_scope(|world, models: Mut<ModelAssets>| {
        spawn_ennemy(&mut world.commands(), &models, Vec2::ZERO, Vec2::Y);
    });
    world.flush();
    let zombie = world
        .query_filtered::<Entity, With<Ennemy>>()
        .iter(world)
        .find(|entity| !others.contains(entity))
        .unwrap();

    world.get_mut::<Health>(zombie).unwrap().take_damage(3);
    world.write_message(Hit {
        target: zombie,
        direction: Vec2::X,
        is_fatal: true,
    });
    run(app, 1);
    zombie
}

/// True when a text is on the screen, hidden texts excluded
fn is_shown(app: &mut App, text: &str) -> bool {
    let world = app.world_mut();
    let shown: Vec<Entity> = world
        .query::<(Entity, &Text)>()
        .iter(world)
        .filter(|(_, shown_text)| shown_text.0 == text)
        .map(|(entity, _)| entity)
        .collect();

    shown.into_iter().any(|entity| {
        let mut current = Some(entity);
        while let Some(node) = current {
            if world.get::<Visibility>(node) == Some(&Visibility::Hidden) {
                return false;
            }
            current = world.get::<ChildOf>(node).map(ChildOf::parent);
        }
        true
    })
}

#[test]
fn game_starts_on_space_with_a_player_model() {
    let mut app = game();
    assert_eq!(state(&app), GameState::Title);

    tap(&mut app, KeyCode::Space);
    assert_eq!(state(&app), GameState::Playing);

    let player = player(&mut app);
    assert!(app.world().get::<Children>(player).is_some());
}

#[test]
fn arrow_keys_move_the_player_on_the_ground() {
    let mut app = started_game();
    let player = player(&mut app);
    let start = position_of(&app, player);

    hold(&mut app, KeyCode::ArrowRight);
    hold(&mut app, KeyCode::ArrowUp);
    run(&mut app, 10);

    let moved = position_of(&app, player) - start;
    assert!(moved.x > 0. && moved.y > 0.);
    let translation = app.world().get::<Transform>(player).unwrap().translation;
    assert_eq!(translation.y, 0.);
}

#[test]
fn shooting_kills_and_scores() {
    let mut app = started_game();
    let player = player(&mut app);
    // The player starts facing away from the camera: right in the line of fire
    let position = position_of(&app, player) + Vec2::new(0., 120.);
    let target = app
        .world_mut()
        .spawn((
            Transform::from_translation(ground_to_world(position, 0.)),
            Hitbox(Vec2::new(40., 50.)),
            Health::new(3),
            Faction::Ennemy,
            PointValue::new(50),
        ))
        .id();

    hold(&mut app, KeyCode::Space);
    run(&mut app, 2 * FRAMES_PER_SECOND);

    assert!(app.world().get_entity(target).is_err());
    // 3 hits and a kill. A zombie appearing in the line of fire may add some.
    assert!(app.world().resource::<Score>().value() >= 3 * 50 + 4 * 50);
}

#[test]
fn killed_zombie_falls_then_disappears() {
    let mut app = started_game();
    let material_count = app.world().resource::<Assets<StandardMaterial>>().len();
    let zombie = kill_a_zombie(&mut app);

    // Still shown, but out of the game: nothing can hit it again
    assert!(app.world().get::<Children>(zombie).is_some());
    assert!(app.world().get::<Ennemy>(zombie).is_none());
    assert!(app.world().get::<Health>(zombie).is_none());
    assert!(app.world().get::<Hitbox>(zombie).is_none());

    run(&mut app, FRAMES_PER_SECOND / 2);
    let transform = app.world().get::<Transform>(zombie).unwrap();
    assert!(transform.translation.x > 0.);
    assert!(transform.up().dot(Vec3::X) > 0.99);

    // Fading out, with materials of its own
    run(&mut app, FRAMES_PER_SECOND / 2);
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert!(materials.len() > material_count);

    run(&mut app, FRAMES_PER_SECOND);
    assert!(app.world().get_entity(zombie).is_err());
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert_eq!(materials.len(), material_count);
}

#[test]
fn restart_removes_the_corpses() {
    let mut app = started_game();
    let player = player(&mut app);
    app.world_mut()
        .get_mut::<Health>(player)
        .unwrap()
        .take_damage(5);
    run(&mut app, 2);
    let zombie = kill_a_zombie(&mut app);

    tap(&mut app, KeyCode::KeyR);

    assert!(app.world().get_entity(zombie).is_err());
}

#[test]
fn death_ends_the_game_and_r_restarts_it() {
    let mut app = started_game();
    let first_player = player(&mut app);
    app.world_mut().resource_mut::<Score>().add(50);
    app.world_mut()
        .get_mut::<Health>(first_player)
        .unwrap()
        .take_damage(5);
    run(&mut app, 2);

    assert_eq!(state(&app), GameState::GameOver);
    assert!(app.world().get_entity(first_player).is_err());

    tap(&mut app, KeyCode::KeyR);

    assert_eq!(state(&app), GameState::Playing);
    let second_player = player(&mut app);
    assert_eq!(
        app.world().get::<Health>(second_player),
        Some(&Health::new(5))
    );
    assert_eq!(app.world().resource::<Score>().value(), 0);
}

#[test]
fn screens_follow_the_game() {
    let mut app = game();
    assert!(is_shown(&mut app, "STREET OF ZOMBIES"));
    assert!(!is_shown(&mut app, "GAME OVER"));

    tap(&mut app, KeyCode::Space);
    app.world_mut().resource_mut::<Score>().add(50);
    run(&mut app, 1);
    assert!(!is_shown(&mut app, "STREET OF ZOMBIES"));
    assert!(is_shown(&mut app, "0000050"));

    let player = player(&mut app);
    app.world_mut()
        .get_mut::<Health>(player)
        .unwrap()
        .take_damage(5);
    run(&mut app, 2);
    assert!(is_shown(&mut app, "GAME OVER"));

    tap(&mut app, KeyCode::KeyR);
    assert!(!is_shown(&mut app, "GAME OVER"));
}

#[test]
fn no_zombie_appears_before_the_game_starts() {
    let mut app = game();
    run(&mut app, 60 * FRAMES_PER_SECOND);

    let world = app.world_mut();
    assert_eq!(world.query::<&Ennemy>().iter(world).count(), 0);
}

#[test]
fn long_game_runs_without_any_player_input() {
    let mut app = started_game();

    // Long enough for zombies to appear, shoot, and be removed by a restart
    run(&mut app, 60 * FRAMES_PER_SECOND);
    if state(&app) == GameState::GameOver {
        tap(&mut app, KeyCode::KeyR);
        assert_eq!(state(&app), GameState::Playing);
    }
}
