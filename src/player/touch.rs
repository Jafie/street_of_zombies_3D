//! The touch controls of a mobile browser: a stick under the left thumb to move, and the rest of the
//! screen to aim and fire. `hud/stick.rs` draws the stick.

use bevy::input::touch::Touch;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Where the center of the stick is, from the bottom left corner of the window. In pixels of the HUD,
/// which shrinks on a small screen, like the radius.
pub const STICK_CENTER: Vec2 = Vec2::new(165.0, 150.0);
pub const STICK_RADIUS: f32 = 95.0;
/// A finger also grabs the stick from a little further, in radii of the stick: nobody looks at their
/// thumb while they play
const GRAB_DISTANCE: f32 = 1.4;
/// Pushed less than this, in radii of the stick, it does not move the player
const DEAD_ZONE: f32 = 0.2;

/// What the fingers on the screen are doing.
///
/// Each one keeps the role it got when it touched the screen, wherever it goes next: the thumb which
/// moves the player can slide out of the stick.
#[derive(Resource, Debug, Default)]
pub struct TouchControls {
    stick_finger: Option<u64>,
    stick_push: Vec2,
    /// The other fingers. The last one to touch the screen is at the end.
    aiming_fingers: Vec<u64>,
    aim_position: Option<Vec2>,
}

impl TouchControls {
    /// How far the stick is pushed from its center, up to a length of 1. Up is positive.
    pub fn stick_push(&self) -> Vec2 {
        self.stick_push
    }

    /// Where the stick moves the player, with a length of 1. `None` when it is at rest.
    pub(super) fn move_direction(&self) -> Option<Vec2> {
        (self.stick_push.length() > DEAD_ZONE).then(|| self.stick_push.normalize())
    }

    /// The point of the window to fire at. `None` when no finger asks to fire.
    pub(super) fn aim_position(&self) -> Option<Vec2> {
        self.aim_position
    }

    /// Follow the fingers already there, and give a role to the new ones
    ///
    /// # Arguments
    ///
    /// * `push_at` - How far a finger at some position of the window pushes the stick, in radii of it
    fn update(&mut self, touches: &Touches, push_at: impl Fn(Vec2) -> Vec2) {
        let position_of = |finger: u64| touches.get_pressed(finger).map(Touch::position);

        self.stick_finger
            .take_if(|finger| position_of(*finger).is_none());
        self.aiming_fingers
            .retain(|finger| position_of(*finger).is_some());

        for touch in touches.iter_just_pressed() {
            if push_at(touch.start_position()).length() > GRAB_DISTANCE {
                self.aiming_fingers.push(touch.id());
            } else {
                // A second finger on the stick does nothing
                self.stick_finger.get_or_insert(touch.id());
            }
        }

        self.stick_push = self
            .stick_finger
            .and_then(position_of)
            .map_or(Vec2::ZERO, |position| {
                push_at(position).clamp_length_max(1.)
            });
        self.aim_position = self.aiming_fingers.last().copied().and_then(position_of);
    }
}

/// Before the systems which move the player and make them fire
pub(super) fn read_touches_system(
    touches: Res<Touches>,
    ui_scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut controls: ResMut<TouchControls>,
) {
    controls.update(&touches, |position| {
        stick_push_at(position, window.height(), ui_scale.0)
    });
}

/// How far a finger pushes the stick from its center, in radii of the stick. Up is positive.
///
/// # Arguments
///
/// * `position` - Where the finger is, from the top left corner of the window
/// * `ui_scale` - Size of a pixel of the HUD
fn stick_push_at(position: Vec2, window_height: f32, ui_scale: f32) -> Vec2 {
    let from_corner = Vec2::new(position.x, window_height - position.y) / ui_scale;

    (from_corner - STICK_CENTER) / STICK_RADIUS
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::touch::{touch_screen_input_system, TouchInput, TouchPhase};

    use super::*;

    const WINDOW_HEIGHT: f32 = 390.;
    const UI_SCALE: f32 = 0.5;
    const LEFT_THUMB: u64 = 1;
    const RIGHT_THUMB: u64 = 2;
    const OTHER_FINGER: u64 = 3;
    /// Far from the stick
    const TARGET: Vec2 = Vec2::new(600., 100.);

    /// The point of the window where the stick is pushed that far
    fn on_stick(push: Vec2) -> Vec2 {
        let from_corner = (STICK_CENTER + push * STICK_RADIUS) * UI_SCALE;
        Vec2::new(from_corner.x, WINDOW_HEIGHT - from_corner.y)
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
                .update(self.world.resource::<Touches>(), |position| {
                    stick_push_at(position, WINDOW_HEIGHT, UI_SCALE)
                });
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
    fn stick_moves_the_player_in_every_direction() {
        let mut screen = Screen::new();
        assert_eq!(
            screen.press(LEFT_THUMB, on_stick(Vec2::ZERO)).stick_push(),
            Vec2::ZERO
        );

        for direction in [Vec2::Y, Vec2::NEG_X, Vec2::new(0.6, -0.8)] {
            // As fast wherever the stick is pushed
            for push in [0.5, 1., 4.] {
                let controls = screen.slide(LEFT_THUMB, on_stick(direction * push));
                let moved = controls.move_direction().unwrap();
                assert!(moved.distance(direction) < 1e-3, "{moved} for {direction}");
                assert!(controls.stick_push().length() < 1.001);
                assert_eq!(controls.aim_position(), None);
            }
        }

        assert_eq!(screen.release(LEFT_THUMB).move_direction(), None);
    }

    #[test]
    fn stick_barely_pushed_does_not_move_the_player() {
        let controls_move = Screen::new()
            .press(LEFT_THUMB, on_stick(Vec2::X * DEAD_ZONE * 0.9))
            .move_direction();

        assert_eq!(controls_move, None);
    }

    #[test]
    fn finger_on_the_rest_of_the_screen_aims_until_released() {
        let mut screen = Screen::new();

        let controls = screen.press(RIGHT_THUMB, TARGET);
        assert_eq!(controls.aim_position(), Some(TARGET));
        assert_eq!(controls.move_direction(), None);

        // Over the stick: it still aims
        let position = on_stick(Vec2::ZERO);
        let controls = screen.slide(RIGHT_THUMB, position);
        assert_eq!(controls.aim_position(), Some(position));
        assert_eq!(controls.move_direction(), None);

        assert_eq!(screen.release(RIGHT_THUMB).aim_position(), None);
    }

    #[test]
    fn both_thumbs_work_at_the_same_time() {
        let mut screen = Screen::new();
        screen.press(LEFT_THUMB, on_stick(Vec2::X));

        let controls = screen.press(RIGHT_THUMB, TARGET);
        assert_eq!(controls.move_direction(), Some(Vec2::X));
        assert_eq!(controls.aim_position(), Some(TARGET));

        let controls = screen.release(LEFT_THUMB);
        assert_eq!(controls.move_direction(), None);
        assert_eq!(controls.aim_position(), Some(TARGET));
    }

    #[test]
    fn last_finger_on_the_screen_aims() {
        let mut screen = Screen::new();
        let other_target = TARGET + 50.;
        screen.press(RIGHT_THUMB, TARGET);

        let controls = screen.press(OTHER_FINGER, other_target);
        assert_eq!(controls.aim_position(), Some(other_target));
        assert_eq!(
            screen.release(OTHER_FINGER).aim_position(),
            Some(TARGET),
            "back to the one still there"
        );
    }

    #[test]
    fn finger_lost_by_the_browser_is_released() {
        let mut screen = Screen::new();
        screen.press(LEFT_THUMB, on_stick(Vec2::X));

        let controls = screen.touch(LEFT_THUMB, TouchPhase::Canceled, Vec2::ZERO);
        assert_eq!(controls.move_direction(), None);
    }
}
