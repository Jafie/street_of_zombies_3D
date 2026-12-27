//! The touch controls of a mobile browser: a stick under each thumb, the left one to move and the right
//! one to fire. `hud/stick.rs` draws them.

use bevy::input::touch::Touch;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Where the center of a stick is, from the bottom corner of the window on its side. In pixels of the
/// HUD, which shrinks on a small screen, like the radius.
pub const STICK_CENTER: Vec2 = Vec2::new(165.0, 150.0);
pub const STICK_RADIUS: f32 = 95.0;
/// A finger also grabs a stick from further, in radii of the stick: nobody looks at their thumbs while
/// they play
const GRAB_DISTANCE: f32 = 1.6;
/// Pushed less than this, in radii of the stick, it asks for no direction
const DEAD_ZONE: f32 = 0.2;

/// The sticks on the screen
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stick {
    /// On the left: moves the player
    Move,
    /// On the right: fires where it is pushed
    Fire,
}

impl Stick {
    /// How far a finger pushes the stick from its center, in radii of the stick. Up is positive.
    ///
    /// # Arguments
    ///
    /// * `position` - Where the finger is, from the top left corner of the window
    /// * `ui_scale` - Size of a pixel of the HUD
    fn push_at(self, position: Vec2, window_size: Vec2, ui_scale: f32) -> Vec2 {
        let position = Vec2::new(position.x, window_size.y - position.y) / ui_scale;
        let center = match self {
            Stick::Move => STICK_CENTER,
            Stick::Fire => Vec2::new(window_size.x / ui_scale - STICK_CENTER.x, STICK_CENTER.y),
        };

        (position - center) / STICK_RADIUS
    }
}

/// How the sticks are pushed
#[derive(Resource, Debug, Default)]
pub struct TouchControls {
    move_stick: StickState,
    fire_stick: StickState,
}

impl TouchControls {
    /// How far a stick is pushed from its center, up to a length of 1. Up is positive.
    pub fn push(&self, stick: Stick) -> Vec2 {
        match stick {
            Stick::Move => self.move_stick.push,
            Stick::Fire => self.fire_stick.push,
        }
    }

    /// Where to move the player, with a length of 1. `None` when the stick is at rest.
    pub(super) fn move_direction(&self) -> Option<Vec2> {
        self.move_stick.direction()
    }

    /// Where to fire on the screen, with a length of 1. `None` to not fire.
    ///
    /// It only stops once the finger is lifted: the thumb goes through the center of the stick to fire
    /// on the other side.
    pub(super) fn fire_direction(&self) -> Option<Vec2> {
        self.fire_stick.last_direction
    }

    /// # Arguments
    ///
    /// * `ui_scale` - Size of a pixel of the HUD
    fn update(&mut self, touches: &Touches, window_size: Vec2, ui_scale: f32) {
        self.move_stick.update(touches, |position| {
            Stick::Move.push_at(position, window_size, ui_scale)
        });
        self.fire_stick.update(touches, |position| {
            Stick::Fire.push_at(position, window_size, ui_scale)
        });
    }
}

/// The finger on a stick, and what it does. It keeps the stick until it is lifted, even when it slides
/// out of it.
#[derive(Debug, Default)]
struct StickState {
    finger: Option<u64>,
    push: Vec2,
    /// The last one asked for by this finger
    last_direction: Option<Vec2>,
}

impl StickState {
    /// Where the stick is pushed, with a length of 1. `None` when it is at rest.
    fn direction(&self) -> Option<Vec2> {
        (self.push.length() > DEAD_ZONE).then(|| self.push.normalize())
    }

    /// Follow the finger on the stick, or wait for one
    ///
    /// # Arguments
    ///
    /// * `push_at` - How far a finger at some position of the window pushes the stick
    fn update(&mut self, touches: &Touches, push_at: impl Fn(Vec2) -> Vec2) {
        let position_of = |finger: u64| touches.get_pressed(finger).map(Touch::position);

        if self.finger.and_then(position_of).is_none() {
            // It may already be there: a tap starts the game, and often lands where the stick appears
            let new_finger = touches
                .iter()
                .find(|touch| push_at(touch.start_position()).length() <= GRAB_DISTANCE);
            *self = StickState {
                finger: new_finger.map(Touch::id),
                ..Default::default()
            };
        }

        if let Some(position) = self.finger.and_then(position_of) {
            self.push = push_at(position).clamp_length_max(1.);
            self.last_direction = self.direction().or(self.last_direction);
        }
    }
}

/// Before the systems which move the player and make them fire
pub(super) fn read_touches_system(
    touches: Res<Touches>,
    ui_scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut controls: ResMut<TouchControls>,
) {
    controls.update(&touches, window.size(), ui_scale.0);
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::touch::{touch_screen_input_system, TouchInput, TouchPhase};

    use super::*;

    const WINDOW_SIZE: Vec2 = Vec2::new(844., 390.);
    const UI_SCALE: f32 = 0.5;
    const LEFT_THUMB: u64 = 1;
    const RIGHT_THUMB: u64 = 2;
    const OTHER_FINGER: u64 = 3;
    const DIRECTIONS: [Vec2; 3] = [Vec2::Y, Vec2::NEG_X, Vec2::new(0.6, -0.8)];

    /// The point of the window where a stick is pushed that far
    fn on(stick: Stick, push: Vec2) -> Vec2 {
        let from_corner = (STICK_CENTER + push * STICK_RADIUS) * UI_SCALE;
        let x = match stick {
            Stick::Move => from_corner.x,
            Stick::Fire => WINDOW_SIZE.x - (STICK_CENTER.x - push.x * STICK_RADIUS) * UI_SCALE,
        };
        Vec2::new(x, WINDOW_SIZE.y - from_corner.y)
    }

    fn assert_same_direction(direction: Option<Vec2>, expected: Vec2) {
        let direction = direction.unwrap();
        assert!(
            direction.distance(expected) < 1e-3,
            "{direction} for {expected}"
        );
    }

    /// A screen on which to put the fingers
    struct Screen {
        world: World,
        controls: TouchControls,
    }

    impl Screen {
        fn new() -> Self {
            let mut world = World::new();
            world.init_resource::<Touches>();
            world.init_resource::<Messages<TouchInput>>();
            Screen {
                world,
                controls: TouchControls::default(),
            }
        }

        fn touch(&mut self, id: u64, phase: TouchPhase, position: Vec2) -> &TouchControls {
            self.world.resource_mut::<Messages<TouchInput>>().clear();
            self.world.write_message(TouchInput {
                phase,
                position,
                window: Entity::PLACEHOLDER,
                force: None,
                id,
            });
            self.world
                .run_system_once(touch_screen_input_system)
                .unwrap();
            self.controls
                .update(self.world.resource::<Touches>(), WINDOW_SIZE, UI_SCALE);
            &self.controls
        }

        fn press(&mut self, id: u64, position: Vec2) -> &TouchControls {
            self.touch(id, TouchPhase::Started, position)
        }

        fn slide(&mut self, id: u64, position: Vec2) -> &TouchControls {
            self.touch(id, TouchPhase::Moved, position)
        }

        fn release(&mut self, id: u64) -> &TouchControls {
            self.touch(id, TouchPhase::Ended, Vec2::ZERO)
        }
    }

    #[test]
    fn left_stick_moves_the_player_in_every_direction() {
        let mut screen = Screen::new();
        screen.press(LEFT_THUMB, on(Stick::Move, Vec2::ZERO));

        for direction in DIRECTIONS {
            // As fast wherever the stick is pushed
            for push in [0.5, 1., 4.] {
                let controls = screen.slide(LEFT_THUMB, on(Stick::Move, direction * push));
                assert_same_direction(controls.move_direction(), direction);
                assert!(controls.push(Stick::Move).length() < 1.001);
                assert_eq!(controls.fire_direction(), None);
            }
        }

        // It does not go on through the center
        let controls = screen.slide(LEFT_THUMB, on(Stick::Move, Vec2::X * DEAD_ZONE * 0.9));
        assert_eq!(controls.move_direction(), None);

        let controls = screen.release(LEFT_THUMB);
        assert_eq!(controls.move_direction(), None);
        assert_eq!(controls.push(Stick::Move), Vec2::ZERO);
    }

    #[test]
    fn right_stick_fires_as_soon_as_it_is_touched() {
        for direction in DIRECTIONS {
            let mut screen = Screen::new();

            let controls = screen.press(RIGHT_THUMB, on(Stick::Fire, direction * 0.5));
            assert_same_direction(controls.fire_direction(), direction);
            assert_eq!(controls.move_direction(), None);

            let controls = screen.release(RIGHT_THUMB);
            assert_eq!(controls.fire_direction(), None);
            assert_eq!(controls.push(Stick::Fire), Vec2::ZERO);
        }
    }

    #[test]
    fn right_stick_goes_on_firing_through_its_center() {
        let mut screen = Screen::new();
        let controls = screen.press(RIGHT_THUMB, on(Stick::Fire, Vec2::ZERO));
        assert_eq!(controls.fire_direction(), None, "no direction yet");

        screen.slide(RIGHT_THUMB, on(Stick::Fire, Vec2::X));
        let controls = screen.slide(RIGHT_THUMB, on(Stick::Fire, Vec2::ZERO));
        assert_same_direction(controls.fire_direction(), Vec2::X);

        let controls = screen.slide(RIGHT_THUMB, on(Stick::Fire, Vec2::NEG_X));
        assert_same_direction(controls.fire_direction(), Vec2::NEG_X);
    }

    #[test]
    fn both_sticks_work_at_the_same_time() {
        let mut screen = Screen::new();
        screen.press(LEFT_THUMB, on(Stick::Move, Vec2::X));

        let controls = screen.press(RIGHT_THUMB, on(Stick::Fire, Vec2::Y));
        assert_same_direction(controls.move_direction(), Vec2::X);
        assert_same_direction(controls.fire_direction(), Vec2::Y);

        let controls = screen.release(LEFT_THUMB);
        assert_eq!(controls.move_direction(), None);
        assert_same_direction(controls.fire_direction(), Vec2::Y);
    }

    #[test]
    fn stick_obeys_its_first_finger() {
        let mut screen = Screen::new();
        screen.press(RIGHT_THUMB, on(Stick::Fire, Vec2::Y));

        let controls = screen.press(OTHER_FINGER, on(Stick::Fire, Vec2::X));
        assert_same_direction(controls.fire_direction(), Vec2::Y);

        let controls = screen.release(RIGHT_THUMB);
        assert_same_direction(controls.fire_direction(), Vec2::X);
    }

    #[test]
    fn touching_the_rest_of_the_screen_does_nothing() {
        let mut screen = Screen::new();

        let controls = screen.press(OTHER_FINGER, WINDOW_SIZE / 2.);
        assert_eq!(controls.move_direction(), None);
        assert_eq!(controls.fire_direction(), None);

        // Neither does it grab a stick on its way
        let controls = screen.slide(OTHER_FINGER, on(Stick::Fire, Vec2::X));
        assert_eq!(controls.fire_direction(), None);
    }

    #[test]
    fn finger_lost_by_the_browser_is_released() {
        let mut screen = Screen::new();
        screen.press(RIGHT_THUMB, on(Stick::Fire, Vec2::X));

        let controls = screen.touch(RIGHT_THUMB, TouchPhase::Canceled, Vec2::ZERO);
        assert_eq!(controls.fire_direction(), None);
    }
}
