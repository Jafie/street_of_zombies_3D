//! The cries of the characters when they are hit.

use bevy::audio::Volume;
use bevy::prelude::*;
use rand::Rng;

use crate::combat::{Faction, Hit};
use crate::game::{GameAssets, GameSet};
use crate::soundtrack::SoundSwitch;

/// Heard over the music, even with all its layers
const VOICE_VOLUME: Volume = Volume::Linear(0.3);
/// How much faster or slower, so higher or lower, a cry can be: the same one is never heard twice
const SPEED_VARIATION: f32 = 0.1;

pub fn plugin(app: &mut App) {
    // In `Resolution`, because the dead are gone after it
    app.add_systems(
        Update,
        (
            cry_on_hit_system.in_set(GameSet::Resolution),
            stop_cries_system
                .in_set(GameSet::Presentation)
                .run_if(resource_changed::<SoundSwitch>),
        ),
    );
}

/// What a character cries. Also marks the entity playing it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Cry {
    /// "Uh"
    ZombieHit,
    /// "Urrg"
    ZombieDeath,
    /// "Ah!"
    PlayerHit,
}

impl Cry {
    fn for_hit(target: Faction, is_fatal: bool) -> Self {
        match (target, is_fatal) {
            (Faction::Player, _) => Cry::PlayerHit,
            (Faction::Ennemy, false) => Cry::ZombieHit,
            (Faction::Ennemy, true) => Cry::ZombieDeath,
        }
    }

    fn sound(self, assets: &GameAssets) -> &Handle<AudioSource> {
        match self {
            Cry::ZombieHit => &assets.zombie_hit_sound,
            Cry::ZombieDeath => &assets.zombie_death_sound,
            Cry::PlayerHit => &assets.player_hit_sound,
        }
    }
}

/// Make every entity hit this frame cry, unless the sound is off
fn cry_on_hit_system(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    factions: Query<&Faction>,
    assets: Res<GameAssets>,
    sound: Res<SoundSwitch>,
) {
    if !sound.is_on() {
        // Or they would be heard late, once the sound is back on
        hits.clear();
        return;
    }
    let mut rng = rand::thread_rng();

    for hit in hits.read() {
        if let Ok(faction) = factions.get(hit.target) {
            let cry = Cry::for_hit(*faction, hit.is_fatal);
            let speed = rng.gen_range(1. - SPEED_VARIATION..=1. + SPEED_VARIATION);
            // Not attached to the target: the cry goes on when the target disappears
            commands.spawn((
                cry,
                AudioPlayer(cry.sound(&assets).clone()),
                PlaybackSettings::DESPAWN
                    .with_volume(VOICE_VOLUME)
                    .with_speed(speed),
            ));
        }
    }
}

/// Cut the cries being heard when the sound is turned off
fn stop_cries_system(
    mut commands: Commands,
    sound: Res<SoundSwitch>,
    cries: Query<Entity, With<Cry>>,
) {
    if !sound.is_on() {
        for cry in &cries {
            commands.entity(cry).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zombie_cry_depends_on_the_hit_being_fatal() {
        assert_eq!(Cry::for_hit(Faction::Ennemy, false), Cry::ZombieHit);
        assert_eq!(Cry::for_hit(Faction::Ennemy, true), Cry::ZombieDeath);
    }

    #[test]
    fn player_always_cries_the_same_way() {
        assert_eq!(Cry::for_hit(Faction::Player, false), Cry::PlayerHit);
        assert_eq!(Cry::for_hit(Faction::Player, true), Cry::PlayerHit);
    }
}
