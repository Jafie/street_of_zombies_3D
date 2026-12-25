//! The cries of the player when they are hit, and of the zombies when they die. Then what is heard
//! while the player turns into a zombie.

use bevy::audio::Volume;
use bevy::prelude::*;
use rand::Rng;

use crate::combat::{Faction, Hit};
use crate::game::{despawn_on_restart, GameAssets, GameSet};
use crate::player::{Transformation, GROWL, SPASMS};
use crate::soundtrack::SoundSwitch;

/// Heard over the music, even with all its layers
const VOICE_VOLUME: Volume = Volume::Linear(0.3);
/// How much faster or slower, so higher or lower, a cry can be: the same one is never heard twice
const SPEED_VARIATION: f32 = 0.1;
/// What is heard while the player turns into a zombie: when, in seconds after their death, and how
/// fast it is played. Their heart slows down, and stops.
const TRANSFORMATION_SOUNDS: [(f32, Cry, f32); 8] = [
    (0.45, Cry::Heartbeat, 1.),
    (SPASMS[0], Cry::Crack, 1.),
    (1.15, Cry::Moan, 1.),
    (1.3, Cry::Heartbeat, 0.92),
    (SPASMS[1], Cry::Crack, 0.88),
    (2.3, Cry::Heartbeat, 0.8),
    (SPASMS[2], Cry::Crack, 1.12),
    (GROWL, Cry::Growl, 1.),
];

pub fn plugin(app: &mut App) {
    // In `Resolution`, because the dead are gone after it
    app.add_systems(
        Update,
        (
            (cry_on_hit_system, transformation_sounds_system).in_set(GameSet::Resolution),
            stop_cries_system
                .in_set(GameSet::Presentation)
                .run_if(resource_changed::<SoundSwitch>),
        ),
    );
}

/// What a character cries. Also marks the entity playing it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Cry {
    /// "Urrg"
    ZombieDeath,
    /// "Ah!"
    PlayerHit,
    /// The last beats of the heart of the player
    Heartbeat,
    /// Their bones, at each spasm
    Crack,
    /// Their voice, which becomes the one of a zombie
    Moan,
    /// "Rrraaah": they are one of them
    Growl,
}

impl Cry {
    /// `None` for a zombie that survives: it takes the hit in silence
    fn for_hit(target: Faction, is_fatal: bool) -> Option<Self> {
        match (target, is_fatal) {
            (Faction::Player, _) => Some(Cry::PlayerHit),
            (Faction::Ennemy, false) => None,
            (Faction::Ennemy, true) => Some(Cry::ZombieDeath),
        }
    }

    fn sound(self, assets: &GameAssets) -> &Handle<AudioSource> {
        match self {
            Cry::ZombieDeath => &assets.zombie_death_sound,
            Cry::PlayerHit => &assets.player_hit_sound,
            Cry::Heartbeat => &assets.heartbeat_sound,
            Cry::Crack => &assets.crack_sound,
            Cry::Moan => &assets.moan_sound,
            Cry::Growl => &assets.growl_sound,
        }
    }

    /// What plays it, once
    fn player(self, assets: &GameAssets, speed: f32) -> impl Bundle {
        (
            self,
            AudioPlayer(self.sound(assets).clone()),
            PlaybackSettings::DESPAWN
                .with_volume(VOICE_VOLUME)
                .with_speed(speed),
        )
    }
}

/// How fast a character `size` times larger than normal cries. As with real throats, a larger one
/// has a deeper voice: played slower, a cry is lower and longer.
fn voice_speed(size: f32) -> f32 {
    1. / size
}

/// Play the cries for the hits of this frame, unless the sound is off
fn cry_on_hit_system(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    targets: Query<(&Faction, &Transform)>,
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
        let Ok((faction, transform)) = targets.get(hit.target) else {
            continue;
        };
        if let Some(cry) = Cry::for_hit(*faction, hit.is_fatal) {
            let variation = rng.gen_range(1. - SPEED_VARIATION..=1. + SPEED_VARIATION);
            let speed = voice_speed(transform.scale.y) * variation;
            // Not attached to the target: the cry goes on when the target disappears
            commands.spawn(cry.player(&assets, speed));
        }
    }
}

/// Play the sounds of the transformation of the player, unless the sound is off. A new game cuts
/// them.
fn transformation_sounds_system(
    mut commands: Commands,
    transformation: Single<&Transformation>,
    assets: Res<GameAssets>,
    sound: Res<SoundSwitch>,
) {
    if !sound.is_on() {
        return;
    }

    for (secs, cry, speed) in TRANSFORMATION_SOUNDS {
        if transformation.has_just_reached(secs) {
            commands.spawn((cry.player(&assets, speed), despawn_on_restart()));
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
    fn zombie_only_cries_when_it_dies() {
        assert_eq!(Cry::for_hit(Faction::Ennemy, false), None);
        assert_eq!(Cry::for_hit(Faction::Ennemy, true), Some(Cry::ZombieDeath));
    }

    #[test]
    fn player_always_cries_the_same_way() {
        assert_eq!(Cry::for_hit(Faction::Player, false), Some(Cry::PlayerHit));
        assert_eq!(Cry::for_hit(Faction::Player, true), Some(Cry::PlayerHit));
    }
}
