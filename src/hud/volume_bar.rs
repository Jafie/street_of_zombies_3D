//! The volume of the game: a speaker and a bar to drag with the mouse, in the bottom right corner of
//! the window. Like the mute button next to it, it is there on every screen.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::UiGlobalTransform;

use super::{
    keep_press_from_game, ACCENT_COLOR, SOUND_CONTROL_BACKGROUND_COLOR, SOUND_CONTROL_HEIGHT,
    SOUND_CONTROL_MARGIN, SOUND_CONTROL_Z_INDEX, SOUND_OFF_COLOR, SOUND_ON_COLOR,
};
use crate::game::GameSet;
use crate::volume::{GameVolume, SoundSwitch};

/// Fixed, so the mute button can be placed next to it
pub(super) const PANEL_WIDTH: f32 = 170.0;

const ICON_SIZE: f32 = 20.0;
/// The icon is drawn bigger than shown, to stay sharp on high density screens
const ICON_PIXELS: u32 = 64;
/// Points tested along each side of a pixel, to smooth the edges of the icon
const ICON_SAMPLES: u32 = 4;

const BAR_LENGTH: f32 = 100.0;
const BAR_THICKNESS: f32 = 6.0;
const HANDLE_SIZE: f32 = 14.0;
/// The handle sticks out by half its size at both ends of the bar
const GRIP_WIDTH: f32 = BAR_LENGTH + HANDLE_SIZE;
const EMPTY_BAR_COLOR: Color = Color::srgb(0.22, 0.22, 0.26);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_volume_bar_system)
        .add_systems(
            Update,
            update_volume_bar_system
                .in_set(GameSet::Presentation)
                .run_if(resource_changed::<GameVolume>.or_eager(resource_changed::<SoundSwitch>)),
        );
}

/// Marks the speaker
#[derive(Component)]
struct SpeakerIcon;

/// Marks the part of the bar on the left of the handle
#[derive(Component)]
struct FilledBar;

/// Marks the parts of the bar that turn gray when the sound is off: the filled part and the handle
#[derive(Component)]
struct TintedPart;

fn spawn_volume_bar_system(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(SOUND_CONTROL_MARGIN),
                bottom: Val::Px(SOUND_CONTROL_MARGIN),
                width: Val::Px(PANEL_WIDTH),
                height: Val::Px(SOUND_CONTROL_HEIGHT),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..Default::default()
            },
            BackgroundColor(SOUND_CONTROL_BACKGROUND_COLOR),
            BorderColor::all(ACCENT_COLOR),
            SOUND_CONTROL_Z_INDEX,
        ))
        .observe(keep_press_from_game)
        .with_children(|panel| {
            panel.spawn((
                SpeakerIcon,
                ImageNode::new(images.add(speaker_image())),
                Node {
                    width: Val::Px(ICON_SIZE),
                    height: Val::Px(ICON_SIZE),
                    ..Default::default()
                },
            ));
            // As high as the panel, to be easy to grab
            panel
                .spawn(Node {
                    width: Val::Px(GRIP_WIDTH),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(HANDLE_SIZE / 2.0)),
                    ..Default::default()
                })
                .observe(set_volume_on_press)
                .observe(set_volume_on_drag)
                .with_children(spawn_bar);
        });
}

fn spawn_bar(grip: &mut ChildSpawnerCommands) {
    grip.spawn((
        Node {
            width: Val::Px(BAR_LENGTH),
            height: Val::Px(BAR_THICKNESS),
            border_radius: BorderRadius::MAX,
            ..Default::default()
        },
        BackgroundColor(EMPTY_BAR_COLOR),
    ))
    .with_children(|bar| {
        bar.spawn((
            FilledBar,
            TintedPart,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::MAX,
                ..Default::default()
            },
            BackgroundColor(SOUND_ON_COLOR),
        ))
        .with_child((
            TintedPart,
            Node {
                position_type: PositionType::Absolute,
                // Centered on the end of the filled part, and moving with it
                left: Val::Percent(100.0),
                margin: UiRect::left(Val::Px(-HANDLE_SIZE / 2.0)),
                top: Val::Px((BAR_THICKNESS - HANDLE_SIZE) / 2.0),
                width: Val::Px(HANDLE_SIZE),
                height: Val::Px(HANDLE_SIZE),
                border_radius: BorderRadius::MAX,
                ..Default::default()
            },
            BackgroundColor(SOUND_ON_COLOR),
        ));
    });
}

fn set_volume_on_press(
    press: On<PointerPress>,
    ui_scale: Res<UiScale>,
    grips: Query<(&ComputedNode, &UiGlobalTransform)>,
    volume: ResMut<GameVolume>,
    sound: ResMut<SoundSwitch>,
) {
    if press.button == PointerButton::Primary {
        let position = press.pointer.position / ui_scale.0;
        set_volume_from_pointer(press.entity, position, grips, volume, sound);
    }
}

/// The drag goes on when the mouse leaves the bar, until the button is released
fn set_volume_on_drag(
    drag: On<PointerDrag>,
    ui_scale: Res<UiScale>,
    grips: Query<(&ComputedNode, &UiGlobalTransform)>,
    volume: ResMut<GameVolume>,
    sound: ResMut<SoundSwitch>,
) {
    if drag.button == PointerButton::Primary {
        let position = drag.pointer.position / ui_scale.0;
        set_volume_from_pointer(drag.entity, position, grips, volume, sound);
    }
}

/// Move the handle under the pointer. Choosing a volume also turns the sound back on.
///
/// # Arguments
///
/// * `pointer_position` - In pixels of the HUD
fn set_volume_from_pointer(
    grip: Entity,
    pointer_position: Vec2,
    grips: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut volume: ResMut<GameVolume>,
    mut sound: ResMut<SoundSwitch>,
) {
    let Ok((node, transform)) = grips.get(grip) else {
        return;
    };
    // The layout is in physical pixels
    let position = pointer_position / node.inverse_scale_factor;
    if let Some(position) = node.normalize_point(*transform, position) {
        volume.set(level_at(position.x));
        if !sound.is_on() {
            sound.toggle();
        }
    }
}

/// The volume for a position on the grip, from -0.5 on its left edge to 0.5 on its right edge
fn level_at(grip_position: f32) -> f32 {
    grip_position * GRIP_WIDTH / BAR_LENGTH + 0.5
}

fn update_volume_bar_system(
    volume: Res<GameVolume>,
    sound: Res<SoundSwitch>,
    mut icon: Single<&mut ImageNode, With<SpeakerIcon>>,
    mut filled_bar: Single<&mut Node, With<FilledBar>>,
    mut tinted_parts: Query<&mut BackgroundColor, With<TintedPart>>,
) {
    let color = if sound.is_on() {
        SOUND_ON_COLOR
    } else {
        SOUND_OFF_COLOR
    };
    icon.color = color;
    for mut part_color in &mut tinted_parts {
        part_color.0 = color;
    }
    filled_bar.width = Val::Percent(volume.level() * 100.0);
}

/// The speaker, drawn here because the fonts have no such symbol. It is white, to be tinted.
fn speaker_image() -> Image {
    let samples_per_side = ICON_PIXELS * ICON_SAMPLES;
    let is_drawn = |x: u32, y: u32| {
        let sample = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        is_in_speaker(sample / samples_per_side as f32)
    };

    let mut data = Vec::with_capacity((ICON_PIXELS * ICON_PIXELS * 4) as usize);
    for y in 0..ICON_PIXELS {
        for x in 0..ICON_PIXELS {
            let drawn_samples = (0..ICON_SAMPLES * ICON_SAMPLES)
                .filter(|sample| {
                    is_drawn(
                        x * ICON_SAMPLES + sample % ICON_SAMPLES,
                        y * ICON_SAMPLES + sample / ICON_SAMPLES,
                    )
                })
                .count() as u32;
            let opacity = drawn_samples * 255 / (ICON_SAMPLES * ICON_SAMPLES);
            data.extend([255, 255, 255, opacity as u8]);
        }
    }

    Image::new(
        Extent3d {
            width: ICON_PIXELS,
            height: ICON_PIXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// True when a point of the icon, from (0, 0) to (1, 1), is part of the speaker: a box, a cone
/// opening to the right, and two sound waves
fn is_in_speaker(point: Vec2) -> bool {
    const BOX_LEFT: f32 = 0.04;
    const CONE_LEFT: f32 = 0.22;
    const CONE_RIGHT: f32 = 0.48;
    const BOX_HALF_HEIGHT: f32 = 0.14;
    const CONE_HALF_HEIGHT: f32 = 0.38;
    const WAVES_CENTER: Vec2 = Vec2::new(0.46, 0.5);
    const WAVE_RADII: [f32; 2] = [0.24, 0.44];
    const WAVE_HALF_THICKNESS: f32 = 0.045;

    let height = (point.y - 0.5).abs();
    let cone_progress = ((point.x - CONE_LEFT) / (CONE_RIGHT - CONE_LEFT)).max(0.);
    let is_in_body = (BOX_LEFT..=CONE_RIGHT).contains(&point.x)
        && height <= BOX_HALF_HEIGHT.lerp(CONE_HALF_HEIGHT, cone_progress);

    let from_center = point - WAVES_CENTER;
    // A quarter of a circle, on the right
    let is_in_waves = from_center.x > from_center.y.abs()
        && WAVE_RADII
            .iter()
            .any(|radius| (from_center.length() - radius).abs() <= WAVE_HALF_THICKNESS);

    is_in_body || is_in_waves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_of_the_bar_are_silent_and_full_test() {
        let bar_end = BAR_LENGTH / GRIP_WIDTH / 2.;

        assert!(level_at(-bar_end).abs() < 1e-5);
        assert!((level_at(0.) - 0.5).abs() < 1e-5);
        assert!((level_at(bar_end) - 1.).abs() < 1e-5);
    }

    #[test]
    fn speaker_is_drawn_inside_its_image_test() {
        let image = speaker_image();
        let opacity_at = |x: u32, y: u32| {
            let pixel = (y * ICON_PIXELS + x) as usize;
            image.data.as_ref().unwrap()[pixel * 4 + 3]
        };

        assert_eq!(opacity_at(ICON_PIXELS / 4, ICON_PIXELS / 2), 255);
        for i in 0..ICON_PIXELS {
            assert_eq!(opacity_at(i, 0), 0);
            assert_eq!(opacity_at(i, ICON_PIXELS - 1), 0);
        }
    }
}
