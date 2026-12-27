//! What changes in the browser of a phone or of a tablet. The game fills the screen, however small it
//! is, and is played with the fingers: see `player/touch.rs`.
//!
//! `index.html` does what belongs to the page: it recognizes these browsers, hides their bars, and asks
//! to turn the phone sideways.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::game::GameSet;

/// Smallest window in which everything shown over the game fits at its full size
const FULL_SIZE_HUD_WINDOW: Vec2 = Vec2::new(1024.0, 560.0);

pub fn plugin(app: &mut App) {
    app.init_resource::<Device>()
        .init_resource::<UiScale>()
        .add_systems(
            Update,
            (fit_hud_system, pause_in_portrait_system)
                .before(GameSet::Input)
                .run_if(resource_equals(Device::Mobile)),
        );
}

/// What the game is played on
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Device {
    /// With a keyboard and a mouse
    #[default]
    Computer,
    /// A phone or a tablet, with nothing but a touch screen
    Mobile,
}

impl Device {
    /// Only the web version runs on the mobile devices
    pub fn detect() -> Self {
        if is_browser_mobile() {
            Device::Mobile
        } else {
            Device::Computer
        }
    }
}

/// True when `index.html` recognized a mobile browser
#[cfg(target_arch = "wasm32")]
fn is_browser_mobile() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .is_some_and(|page| page.has_attribute("data-mobile"))
}

#[cfg(not(target_arch = "wasm32"))]
fn is_browser_mobile() -> bool {
    false
}

/// Condition of the systems which wait for a tap: a finger has just touched the screen of a mobile
/// device, elsewhere than on the controls of the sound
pub fn is_screen_tapped(device: Res<Device>, touches: Res<Touches>) -> bool {
    *device == Device::Mobile && touches.any_just_pressed()
}

/// Shrink what is shown over the game to fit in the screen
fn fit_hud_system(
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut ui_scale: ResMut<UiScale>,
) {
    let scale = hud_scale(window.size());
    if ui_scale.0 != scale {
        ui_scale.0 = scale;
    }
}

/// Never larger than on a computer
fn hud_scale(window_size: Vec2) -> f32 {
    (window_size / FULL_SIZE_HUD_WINDOW).min_element().min(1.)
}

/// Stop the time while the phone is upright: the page then hides the game, to ask to turn it sideways
fn pause_in_portrait_system(
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut time: ResMut<Time<Virtual>>,
) {
    // The same rule as `orientation: portrait` in the style of the page
    if window.height() >= window.width() {
        time.pause();
    } else {
        time.unpause();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_shrinks_on_a_phone_test() {
        let phone = Vec2::new(844., 390.);
        let scale = hud_scale(phone);

        assert!(scale < 1.);
        assert!((FULL_SIZE_HUD_WINDOW * scale).cmple(phone + 0.01).all());
    }

    #[test]
    fn hud_keeps_its_size_on_a_large_tablet_test() {
        assert_eq!(hud_scale(Vec2::new(1366., 1024.)), 1.);
    }
}
