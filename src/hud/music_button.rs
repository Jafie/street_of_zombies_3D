//! The button that cuts the sound, music and cries, in the bottom right corner of the window. It is
//! there on every screen, title screen included.

use bevy::input::keyboard::Key;
use bevy::prelude::*;

use super::{
    keep_press_from_game, text_font, volume_bar, ACCENT_COLOR, SOUND_CONTROL_BACKGROUND_COLOR,
    SOUND_CONTROL_HEIGHT, SOUND_CONTROL_MARGIN, SOUND_CONTROL_Z_INDEX, SOUND_OFF_COLOR,
    SOUND_ON_COLOR,
};
use crate::game::{GameAssets, GameSet};
use crate::mobile::Device;
use crate::volume::SoundSwitch;

/// Character typed to cut the sound. Matched on what the key types and not on its position, which
/// is not the same on every keyboard layout.
const MUSIC_KEY: &str = "M";

const ICON_FONT_SIZE: f32 = 22.0;
const LABEL_FONT_SIZE: f32 = 16.0;
/// Size of the line crossing out the icon when the sound is off
const SLASH_SIZE: Vec2 = Vec2::new(28.0, 3.0);

/// Drawn with the symbol font: the main font has no music note
const ICON: &str = "♫";
const SLASH_COLOR: Color = Color::srgb(0.92, 0.12, 0.18);
const LABEL_COLOR: Color = Color::WHITE;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_music_button_system)
        .add_systems(
            Update,
            (
                toggle_music_on_key_system.in_set(GameSet::Input),
                update_music_button_system
                    .in_set(GameSet::Presentation)
                    .run_if(resource_changed::<SoundSwitch>),
            ),
        );
}

/// Marks the music note
#[derive(Component)]
struct MusicIcon;

/// Marks the text telling how to turn the sound off or on
#[derive(Component)]
struct MusicLabel;

/// Marks the line crossing out the music note, shown when the sound is off
#[derive(Component)]
struct MusicSlash;

fn spawn_music_button_system(mut commands: Commands, assets: Res<GameAssets>, device: Res<Device>) {
    let label = label_text(true, *device);

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                // On the left of the volume bar
                right: Val::Px(2.0 * SOUND_CONTROL_MARGIN + volume_bar::PANEL_WIDTH),
                bottom: Val::Px(SOUND_CONTROL_MARGIN),
                height: Val::Px(SOUND_CONTROL_HEIGHT),
                padding: UiRect::horizontal(Val::Px(10.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..Default::default()
            },
            BackgroundColor(SOUND_CONTROL_BACKGROUND_COLOR),
            BorderColor::all(ACCENT_COLOR),
            SOUND_CONTROL_Z_INDEX,
        ))
        // Not a `Button` widget: once focused, it would also react to space, which starts the game
        .observe(toggle_music_on_click)
        .observe(keep_press_from_game)
        .with_children(|button| {
            button
                .spawn(Node {
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..Default::default()
                })
                .with_children(|icon| {
                    icon.spawn((
                        MusicIcon,
                        Text::new(ICON),
                        text_font(&assets.symbol_font, ICON_FONT_SIZE),
                        TextColor(SOUND_ON_COLOR),
                    ));
                    icon.spawn((
                        MusicSlash,
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(SLASH_SIZE.x),
                            height: Val::Px(SLASH_SIZE.y),
                            ..Default::default()
                        },
                        UiTransform::from_rotation(Rot2::degrees(-45.0)),
                        BackgroundColor(SLASH_COLOR),
                        Visibility::Hidden,
                    ));
                });
            button.spawn((
                MusicLabel,
                Text::new(label),
                text_font(&assets.font, LABEL_FONT_SIZE),
                TextColor(LABEL_COLOR),
            ));
        });
}

fn toggle_music_on_click(click: On<PointerClick>, mut music: ResMut<SoundSwitch>) {
    if click.button == PointerButton::Primary {
        music.toggle();
    }
}

fn toggle_music_on_key_system(
    keyboard_input: Res<ButtonInput<Key>>,
    mut music: ResMut<SoundSwitch>,
) {
    if keyboard_input.get_just_pressed().any(is_music_key) {
        music.toggle();
    }
}

fn is_music_key(key: &Key) -> bool {
    matches!(key, Key::Character(character) if character.eq_ignore_ascii_case(MUSIC_KEY))
}

fn update_music_button_system(
    music: Res<SoundSwitch>,
    device: Res<Device>,
    mut icon_color: Single<&mut TextColor, With<MusicIcon>>,
    mut slash: Single<&mut Visibility, With<MusicSlash>>,
    mut label: Single<&mut Text, With<MusicLabel>>,
) {
    let (color, slash_visibility) = if music.is_on() {
        (SOUND_ON_COLOR, Visibility::Hidden)
    } else {
        (SOUND_OFF_COLOR, Visibility::Inherited)
    };
    icon_color.set_if_neq(TextColor(color));
    slash.set_if_neq(slash_visibility);
    label.0 = label_text(music.is_on(), *device);
}

fn label_text(is_music_on: bool, device: Device) -> String {
    let action = if is_music_on { "MUTE" } else { "UNMUTE" };
    match device {
        Device::Computer => format!("PRESS {MUSIC_KEY} TO {action}"),
        Device::Mobile => action.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_tells_what_the_key_does_test() {
        assert_eq!(label_text(true, Device::Computer), "PRESS M TO MUTE");
        assert_eq!(label_text(false, Device::Computer), "PRESS M TO UNMUTE");
    }

    #[test]
    fn label_names_no_key_without_a_keyboard_test() {
        assert_eq!(label_text(true, Device::Mobile), "MUTE");
        assert_eq!(label_text(false, Device::Mobile), "UNMUTE");
    }

    #[test]
    fn music_key_in_both_cases_test() {
        assert!(is_music_key(&Key::Character("m".into())));
        assert!(is_music_key(&Key::Character("M".into())));
    }

    #[test]
    fn other_keys_do_not_cut_the_music_test() {
        assert!(!is_music_key(&Key::Character("r".into())));
        assert!(!is_music_key(&Key::Space));
    }
}
