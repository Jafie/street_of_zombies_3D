//! What is shown over the game: the title screen, the scoreboard, the game over panel, the
//! controls of the sound, the mouse cursor, and the sticks of the mobile browsers.

mod cursor;
mod game_over;
mod music_button;
mod scoreboard;
mod stick;
mod title_screen;
mod volume_bar;

use bevy::input::InputSystems;
use bevy::picking::pointer::PointerId;
use bevy::picking::PickingSystems;
use bevy::prelude::*;

use crate::mobile::Device;
use crate::player::FIRE_BUTTON;

/// Dark red of the frames around the scoreboard and the panels
const ACCENT_COLOR: Color = Color::srgb(0.55, 0.06, 0.06);
const SCORE_COLOR: Color = Color::srgb(1.0, 0.84, 0.0);
/// Blood red of the big titles
const TITLE_COLOR: Color = Color::srgb(0.9, 0.1, 0.12);
const TITLE_SHADOW: TextShadow = TextShadow {
    offset: Vec2::splat(4.0),
    color: Color::BLACK,
};

// Shared by the mute button and the volume bar, side by side: see `sound_control_node`
const SOUND_CONTROL_HEIGHT: f32 = 31.0;
/// Space around the controls of the sound
const SOUND_CONTROL_MARGIN: f32 = 4.0;
const SOUND_CONTROL_BACKGROUND_COLOR: Color = Color::srgb(0.04, 0.04, 0.05);
/// Over the title screen
const SOUND_CONTROL_Z_INDEX: GlobalZIndex = GlobalZIndex(2);
const SOUND_ON_COLOR: Color = Color::WHITE;
const SOUND_OFF_COLOR: Color = Color::srgb(0.4, 0.4, 0.45);

pub fn plugin(app: &mut App) {
    app.add_plugins((
        title_screen::plugin,
        scoreboard::plugin,
        game_over::plugin,
        music_button::plugin,
        volume_bar::plugin,
        stick::plugin,
        cursor::plugin,
    ))
    // `keep_press_from_game` clears what `InputSystems` reads
    .configure_sets(PreUpdate, PickingSystems::Hover.after(InputSystems));
}

/// The frame of a control of the sound, in the bottom right corner of the window. On a mobile device, the
/// right thumb is there: it goes to the top right corner instead, below the scoreboard.
///
/// # Arguments
///
/// * `right` - Distance to the right side of the window
fn sound_control_node(device: Device, right: f32) -> Node {
    let (top, bottom) = match device {
        Device::Computer => (Val::Auto, Val::Px(SOUND_CONTROL_MARGIN)),
        Device::Mobile => (
            Val::Px(scoreboard::TOP_BAND_HEIGHT + SOUND_CONTROL_MARGIN),
            Val::Auto,
        ),
    };

    Node {
        position_type: PositionType::Absolute,
        right: Val::Px(right),
        top,
        bottom,
        height: Val::Px(SOUND_CONTROL_HEIGHT),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: BorderRadius::all(Val::Px(6.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..Default::default()
    }
}

/// Observer of the controls to click on: pressing them does not fire. The game sees nothing until
/// the button is pressed again, even when the mouse is dragged out of the control. The same goes for a
/// finger.
fn keep_press_from_game(
    press: On<PointerPress>,
    mut mouse_input: ResMut<ButtonInput<MouseButton>>,
    mut touches: ResMut<Touches>,
) {
    if let PointerId::Touch(finger) = press.pointer.id {
        touches.clear_just_pressed(finger);
    } else if press.button == PointerButton::Primary {
        mouse_input.reset(FIRE_BUTTON);
    }
}

fn text_font(font: &Handle<Font>, font_size: f32) -> TextFont {
    TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(font_size),
        ..Default::default()
    }
}

/// Zero-padded to 7 digits, like an arcade score
fn format_score(score: u32) -> String {
    format!("{:07}", score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_is_zero_padded_test() {
        assert_eq!(format_score(5050), "0005050");
    }

    #[test]
    fn long_score_is_not_truncated_test() {
        assert_eq!(format_score(123_456_789), "123456789");
    }
}
