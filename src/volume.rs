//! What the player chooses to hear, music and cries: the volume, and whether there is any sound.

use bevy::audio::{GlobalVolume, Volume};
use bevy::prelude::*;

use crate::game::GameSet;

pub fn plugin(app: &mut App) {
    app.init_resource::<GlobalVolume>()
        .init_resource::<GameVolume>()
        .init_resource::<SoundSwitch>()
        .add_systems(
            Update,
            apply_volume_system
                .in_set(GameSet::Presentation)
                .run_if(resource_changed::<GameVolume>),
        );
}

/// The volume chosen by the player, from 0 (silent) to 1 (full). Kept from one game to the next.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct GameVolume(f32);

impl Default for GameVolume {
    fn default() -> Self {
        GameVolume(1.)
    }
}

impl GameVolume {
    pub fn level(&self) -> f32 {
        self.0
    }

    /// Set the volume, bringing it back between silent and full
    pub fn set(&mut self, level: f32) {
        self.0 = level.clamp(0., 1.);
    }

    /// The ear hears ratios: squared, half the level sounds about half as loud
    fn gain(&self) -> Volume {
        Volume::Linear(self.0 * self.0)
    }
}

/// Whether the player wants sound: the music and the cries. Kept from one game to the next.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundSwitch {
    is_on: bool,
}

impl Default for SoundSwitch {
    fn default() -> Self {
        SoundSwitch { is_on: true }
    }
}

impl SoundSwitch {
    pub fn is_on(&self) -> bool {
        self.is_on
    }

    pub fn toggle(&mut self) {
        self.is_on = !self.is_on;
    }
}

/// Change the volume of the sounds to come and of those already playing: Bevy only applies its
/// global volume to a sound when it starts.
fn apply_volume_system(
    volume: Res<GameVolume>,
    mut global_volume: ResMut<GlobalVolume>,
    mut sinks: Query<(&PlaybackSettings, &mut AudioSink)>,
) {
    global_volume.volume = volume.gain();
    for (settings, mut sink) in &mut sinks {
        sink.set_volume(settings.volume * global_volume.volume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_switch_test() {
        let mut sound = SoundSwitch::default();
        assert!(sound.is_on());

        sound.toggle();
        assert!(!sound.is_on());

        sound.toggle();
        assert!(sound.is_on());
    }

    #[test]
    fn full_volume_changes_nothing_test() {
        assert_eq!(GameVolume::default().gain().to_linear(), 1.);
    }

    #[test]
    fn volume_goes_down_to_silence_test() {
        let mut volume = GameVolume::default();

        volume.set(0.5);
        assert!(volume.gain().to_linear() < 1.);
        volume.set(0.);
        assert_eq!(volume.gain().to_linear(), 0.);
    }

    #[test]
    fn volume_stays_in_its_range_test() {
        let mut volume = GameVolume::default();

        volume.set(1.4);
        assert_eq!(volume.level(), 1.);
        volume.set(-0.4);
        assert_eq!(volume.level(), 0.);
    }
}
