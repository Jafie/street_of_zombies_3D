//! A short flash of the model of anything hit, so every hit is felt.

use bevy::prelude::*;

use crate::combat::Hit;
use crate::game::GameSet;
use crate::model::{FlashingPart, ModelAssets};

/// How long a hit lights the model up
const FLASH_DURATION_SECS: f32 = 0.1;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            start_hit_flash_system.in_set(GameSet::Resolution),
            update_hit_flash_system.in_set(GameSet::Presentation),
        ),
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlashColor {
    Red,
    White,
}

/// Lights up the model of an entity for a moment after it takes a hit
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct HitFlash {
    color: FlashColor,
    remaining_secs: f32,
}

impl HitFlash {
    /// Turns the model bright red
    pub const RED: HitFlash = HitFlash::new(FlashColor::Red);
    /// Turns the model white
    pub const WHITE: HitFlash = HitFlash::new(FlashColor::White);

    const fn new(color: FlashColor) -> Self {
        HitFlash {
            color,
            remaining_secs: 0.,
        }
    }

    /// Flash for the full duration, even when already flashing
    fn start(&mut self) {
        self.remaining_secs = FLASH_DURATION_SECS;
    }

    /// Let time pass
    fn update(&mut self, delta_secs: f32) {
        self.remaining_secs = (self.remaining_secs - delta_secs).max(0.);
    }

    /// The color the model shall take, or `None` when it is not flashing
    fn active_color(&self) -> Option<FlashColor> {
        (self.remaining_secs > 0.).then_some(self.color)
    }
}

/// Start the flash of every entity hit this frame
fn start_hit_flash_system(mut hits: MessageReader<Hit>, mut flashes: Query<&mut HitFlash>) {
    for hit in hits.read() {
        if let Ok(mut flash) = flashes.get_mut(hit.target) {
            flash.start();
        }
    }
}

/// Count the flashes down, and swap the materials of the models when a flash starts or ends.
///
/// The materials are swapped rather than edited, because all the zombies share them.
fn update_hit_flash_system(
    time: Res<Time>,
    models: Res<ModelAssets>,
    mut flashes: Query<(Entity, &mut HitFlash)>,
    children: Query<&Children>,
    mut parts: Query<(&FlashingPart, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (entity, mut flash) in flashes.iter_mut() {
        if flash.active_color().is_none() {
            continue;
        }
        flash.update(time.delta_secs());

        let flash_material = flash.active_color().map(|color| match color {
            FlashColor::Red => &models.red_flash,
            FlashColor::White => &models.white_flash,
        });
        for descendant in children.iter_descendants(entity) {
            if let Ok((part, mut material)) = parts.get_mut(descendant) {
                let new_material = flash_material.unwrap_or(&part.material);
                if material.0 != *new_material {
                    material.0 = new_material.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn no_flash_before_any_hit() {
        assert_eq!(HitFlash::RED.active_color(), None);
    }

    #[test]
    fn flash_color_after_a_hit() {
        let mut flash = HitFlash::RED;
        flash.start();

        assert_eq!(flash.active_color(), Some(FlashColor::Red));
    }

    #[test]
    fn flash_still_on_before_its_duration() {
        let mut flash = HitFlash::WHITE;
        flash.start();
        flash.update(FLASH_DURATION_SECS - 0.01);

        assert_eq!(flash.active_color(), Some(FlashColor::White));
    }

    #[test]
    fn flash_ends_after_its_duration() {
        let mut flash = HitFlash::WHITE;
        flash.start();
        flash.update(FLASH_DURATION_SECS);

        assert_eq!(flash.active_color(), None);
    }

    #[test]
    fn new_hit_restarts_the_flash() {
        let mut flash = HitFlash::RED;
        flash.start();
        flash.update(FLASH_DURATION_SECS - 0.01);
        flash.start();
        flash.update(FLASH_DURATION_SECS - 0.01);

        assert_eq!(flash.active_color(), Some(FlashColor::Red));
    }

    #[test]
    fn time_without_hit_does_not_shorten_the_next_flash() {
        let mut flash = HitFlash::RED;
        flash.update(5.);
        flash.start();
        flash.update(FLASH_DURATION_SECS - 0.01);

        assert_eq!(flash.active_color(), Some(FlashColor::Red));
    }

    #[test]
    fn flash_lights_the_model_up_then_restores_its_material() {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<ModelAssets>();
        let red = world.resource::<ModelAssets>().red_flash.clone();
        let normal = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());

        let mut flash = HitFlash::RED;
        flash.start();
        let character = world.spawn(flash).id();
        let part = world
            .spawn((
                ChildOf(character),
                FlashingPart {
                    material: normal.clone(),
                },
                MeshMaterial3d(normal.clone()),
            ))
            .id();
        let mut material_after = |elapsed_secs: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(elapsed_secs));
            world.run_system_once(update_hit_flash_system).unwrap();
            world
                .get::<MeshMaterial3d<StandardMaterial>>(part)
                .unwrap()
                .0
                .clone()
        };

        assert_eq!(material_after(FLASH_DURATION_SECS / 2.), red);
        assert_eq!(material_after(FLASH_DURATION_SECS), normal);
    }
}
