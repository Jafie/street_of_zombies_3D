//! Plays the game without a window, to check that the systems work together.

use std::f32::consts::TAU;
use std::time::Duration;

use bevy::audio::{AudioSource, GlobalVolume};
use bevy::input::keyboard::Key;
use bevy::input::touch::{touch_screen_input_system, TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::window::PrimaryWindow;

use super::{clamp_to_arena, gameplay_plugin, GameAssets, GameState};
use crate::bonus::{BonusDrop, BonusKind, BonusSlot};
use crate::combat::{Aim, Boomerang, Faction, Health, Hit, Projectile, Weapon, WeaponStats};
use crate::ennemy::{spawn_ennemy, Ennemy, EnnemyKind};
use crate::hud;
use crate::math::{ground_to_world, world_to_ground};
use crate::mobile::Device;
use crate::model::{ModelAssets, PlayerLook};
use crate::physics::{Body, Hitbox, Movement, Obstacles};
use crate::player::{Player, Stick, Transformation, FIRE_BUTTON, STICK_CENTER, STICK_RADIUS};
use crate::progression::{PointValue, Score};
use crate::voices;
use crate::volume::{self, GameVolume, SoundSwitch};

const FRAME: Duration = Duration::from_millis(16);
const FRAMES_PER_SECOND: usize = 60;
/// A little more than the time the player takes to turn into a zombie
const TRANSFORMATION_FRAMES: usize = 4 * FRAMES_PER_SECOND + 15;

/// The screen of a phone held sideways, large enough for the HUD to keep its full size
const PHONE_SCREEN: Vec2 = Vec2::new(1200., 600.);
const LEFT_THUMB: u64 = 1;
const RIGHT_THUMB: u64 = 2;
/// A point of the screen far from both sticks
const AWAY_FROM_STICKS: Vec2 = Vec2::new(600., 200.);

/// The game on its title screen, on a map without any obstacle: most of the tests are about something
/// else
fn game() -> App {
    let mut app = game_in_the_city();
    app.insert_resource(Obstacles::default());
    app.update();
    app
}

/// The game on its title screen. There is no `InputPlugin`: the tests press the keys themselves.
fn game_in_the_city() -> App {
    game_in_the_city_on(Device::Computer)
}

fn game_in_the_city_on(device: Device) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_asset::<AudioSource>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<Key>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Touches>()
        .insert_resource(device)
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

/// The game on its title screen, in the browser of a phone
fn game_on_a_phone() -> App {
    let mut app = game_in_the_city_on(Device::Mobile);
    app.insert_resource(Obstacles::default())
        .add_message::<TouchInput>()
        .add_systems(PreUpdate, touch_screen_input_system);
    app.world_mut().spawn((
        Window {
            resolution: PHONE_SCREEN.as_uvec2().into(),
            ..Default::default()
        },
        PrimaryWindow,
    ));
    app.update();
    app
}

/// The same once the title screen reacts to the taps
fn loaded_game_on_a_phone() -> App {
    let mut app = game_on_a_phone();
    run(&mut app, FRAMES_PER_SECOND + 10);
    app
}

/// Put a finger on the screen, slide it or lift it
fn touch(app: &mut App, id: u64, phase: TouchPhase, position: Vec2) {
    app.world_mut().write_message(TouchInput {
        phase,
        position,
        window: Entity::PLACEHOLDER,
        force: None,
        id,
    });
    run(app, 1);
}

/// Tap the screen, then let the state it may change settle
fn tap_screen(app: &mut App) {
    touch(app, RIGHT_THUMB, TouchPhase::Started, AWAY_FROM_STICKS);
    touch(app, RIGHT_THUMB, TouchPhase::Ended, AWAY_FROM_STICKS);
    run(app, 1);
}

/// The point of the screen of the phone where a stick is pushed to its edge
fn on(stick: Stick, direction: Vec2) -> Vec2 {
    let center = Vec2::new(
        match stick {
            Stick::Move => STICK_CENTER.x,
            Stick::Fire => PHONE_SCREEN.x - STICK_CENTER.x,
        },
        PHONE_SCREEN.y - STICK_CENTER.y,
    );
    center + Vec2::new(direction.x, -direction.y) * STICK_RADIUS
}

fn projectile_count(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Projectile>().iter(world).count()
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

/// Hold the fire button
fn hold_trigger(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(FIRE_BUTTON);
}

/// Hold the fire button for a single frame
fn fire_once(app: &mut App) {
    hold_trigger(app);
    run(app, 1);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(FIRE_BUTTON);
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

/// Spawn a zombie facing away from the camera
fn spawn_zombie(app: &mut App, kind: EnnemyKind, position: Vec2) -> Entity {
    let world = app.world_mut();
    let others: Vec<Entity> = world
        .query_filtered::<Entity, With<Ennemy>>()
        .iter(world)
        .collect();
    world.resource_scope(|world, models: Mut<ModelAssets>| {
        spawn_ennemy(&mut world.commands(), &models, kind, position, Vec2::Y);
    });
    world.flush();
    let zombie = world
        .query_filtered::<Entity, With<Ennemy>>()
        .iter(world)
        .find(|entity| !others.contains(entity));
    zombie.unwrap()
}

/// Spawn a green zombie and kill it at once, with a hit going right
fn kill_a_zombie(app: &mut App) -> Entity {
    kill_a(app, EnnemyKind::Walker)
}

/// Spawn a zombie of some kind and kill it at once, with a hit going right
fn kill_a(app: &mut App, kind: EnnemyKind) -> Entity {
    let zombie = spawn_zombie(app, kind, Vec2::ZERO);
    let world = app.world_mut();
    let mut health = world.get_mut::<Health>(zombie).unwrap();
    let remaining = health.current();
    health.take_damage(remaining);
    world.write_message(Hit {
        target: zombie,
        direction: Vec2::X,
        is_fatal: true,
    });
    run(app, 1);
    zombie
}

/// Take all the lives of the player, and wait for the game over
fn kill_the_player(app: &mut App) -> Entity {
    let player = player(app);
    app.world_mut()
        .get_mut::<Health>(player)
        .unwrap()
        .take_damage(5);
    run(app, 2);
    assert_eq!(state(app), GameState::GameOver);
    player
}

/// The color of every part of the model of an entity
fn colors_of(app: &mut App, entity: Entity) -> Vec<Color> {
    let parts = materials_of(app, entity);
    let materials = app.world().resource::<Assets<StandardMaterial>>();

    parts
        .into_iter()
        .map(|part| materials.get(part).unwrap().base_color)
        .collect()
}

/// The look of the player in this game, after checking that they wear it
fn look_of_the_player(app: &mut App) -> PlayerLook {
    let player = player(app);
    let look = *app.world().resource::<PlayerLook>();
    let colors = colors_of(app, player);
    let count = |expected: Color| colors.iter().filter(|color| **color == expected).count();

    assert_eq!(count(look.hair.color()), 5, "{look:?}");
    // The chest and both sleeves
    assert_eq!(count(look.shirt.color()), 3, "{look:?}");
    look
}

/// Where all the zombies are, the player excluded
fn zombie_positions(app: &mut App) -> Vec<(Entity, Vec2)> {
    let world = app.world_mut();
    world
        .query_filtered::<(Entity, &Transform), With<Ennemy>>()
        .iter(world)
        .map(|(entity, transform)| (entity, world_to_ground(transform.translation)))
        .collect()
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
fn player_moves_at_the_same_speed_in_every_direction() {
    let distance_with = |keys: &[KeyCode]| {
        let mut app = started_game();
        let player = player(&mut app);
        let start = position_of(&app, player);
        for key in keys {
            hold(&mut app, *key);
        }
        run(&mut app, 10);

        let translation = app.world().get::<Transform>(player).unwrap().translation;
        assert_eq!(translation.y, 0.);
        position_of(&app, player).distance(start)
    };

    let straight = distance_with(&[KeyCode::KeyW]);
    assert!(straight > 40.);
    // Forwards and sideways relatively to the aim, and in diagonal
    for keys in [&[KeyCode::KeyA][..], &[KeyCode::KeyW, KeyCode::KeyD]] {
        assert!((distance_with(keys) - straight).abs() < 0.1, "{keys:?}");
    }
}

#[test]
fn player_looks_and_fires_where_they_aim_while_moving_elsewhere() {
    let mut app = started_game();
    let player = player(&mut app);
    app.world_mut().get_mut::<Aim>(player).unwrap().0 = Vec2::NEG_X;

    hold(&mut app, KeyCode::KeyD);
    hold_trigger(&mut app);
    run(&mut app, FRAMES_PER_SECOND / 2);

    assert!(position_of(&app, player).x > 100.);
    let transform = app.world().get::<Transform>(player).unwrap();
    assert!(transform.forward().dot(Vec3::NEG_X) > 0.99);
    let world = app.world_mut();
    let shots: Vec<(Movement, Faction)> = world
        .query_filtered::<(&Movement, &Faction), With<Projectile>>()
        .iter(world)
        .map(|(movement, faction)| (*movement, *faction))
        .collect();
    assert!(!shots.is_empty());
    for (movement, faction) in shots {
        assert_eq!(faction, Faction::Player);
        assert_eq!(movement.direction(), Vec2::NEG_X);
    }
}

#[test]
fn shooting_kills_and_scores() {
    let mut app = started_game();
    let player = player(&mut app);
    // The player starts facing away from the camera: right in the line of fire
    let position = position_of(&app, player) + Vec2::new(0., 120.);
    let target = spawn_target(&mut app, position);

    hold_trigger(&mut app);
    run(&mut app, 2 * FRAMES_PER_SECOND);

    assert!(app.world().get_entity(target).is_err());
    // 3 hits and a kill. A zombie appearing in the line of fire may add some.
    assert!(app.world().resource::<Score>().value() >= 3 * 50 + 4 * 50);
}

#[test]
fn zombies_without_a_gun_reach_the_player_and_bite() {
    for (kind, reach) in [
        (EnnemyKind::Walker, 30.),
        (EnnemyKind::Dog, 30.),
        // Larger: it stops further away
        (EnnemyKind::Bodybuilder, 40.),
    ] {
        let mut app = started_game();
        let player = player(&mut app);
        let zombie = spawn_zombie(&mut app, kind, Vec2::ZERO);
        let start = position_of(&app, zombie);

        // The player starts 215 away: more than 1 s for a walker
        run(&mut app, FRAMES_PER_SECOND / 2);
        assert_eq!(position_of(&app, zombie), start, "still climbing out");
        assert_eq!(app.world().get::<Health>(player), Some(&Health::new(5)));

        run(&mut app, 5 * FRAMES_PER_SECOND / 2);
        let distance = position_of(&app, zombie).distance(position_of(&app, player));
        assert!(distance < reach, "{kind:?} is {distance} away");
        let health = app.world().get::<Health>(player).unwrap();
        assert!(health.current() < health.max());
    }
}

#[test]
fn bodybuilder_is_larger_and_has_10_lives() {
    let mut app = started_game();
    let zombie = spawn_zombie(&mut app, EnnemyKind::Bodybuilder, Vec2::ZERO);

    let hitbox = app.world().get::<Hitbox>(zombie);
    assert_eq!(hitbox, Some(&Hitbox(Vec2::new(60., 75.))));
    let scale = app.world().get::<Transform>(zombie).unwrap().scale;
    assert_eq!(scale, Vec3::splat(1.5));

    let health = app.world().get::<Health>(zombie);
    assert_eq!(health, Some(&Health::new(10)));
}

#[test]
fn bodybuilder_dies_with_a_deeper_voice() {
    // Slower is deeper. Every cry is a little different, so listen to many.
    let death_speeds = |kind| -> Vec<f32> {
        let mut app = started_game();
        for _ in 0..30 {
            kill_a(&mut app, kind);
        }
        let death_sound = app
            .world()
            .resource::<GameAssets>()
            .zombie_death_sound
            .clone();
        let world = app.world_mut();
        let mut cries = world.query::<(&AudioPlayer, &PlaybackSettings)>();
        cries
            .iter(world)
            .filter(|(player, _)| player.0 == death_sound)
            .map(|(_, settings)| settings.speed)
            .collect()
    };

    let deepest_classic = death_speeds(EnnemyKind::Walker)
        .into_iter()
        .reduce(f32::min);
    let highest_bodybuilder = death_speeds(EnnemyKind::Bodybuilder)
        .into_iter()
        .reduce(f32::max);
    assert!(highest_bodybuilder.unwrap() < 0.85 * deepest_classic.unwrap());
}

#[test]
fn zombie_with_a_gun_follows_the_player_and_shoots_at_them() {
    for start in [
        Vec2::new(0., 200.),
        Vec2::new(-400., -215.),
        Vec2::new(300., 100.),
    ] {
        let mut app = started_game();
        let player = player(&mut app);
        let player_position = position_of(&app, player);
        let zombie = spawn_zombie(&mut app, EnnemyKind::Gunner, start);

        // Its first reload comes after 2.5 s
        run(&mut app, 3 * FRAMES_PER_SECOND);

        let walked =
            start.distance(player_position) - position_of(&app, zombie).distance(player_position);
        assert!(walked > 100., "walked {walked} from {start}");
        let world = app.world_mut();
        let shots: Vec<(Vec2, Vec2)> = world
            .query_filtered::<(&Transform, &Movement, &Faction), With<Projectile>>()
            .iter(world)
            .filter(|(_, _, faction)| **faction == Faction::Ennemy)
            .map(|(transform, movement, _)| {
                (world_to_ground(transform.translation), movement.direction())
            })
            .collect();
        assert!(!shots.is_empty());
        for (position, direction) in shots {
            let to_player = (player_position - position).normalize();
            assert!(direction.distance(to_player) < 1e-2, "from {start}");
        }
    }
}

#[test]
fn space_does_not_fire() {
    let mut app = started_game();

    hold(&mut app, KeyCode::Space);
    run(&mut app, FRAMES_PER_SECOND / 2);

    let world = app.world_mut();
    assert_eq!(world.query::<&Projectile>().iter(world).count(), 0);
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

    fire_once(&mut app);
    run(&mut app, FRAMES_PER_SECOND);

    for target in group {
        assert!(app.world().get_entity(target).is_err());
    }
    assert_eq!(app.world().get::<Health>(distant), Some(&Health::new(3)));
    assert_eq!(app.world().get::<Health>(player), Some(&Health::new(5)));
    assert!(is_shown(&mut app, "BAZOOKA  x2"));
}

#[test]
fn rocket_explodes_on_the_border() {
    let mut app = started_game();
    let player = player(&mut app);
    let border = clamp_to_arena(Vec2::new(5000., 0.));
    // Next to the border, but out of the line of fire
    let target = spawn_target(&mut app, border + Vec2::new(-30., 90.));
    let start = ground_to_world(border - Vec2::new(200., 0.), 0.);
    let world = app.world_mut();
    world.get_mut::<Transform>(player).unwrap().translation = start;
    world.get_mut::<Aim>(player).unwrap().0 = Vec2::X;
    give_bonus(&mut app, BonusKind::Bazooka);

    fire_once(&mut app);
    assert!(app.world().get_entity(target).is_ok());
    run(&mut app, FRAMES_PER_SECOND);

    assert!(app.world().get_entity(target).is_err());
}

#[test]
fn rocket_explodes_at_the_end_of_its_range() {
    let mut app = started_game();
    let player = player(&mut app);
    let start = clamp_to_arena(Vec2::new(-5000., 0.));
    // Far from the border, and out of the line of fire
    let end = start + Vec2::new(WeaponStats::BAZOOKA.range, 0.);
    let target = spawn_target(&mut app, end + Vec2::new(0., 90.));
    let world = app.world_mut();
    world.get_mut::<Transform>(player).unwrap().translation = ground_to_world(start, 0.);
    world.get_mut::<Aim>(player).unwrap().0 = Vec2::X;
    // A zombie appearing in the line of fire would stop the rocket
    let remove_zombies = |app: &mut App| {
        let world = app.world_mut();
        let zombies: Vec<Entity> = world
            .query_filtered::<Entity, With<Ennemy>>()
            .iter(world)
            .collect();
        for zombie in zombies {
            world.despawn(zombie);
        }
    };
    give_bonus(&mut app, BonusKind::Bazooka);

    fire_once(&mut app);
    for _ in 0..2 * FRAMES_PER_SECOND {
        run(&mut app, 1);
        remove_zombies(&mut app);
    }

    assert!(app.world().get_entity(target).is_err());
}

#[test]
fn bazooka_is_given_back_after_three_rockets() {
    let mut app = started_game();
    let player = player(&mut app);
    give_bonus(&mut app, BonusKind::Bazooka);

    // The trigger is released between the shots, which reloads the other weapons
    for shots_left in [2, 1] {
        fire_once(&mut app);
        run(&mut app, FRAMES_PER_SECOND);
        assert!(is_shown(&mut app, &format!("BAZOOKA  x{shots_left}")));
    }
    fire_once(&mut app);

    let weapon = app.world().get::<Weapon>(player).unwrap();
    assert_eq!(weapon.stats(), WeaponStats::PISTOL);
    let bonus_slot = app.world().get::<BonusSlot>(player).unwrap();
    assert_eq!(bonus_slot.status(weapon), None);
}

#[test]
fn shotgun_fires_five_bullets_for_one_amo() {
    let mut app = started_game();
    give_bonus(&mut app, BonusKind::Shotgun);

    fire_once(&mut app);

    let world = app.world_mut();
    let mut directions: Vec<f32> = world
        .query_filtered::<&Movement, With<Projectile>>()
        .iter(world)
        .map(|movement| movement.direction().to_angle())
        .collect();
    directions.sort_by(f32::total_cmp);
    directions.dedup();
    assert_eq!(directions.len(), 5);
    assert!(is_shown(&mut app, "SHOTGUN  x9"));
}

#[test]
fn boomerang_hits_the_nearest_zombies_without_aiming() {
    let mut app = started_game();
    // On both sides, while the player looks away from the camera
    let player = player(&mut app);
    let start = position_of(&app, player);
    let targets = [-120., 160.].map(|x| spawn_target(&mut app, start + Vec2::new(x, 0.)));
    give_bonus(&mut app, BonusKind::Boomerang);

    fire_once(&mut app);
    assert!(is_shown(&mut app, "BOOMERANG  x3"));
    // Long enough even if it goes through some zombies that just appeared
    run(&mut app, 2 * FRAMES_PER_SECOND);

    for target in targets {
        let health = app.world().get::<Health>(target);
        assert!(health.is_none_or(|health| health.current() < 3));
    }
    run(&mut app, 4 * FRAMES_PER_SECOND);
    let world = app.world_mut();
    assert_eq!(world.query::<&Boomerang>().iter(world).count(), 0);
}

/// In the city, where the walls leave less room, and from the first seconds of the game
#[test]
fn bonus_appears_near_the_player_at_least_every_15_seconds() {
    let mut app = game_in_the_city();
    tap(&mut app, KeyCode::Space);
    let player = player(&mut app);
    let mut known_drops: Vec<Entity> = Vec::new();
    let mut frames_without_drop = 0;
    let mut near_drop_count = 0;

    // The frames last 16 ms. One more second, for the rounding.
    let longest_wait = Duration::from_secs(16).as_millis() / FRAME.as_millis();
    for _ in 0..100 * FRAMES_PER_SECOND {
        app.world_mut().entity_mut(player).insert(Health::new(5));
        run(&mut app, 1);

        let player_position = position_of(&app, player);
        let world = app.world_mut();
        let drops: Vec<(Entity, Vec2)> = world
            .query_filtered::<(Entity, &Transform), With<BonusDrop>>()
            .iter(world)
            .map(|(drop, transform)| (drop, world_to_ground(transform.translation)))
            .collect();
        frames_without_drop += 1;
        for (drop, position) in drops {
            if !known_drops.contains(&drop) {
                known_drops.push(drop);
                if position.distance(player_position) < 300. {
                    frames_without_drop = 0;
                    near_drop_count += 1;
                }
            }
        }
        assert!(frames_without_drop < longest_wait);
    }
    assert!(near_drop_count >= 6, "{near_drop_count}");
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
fn only_the_player_cries_when_surviving_a_hit() {
    let mut app = started_game();
    let player = player(&mut app);
    let zombie = spawn_target(&mut app, Vec2::ZERO);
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
    assert!(zombie_cries.is_empty());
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
    kill_the_player(&mut app);
    let zombie = kill_a_zombie(&mut app);

    tap(&mut app, KeyCode::KeyR);

    assert!(app.world().get_entity(zombie).is_err());
}

#[test]
fn death_ends_the_game_and_r_restarts_it() {
    let mut app = started_game();
    app.world_mut().resource_mut::<Score>().add(50);
    let first_player = kill_the_player(&mut app);

    assert_eq!(state(&app), GameState::GameOver);
    assert!(app.world().get::<Health>(first_player).is_none());

    tap(&mut app, KeyCode::KeyR);

    assert_eq!(state(&app), GameState::Playing);
    assert!(app.world().get_entity(first_player).is_err());
    let second_player = player(&mut app);
    assert_eq!(
        app.world().get::<Health>(second_player),
        Some(&Health::new(5))
    );
    assert_eq!(app.world().resource::<Score>().value(), 0);
}

#[test]
fn dead_player_turns_into_a_zombie_and_walks_away() {
    let mut app = started_game();
    let look = look_of_the_player(&mut app);
    let (hair, shirt) = (look.hair.color(), look.shirt.color());
    let player = kill_the_player(&mut app);
    let place = position_of(&app, player);
    let colors_alive = colors_of(&mut app, player);

    // Slowly: they are still at it after 3.8 s
    run(&mut app, 3 * FRAMES_PER_SECOND + 45);
    assert!(app.world().get::<Transformation>(player).is_some());
    assert_eq!(position_of(&app, player), place);

    run(&mut app, FRAMES_PER_SECOND / 2);
    assert!(app.world().get::<Transformation>(player).is_none());
    let colors_dead = colors_of(&mut app, player);
    for (alive, dead) in colors_alive.into_iter().zip(colors_dead) {
        if alive == hair {
            assert_eq!(dead, hair, "they keep their hair");
        } else if alive == shirt {
            assert_ne!(dead, shirt, "their shirt gets dirty");
        }
    }

    // Nobody holds the keys any more
    let mut longest_way = 0f32;
    for _ in 0..20 * FRAMES_PER_SECOND {
        run(&mut app, 1);
        longest_way = longest_way.max(position_of(&app, player).distance(place));
    }
    assert!(longest_way > 100., "{longest_way}");
}

#[test]
fn restart_during_the_transformation_gives_a_healthy_player() {
    let mut app = started_game();
    let first_player = player(&mut app);
    let first_look = look_of_the_player(&mut app);
    let colors_alive = colors_of(&mut app, first_player);
    let entities = |app: &mut App| -> Vec<Entity> {
        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<Transform>>();
        query.iter(world).collect()
    };
    let camera_height = |app: &mut App| {
        let world = app.world_mut();
        let mut cameras = world.query_filtered::<&Transform, With<Camera3d>>();
        cameras.single(world).unwrap().translation.y
    };
    let (first_entities, height) = (entities(&mut app), camera_height(&mut app));

    kill_the_player(&mut app);
    run(&mut app, 3 * FRAMES_PER_SECOND);
    assert!(camera_height(&mut app) < 0.3 * height);
    assert_ne!(colors_of(&mut app, first_player), colors_alive);
    let mut game_entities = entities(&mut app);
    game_entities.retain(|entity| !first_entities.contains(entity));
    assert!(!game_entities.is_empty(), "their gun is on the ground");
    tap(&mut app, KeyCode::KeyR);

    let second_player = player(&mut app);
    let second_look = look_of_the_player(&mut app);
    assert_ne!(second_look.hair, first_look.hair);
    assert_ne!(second_look.shirt, first_look.shirt);
    // The rest of their body is as it was
    let healed = colors_of(&mut app, second_player);
    for (before, after) in colors_alive.into_iter().zip(healed) {
        if before == first_look.hair.color() {
            assert_eq!(after, second_look.hair.color());
        } else if before == first_look.shirt.color() {
            assert_eq!(after, second_look.shirt.color());
        } else {
            assert_eq!(after, before);
        }
    }
    assert_eq!(camera_height(&mut app), height);
    assert!(take_cries(&mut app).is_empty());
    // Nothing of the last game is left, neither their gun nor the zombies
    for entity in game_entities {
        assert!(app.world().get_entity(entity).is_err());
    }
}

#[test]
fn player_looks_different_in_every_game() {
    let mut app = started_game();
    let mut last_look = look_of_the_player(&mut app);

    for _ in 0..30 {
        kill_the_player(&mut app);
        tap(&mut app, KeyCode::KeyR);
        let look = look_of_the_player(&mut app);
        assert_ne!(look.hair, last_look.hair);
        assert_ne!(look.shirt, last_look.shirt);
        last_look = look;
    }
}

#[test]
fn no_zombie_appears_after_the_game() {
    let mut app = started_game();
    // Many of them would come at this score
    app.world_mut().resource_mut::<Score>().add(1_000_000);
    run(&mut app, 2 * FRAMES_PER_SECOND);
    kill_the_player(&mut app);

    let mut zombies = zombie_positions(&mut app).len();
    for _ in 0..60 {
        run(&mut app, FRAMES_PER_SECOND);
        let zombies_now = zombie_positions(&mut app).len();
        assert!(zombies_now <= zombies);
        zombies = zombies_now;
    }
}

#[test]
fn zombies_make_way_then_wander_after_the_game() {
    let mut app = game_in_the_city();
    tap(&mut app, KeyCode::Space);
    let player = player(&mut app);
    let place = position_of(&app, player);
    let kinds = [
        EnnemyKind::Walker,
        EnnemyKind::Gunner,
        EnnemyKind::Dog,
        EnnemyKind::Bodybuilder,
    ];
    let zombies: Vec<Entity> = (0..12)
        .map(|i| {
            let direction = Vec2::from_angle(i as f32 * TAU / 12.);
            spawn_zombie(&mut app, kinds[i % 4], place + 60. * direction)
        })
        .collect();
    // The time to climb out of the ground, while the player cannot die
    for _ in 0..FRAMES_PER_SECOND {
        app.world_mut().entity_mut(player).insert(Health::new(5));
        run(&mut app, 1);
    }
    kill_the_player(&mut app);

    // The camera is close: they are out of the way
    run(&mut app, 3 * FRAMES_PER_SECOND);
    for zombie in &zombies {
        let distance = position_of(&app, *zombie).distance(place);
        assert!(distance > 80., "{distance}");
    }

    let start = zombie_positions(&mut app);
    let mut longest_ways = vec![0f32; start.len()];
    for _ in 0..30 {
        run(&mut app, FRAMES_PER_SECOND);
        assert_zombies_are_not_in_a_wall(&mut app);
        for (way, (zombie, place)) in longest_ways.iter_mut().zip(&start) {
            *way = way.max(position_of(&app, *zombie).distance(*place));
        }
    }
    // Each on its own way, without a shot
    assert!(
        longest_ways.iter().all(|way| *way > 60.),
        "{longest_ways:?}"
    );
    let world = app.world_mut();
    assert_eq!(world.query::<&Projectile>().iter(world).count(), 0);
}

#[test]
fn transformation_is_heard() {
    let mut app = started_game();
    kill_the_player(&mut app);
    take_cries(&mut app);
    run(&mut app, TRANSFORMATION_FRAMES);
    let cries = take_cries(&mut app);

    let assets = app.world().resource::<GameAssets>();
    let count = |sound: &Handle<AudioSource>| cries.iter().filter(|cry| *cry == sound).count();
    assert_eq!(count(&assets.heartbeat_sound), 3);
    assert_eq!(count(&assets.crack_sound), 3);
    assert_eq!(count(&assets.moan_sound), 1);
    assert_eq!(count(&assets.growl_sound), 1);

    // Not again, now that they are a zombie
    run(&mut app, 10 * FRAMES_PER_SECOND);
    assert!(take_cries(&mut app).is_empty());
}

#[test]
fn transformation_is_silent_while_the_sound_is_off() {
    let mut app = started_game();
    app.world_mut().resource_mut::<SoundSwitch>().toggle();
    kill_the_player(&mut app);
    run(&mut app, TRANSFORMATION_FRAMES);

    assert!(take_cries(&mut app).is_empty());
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

    kill_the_player(&mut app);
    assert!(
        !is_shown(&mut app, "GAME OVER"),
        "would hide the player who turns into a zombie"
    );
    run(&mut app, TRANSFORMATION_FRAMES);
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

/// Where the zombies are, and whether they walk through something
fn assert_zombies_are_not_in_a_wall(app: &mut App) {
    let world = app.world_mut();
    let positions: Vec<(Vec2, f32)> = world
        .query_filtered::<(&Transform, &Body), With<Ennemy>>()
        .iter(world)
        .map(|(transform, body)| (world_to_ground(transform.translation), body.0))
        .collect();
    let obstacles = world.resource::<Obstacles>();

    for (position, radius) in positions {
        assert!(obstacles.is_free(position, radius - 2.), "{position}");
    }
}

#[test]
fn game_starts_in_the_middle_of_the_city() {
    let mut app = game_in_the_city();
    tap(&mut app, KeyCode::Space);

    let player = player(&mut app);
    let position = position_of(&app, player);
    assert!(app.world().resource::<Obstacles>().is_free(position, 100.));
}

#[test]
fn long_game_in_the_city_keeps_the_zombies_out_of_the_walls() {
    let mut app = game_in_the_city();
    tap(&mut app, KeyCode::Space);

    for _ in 0..30 {
        run(&mut app, 2 * FRAMES_PER_SECOND);
        assert_zombies_are_not_in_a_wall(&mut app);
        if state(&app) == GameState::GameOver {
            tap(&mut app, KeyCode::KeyR);
        }
    }
}

/// Straight ahead in every direction, from all over the city: nothing shall push the characters into
/// an obstacle
#[test]
fn nobody_can_be_squeezed_into_an_obstacle() {
    let app = game_in_the_city();
    let obstacles = app.world().resource::<Obstacles>();

    // A character of normal size, and the largest one
    for radius in [17., 25.5] {
        for (column, row) in (-31..=31).flat_map(|x| (-19..=19).map(move |y| (x, y))) {
            let start = Vec2::new(column as f32, row as f32) * 45.;
            if !obstacles.is_free(start, radius) {
                continue;
            }
            for turn in 0..8 {
                let heading = Vec2::from_angle((turn as f32 + 0.3 * column as f32) * TAU / 8.);
                let mut position = start;
                for _ in 0..40 {
                    position = obstacles.walk(position, position + heading * 3., radius);
                    assert!(obstacles.is_free(position, radius - 2.), "{position}");
                }
            }
        }
    }
}

/// From another district, around everything in between
#[test]
fn zombie_finds_the_player_through_the_city() {
    for start in [
        Vec2::new(-960., -300.),
        Vec2::new(700., 420.),
        Vec2::new(620., -380.),
        Vec2::new(-820., 520.),
    ] {
        let mut app = game_in_the_city();
        tap(&mut app, KeyCode::Space);
        let player = player(&mut app);
        let zombie = spawn_zombie(&mut app, EnnemyKind::Dog, start);

        let mut closest = f32::MAX;
        for _ in 0..40 * FRAMES_PER_SECOND {
            run(&mut app, 1);
            // Nobody else bites, and the player never dies
            app.world_mut().entity_mut(player).insert(Health::new(5));
            let distance = position_of(&app, zombie).distance(position_of(&app, player));
            closest = closest.min(distance);
            if closest < 45. {
                break;
            }
        }
        assert!(closest < 45., "from {start}, stopped at {closest}");
    }
}

#[test]
fn player_does_not_walk_through_a_car() {
    let mut app = game_in_the_city();
    tap(&mut app, KeyCode::Space);
    let player = player(&mut app);

    // Around the city in every direction, always straight ahead
    for key in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD] {
        hold(&mut app, key);
        for _ in 0..8 * FRAMES_PER_SECOND {
            run(&mut app, 1);
            // Bitten to death on the way, they walk on as a zombie: the walls stop them as well
            let position = position_of(&app, player);
            let obstacles = app.world().resource::<Obstacles>();
            assert!(obstacles.is_free(position, 15.), "{position}");
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(key);
    }
}

#[test]
fn game_on_a_phone_is_played_with_two_thumbs() {
    let mut app = loaded_game_on_a_phone();
    assert!(is_shown(&mut app, "TAP TO START"));
    tap_screen(&mut app);
    assert_eq!(state(&app), GameState::Playing);
    let player = player(&mut app);
    let start = position_of(&app, player);
    assert_eq!(projectile_count(&mut app), 0, "the first tap does not fire");

    touch(
        &mut app,
        LEFT_THUMB,
        TouchPhase::Started,
        on(Stick::Move, Vec2::X),
    );
    run(&mut app, 10);
    let moved = position_of(&app, player) - start;
    assert!(moved.x > 40. && moved.y.abs() < 0.1, "{moved}");
    assert_eq!(
        projectile_count(&mut app),
        0,
        "the left stick does not fire"
    );

    let on_fire_stick = on(Stick::Fire, Vec2::Y);
    touch(&mut app, RIGHT_THUMB, TouchPhase::Started, on_fire_stick);
    assert!(projectile_count(&mut app) > 0);
    touch(&mut app, RIGHT_THUMB, TouchPhase::Ended, on_fire_stick);
    // Longer than a projectile lives
    run(&mut app, 2 * FRAMES_PER_SECOND);
    assert_eq!(projectile_count(&mut app), 0, "the fire stops");

    tap_screen(&mut app);
    assert_eq!(projectile_count(&mut app), 0, "only the stick fires");

    touch(&mut app, LEFT_THUMB, TouchPhase::Ended, Vec2::ZERO);
    let stop = position_of(&app, player);
    run(&mut app, 10);
    assert_eq!(position_of(&app, player), stop);
}

#[test]
fn thumb_which_starts_the_game_already_holds_the_stick() {
    let mut app = loaded_game_on_a_phone();

    let on_fire_stick = on(Stick::Fire, Vec2::Y);
    touch(&mut app, RIGHT_THUMB, TouchPhase::Started, on_fire_stick);
    run(&mut app, FRAMES_PER_SECOND);

    assert_eq!(state(&app), GameState::Playing);
    assert!(projectile_count(&mut app) > 0);
}

#[test]
fn game_on_a_phone_restarts_on_a_tap_once_the_panel_is_shown() {
    let mut app = loaded_game_on_a_phone();
    tap_screen(&mut app);
    kill_the_player(&mut app);

    tap_screen(&mut app);
    assert_eq!(state(&app), GameState::GameOver, "still transforming");

    run(&mut app, TRANSFORMATION_FRAMES);
    assert!(is_shown(&mut app, "TAP TO RESTART"));
    tap_screen(&mut app);
    assert_eq!(state(&app), GameState::Playing);
}

#[test]
fn game_on_a_phone_is_paused_while_it_is_upright() {
    let mut app = loaded_game_on_a_phone();
    tap_screen(&mut app);
    let player = player(&mut app);
    touch(
        &mut app,
        LEFT_THUMB,
        TouchPhase::Started,
        on(Stick::Move, Vec2::X),
    );
    let turn_phone = |app: &mut App, screen: Vec2| {
        let world = app.world_mut();
        let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
        window.resolution.set(screen.x, screen.y);
        run(app, 2);
    };

    turn_phone(&mut app, PHONE_SCREEN.yx());
    let paused = position_of(&app, player);
    run(&mut app, 10);
    assert_eq!(position_of(&app, player), paused);

    turn_phone(&mut app, PHONE_SCREEN);
    run(&mut app, 10);
    assert_ne!(position_of(&app, player), paused);
}

#[test]
fn touches_do_nothing_on_a_computer() {
    let mut app = game();
    app.add_message::<TouchInput>()
        .add_systems(PreUpdate, touch_screen_input_system);

    tap_screen(&mut app);
    assert_eq!(state(&app), GameState::Title);
}

#[test]
fn taps_during_the_loading_do_not_skip_the_title_screen() {
    let mut app = game_on_a_phone();

    tap_screen(&mut app);
    assert_eq!(state(&app), GameState::Title);
}
