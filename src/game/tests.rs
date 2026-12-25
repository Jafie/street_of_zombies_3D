//! Plays the game without a window, to check that the systems work together.

use std::time::Duration;

use bevy::audio::{AudioSource, GlobalVolume};
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::{gameplay_plugin, GameAssets, GameState};
use crate::bonus::{BonusKind, BonusSlot};
use crate::combat::{Faction, Health, Hit, Weapon, WeaponStats};
use crate::ennemy::{spawn_ennemy, Ennemy};
use crate::hud;
use crate::math::{ground_to_world, world_to_ground};
use crate::model::ModelAssets;
use crate::physics::Hitbox;
use crate::player::Player;
use crate::progression::{PointValue, Score};
use crate::soundtrack::SoundSwitch;
use crate::voices;
use crate::volume::{self, GameVolume};

const FRAME: Duration = Duration::from_millis(16);
const FRAMES_PER_SECOND: usize = 60;

/// The game on its title screen. There is no `InputPlugin`: the tests press the keys themselves.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_asset::<AudioSource>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<Key>>()
        .init_resource::<SoundSwitch>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .add_plugins((gameplay_plugin, hud::plugin, voices::plugin, volume::plugin));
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

/// Give a bonus to the player, as if they had stepped on its drop
fn give_bonus(app: &mut App, kind: BonusKind) {
    let world = app.world_mut();
    let (mut bonus_slot, mut weapon) = world
        .query_filtered::<(&mut BonusSlot, &mut Weapon), With<Player>>()
        .single_mut(world)
        .unwrap();
    bonus_slot.apply(kind, &mut weapon);
}

/// Spawn a target that stands still, as tough as a zombie
fn spawn_target(app: &mut App, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Transform::from_translation(ground_to_world(position, 0.)),
            Hitbox(Vec2::new(40., 50.)),
            Health::new(3),
            Faction::Ennemy,
            PointValue::new(50),
        ))
        .id()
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

/// The materials of the model of an entity
fn materials_of(app: &mut App, entity: Entity) -> Vec<AssetId<StandardMaterial>> {
    let world = app.world_mut();
    let mut children = world.query::<&Children>();
    let mut parts = world.query::<&MeshMaterial3d<StandardMaterial>>();

    children
        .query(world)
        .iter_descendants(entity)
        .filter_map(|part| parts.get(world, part).ok())
        .map(|material| material.id())
        .collect()
}

/// The cries started since the last call. Nothing plays them in the tests, so they stay there.
fn take_cries(app: &mut App) -> Vec<Handle<AudioSource>> {
    let world = app.world_mut();
    let cries: Vec<(Entity, Handle<AudioSource>)> = world
        .query::<(Entity, &AudioPlayer)>()
        .iter(world)
        .map(|(entity, player)| (entity, player.0.clone()))
        .collect();

    cries
        .into_iter()
        .map(|(entity, sound)| {
            world.despawn(entity);
            sound
        })
        .collect()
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
    let target = spawn_target(&mut app, position);

    hold(&mut app, KeyCode::Space);
    run(&mut app, 2 * FRAMES_PER_SECOND);

    assert!(app.world().get_entity(target).is_err());
    // 3 hits and a kill. A zombie appearing in the line of fire may add some.
    assert!(app.world().resource::<Score>().value() >= 3 * 50 + 4 * 50);
}

#[test]
fn one_rocket_kills_a_group_and_spares_the_player() {
    let mut app = started_game();
    let player = player(&mut app);
    // The first one is in the line of fire, close enough for the explosion to reach the player
    let center = position_of(&app, player) + Vec2::new(0., 90.);
    let group = [
        Vec2::ZERO,
        Vec2::new(-90., 20.),
        Vec2::new(90., 20.),
        Vec2::new(0., 90.),
    ]
    .map(|offset| spawn_target(&mut app, center + offset));
    let distant = spawn_target(&mut app, center + Vec2::new(300., 0.));
    give_bonus(&mut app, BonusKind::Bazooka);

    tap(&mut app, KeyCode::Space);
    run(&mut app, FRAMES_PER_SECOND);

    for target in group {
        assert!(app.world().get_entity(target).is_err());
    }
    assert_eq!(app.world().get::<Health>(distant), Some(&Health::new(3)));
    assert_eq!(app.world().get::<Health>(player), Some(&Health::new(5)));
    assert!(is_shown(&mut app, "BAZOOKA  x2"));
}

#[test]
fn bazooka_is_given_back_after_three_rockets() {
    let mut app = started_game();
    let player = player(&mut app);
    give_bonus(&mut app, BonusKind::Bazooka);

    // Space is released between the shots, which reloads the other weapons
    for shots_left in [2, 1] {
        tap(&mut app, KeyCode::Space);
        run(&mut app, FRAMES_PER_SECOND);
        assert!(is_shown(&mut app, &format!("BAZOOKA  x{shots_left}")));
    }
    tap(&mut app, KeyCode::Space);

    let weapon = app.world().get::<Weapon>(player).unwrap();
    assert_eq!(weapon.stats(), WeaponStats::PISTOL);
    let bonus_slot = app.world().get::<BonusSlot>(player).unwrap();
    assert_eq!(bonus_slot.status(weapon), None);
}

#[test]
fn killed_zombie_falls_then_disappears() {
    let mut app = started_game();
    let shared_materials: Vec<_> = app
        .world()
        .resource::<Assets<StandardMaterial>>()
        .ids()
        .collect();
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
    let mut own_materials = materials_of(&mut app, zombie);
    own_materials.retain(|material| !shared_materials.contains(material));
    assert!(!own_materials.is_empty());

    run(&mut app, FRAMES_PER_SECOND);
    assert!(app.world().get_entity(zombie).is_err());
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert!(own_materials
        .into_iter()
        .all(|material| !materials.contains(material)));
}

#[test]
fn characters_cry_when_hit() {
    let mut app = started_game();
    let player = player(&mut app);
    let zombie = app.world_mut().spawn(Faction::Ennemy).id();
    let mut cries_after_hit = |target: Entity| {
        app.world_mut().write_message(Hit {
            target,
            direction: Vec2::X,
            is_fatal: false,
        });
        // The second frame checks that a hit is heard only once
        run(&mut app, 2);
        take_cries(&mut app)
    };

    let player_cries = cries_after_hit(player);
    let zombie_cries = cries_after_hit(zombie);

    let assets = app.world().resource::<GameAssets>();
    assert_eq!(player_cries, std::slice::from_ref(&assets.player_hit_sound));
    assert_eq!(zombie_cries, std::slice::from_ref(&assets.zombie_hit_sound));
}

#[test]
fn nothing_cries_while_the_sound_is_off() {
    let mut app = started_game();
    let toggle_sound = |app: &mut App| {
        app.world_mut().resource_mut::<SoundSwitch>().toggle();
    };

    // Cuts the cry already started
    kill_a_zombie(&mut app);
    toggle_sound(&mut app);
    run(&mut app, 1);
    assert!(take_cries(&mut app).is_empty());

    // Prevents the next ones, which are not heard late either
    kill_a_zombie(&mut app);
    toggle_sound(&mut app);
    run(&mut app, 1);
    assert!(take_cries(&mut app).is_empty());

    kill_a_zombie(&mut app);
    assert_eq!(take_cries(&mut app).len(), 1);
}

#[test]
fn volume_applies_to_the_whole_game() {
    let mut app = game();
    let full = app.world().resource::<GlobalVolume>().volume;

    app.world_mut().resource_mut::<GameVolume>().set(0.5);
    run(&mut app, 1);
    let lowered = app.world().resource::<GlobalVolume>().volume;
    assert!(lowered.to_linear() > 0. && lowered.to_linear() < full.to_linear());

    app.world_mut().resource_mut::<GameVolume>().set(0.);
    run(&mut app, 1);
    let silent = app.world().resource::<GlobalVolume>().volume;
    assert_eq!(silent.to_linear(), 0.);
}

#[test]
fn killed_zombie_is_heard_dying() {
    let mut app = started_game();
    kill_a_zombie(&mut app);

    let cries = take_cries(&mut app);

    let assets = app.world().resource::<GameAssets>();
    assert_eq!(cries, std::slice::from_ref(&assets.zombie_death_sound));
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
