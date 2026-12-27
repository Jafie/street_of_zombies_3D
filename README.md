# Street of Zombies 3D

[![Build and deploy](https://github.com/Jafie/street_of_zombies_3D/actions/workflows/rust.yml/badge.svg)](https://github.com/Jafie/street_of_zombies_3D/actions/workflows/rust.yml)
[![MIT license](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

The 3D version of [Street of Zombies](https://github.com/Jafie/street_of_zombies), a Gun-And-Run
game written in [Rust](https://www.rust-lang.org/) with the [Bevy](https://bevyengine.org/) 0.20
engine.
The migration from 2D to 3D was done with the assistance of Claude Code.

![Screenshot](docs/screenshot.png)

**[Play it in your browser](https://jafie.github.io/street_of_zombies_3D/)**

## How to play

| Key | Action |
| --- | --- |
| ZQSD on an AZERTY keyboard, WASD on a QWERTY one | Move |
| Mouse | Aim: the player always looks at the red dot |
| Left click | Fire (hold), reload (release) |
| Space | Start the game |
| R | Restart after game over |
| M, or click on the icon | Sound on / off |
| Drag the bar in the bottom right corner | Volume |

### On a phone or a tablet

The [web version](https://jafie.github.io/street_of_zombies_3D/) recognizes the mobile browsers. The
game then fills the screen, held sideways, and is played with both thumbs:

| Touch | Action |
| --- | --- |
| Left stick | Move |
| Right stick | Fire in the direction in which you push it, until you lift your thumb |
| Controls at the top right | Mute, volume |
| Tap anywhere | Start the game, restart after game over |

It is paused while you hold the screen upright. Safari on iPhone keeps its own bars around the game:
to hide them, add the page to the home screen.

### The rules

Your hair (blonde, brown, black or red) and your shirt (black, white, green, red or yellow) change at
random from one game to the next.

You are in the middle of a city at night, and the view follows you. A park with a playground is at the
bottom left, a house in ruins at the top left, a construction site at the top right and a café at the
bottom right. Walls, cars, trees and street lamps stop you, the zombies and the bullets. The low
things, such as a bench or a fence, only stop the walkers: you can shoot over them.

Zombies climb out of the ground around you and hunt you through the streets. Those you leave far behind
come back closer to you. The difficulty rises every minute, and the music with
it. New kinds of zombies then join the first one:

| Zombie | Appears from | Behavior |
| --- | --- | --- |
| Green | EASY | Follows you at half your speed, and bites |
| Large purple bodybuilder, rare | NORMAL | Follows you at 0.3 times your speed, and bites. Has 10 lives instead of 3, and a deeper voice |
| Dark green with a gun | HARD | Follows you at 0.3 times your speed, and shoots at you |
| Zombie dog, rare | STILL OK? | Runs at you as fast as you do, and bites |

A bite costs one life, then nothing can bite you for a second.

When you lose the last one, you slowly turn into a zombie, and wander in the city with the others until
you press R. No new zombie appears in the meantime.

Step on the weapons floating over the ground to pick them up. A new one replaces the one you have. They
appear at random, and one appears near you at least every 15 seconds.

- The golden **machine gun** lasts 10 seconds.
- The blue **bazooka** has 3 rockets, and cannot be reloaded. A rocket always explodes: on a zombie,
  on an obstacle, on the border or at the end of its range. It hurts all the zombies around, but not you.
- The orange **shotgun** has 10 shots. Each fires 5 bullets at once, in different directions, half as
  often as the normal gun.
- The green **boomerang** can be thrown 4 times. It flies to the nearest zombie by itself, then bounces
  from one to the next, up to 7 hits, over the obstacles. It prefers zombies it has not hit yet, and disappears when nobody
  is left but the last one it hit.

## Build

Needs Rust 1.97.1 or later, and a graphics card with Vulkan.

```sh
cargo run             # build and launch the game
cargo test            # run all the tests, without a window
cargo build --release # optimized build

cargo fmt && cargo clippy --all-targets # to run before a commit
```

The first build compiles Bevy with optimizations and takes a few minutes. The next ones are fast.

Web version (needs the `wasm32-unknown-unknown` target, and a `wasm-bindgen-cli` of the same version
as `wasm-bindgen` in `Cargo.lock`):

```sh
cargo build --profile web --target wasm32-unknown-unknown
wasm-bindgen --remove-name-section --out-dir dist/target --out-name wasm --target web --no-typescript target/wasm32-unknown-unknown/web/street_of_zombies_3d.wasm
cp index.html LICENSE Credits.txt dist/ && cp -r assets dist/
python tools/third_party_licenses.py > dist/THIRD_PARTY_LICENSES.txt
python -m http.server -d dist 8080
```

## Continuous integration

[rust.yml](.github/workflows/rust.yml) runs on every push to `main` and every pull request:

- `lint` checks the formatting and the lints.
- `build` builds the desktop version on Linux and runs the tests. It uses the `ci` profile, without
  optimizations, to compile Bevy faster.
- `build-web` builds the web version, and keeps it as the `web-version` artifact of the run.
- `deploy-web`, only on `main` and once both builds have passed, publishes this artifact to the `web` branch,
  which GitHub Pages serves. It **replaces** the branch each time: never commit to it by hand.

`Cargo.lock` is tracked, so the CI builds with the same versions as you do. After a `cargo update`,
commit it.

## How it is made

The code keeps the organization of the 2D game: one Bevy plugin per feature, systems ordered by
`GameSet`, and the rules in plain methods covered by unit tests.

- **The rules are played on the ground, in 2D.** Speeds, ranges, hitboxes and the arena are `Vec2`
  in the units of the original game, but the arena has 8 times its area. `src/math.rs` is the only place that
  converts between the ground `(x, y)` and the world `(x, height, -y)`.
- **There is no model file.** Characters (`src/model`) and scenery (`src/scenery`) are assembled from
  boxes and cones. The characters share their meshes and materials.
- **The city is drawn once, on a `Blueprint`.** Each district is a function which draws shapes and says
  which ones are solid. The shapes are then merged into a few dozen large meshes with a single
  material, so that the whole city costs less to draw than its number of objects suggests. All the
  colors come from `src/scenery/palette.rs`.
- **The GPU does what moves by itself.** Shaders (`src/scenery/*.wesl`) draw the ground, the shadows of
  the clouds, the mist and the puddles, and move the flames, the smoke and the water. They use nothing
  that WebGL2 does not have. Only the moon casts shadows.
- **The zombies share a single map of the way to the player** (`src/ennemy/path.rs`), updated when the
  player moves: a horde costs about the same as one zombie. A test walks to 1500 places of the city and
  back. If it fails after you moved something, a passage is too narrow for the zombies.
- **`src/game/tests.rs` plays the game without a window**, to check that the systems work together.

| Path | Content |
| --- | --- |
| `src/game` | Game state, order of the systems, arena, files to load |
| `src/player`, `src/ennemy`, `src/wander.rs` | The characters and what drives them |
| `src/combat`, `src/bonus`, `src/progression` | Weapons, explosions and health, weapon bonuses, score and difficulty |
| `src/physics`, `src/math.rs` | Movement, hitboxes, obstacles, ground / world conversions |
| `src/model`, `src/animation.rs`, `src/camera.rs` | The characters in 3D, the view |
| `src/scenery` | The city: one file per district, its lights, its shaders |
| `index.html`, `src/mobile.rs`, `src/player/touch.rs` | The page of the web version, and what changes on a phone |
| `src/hud`, `src/soundtrack`, `src/voices.rs`, `src/volume.rs` | Text over the game, layered music, cries of the characters and sounds of the transformation, volume |

## Credits

The code, the music, the sounds and the 3D models are under the [MIT license](LICENSE). The fonts have their own licenses, see [Credits.txt](Credits.txt).

The web version is published with the licenses of the libraries it contains, listed by
`tools/third_party_licenses.py`. Do the same if you distribute the desktop version.
