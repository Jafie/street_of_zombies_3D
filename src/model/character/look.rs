//! What changes in the appearance of the player: their hair and their shirt.

use bevy::prelude::*;
use rand::Rng;

/// What makes the shirt of a zombie dirty
const DIRT: Color = Color::srgb(0.10, 0.08, 0.07);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HairColor {
    Blonde,
    Brown,
    Black,
    Red,
}

impl HairColor {
    const ALL: [HairColor; 4] = [
        HairColor::Blonde,
        HairColor::Brown,
        HairColor::Black,
        HairColor::Red,
    ];

    pub fn color(self) -> Color {
        match self {
            HairColor::Blonde => Color::srgb(0.98, 0.80, 0.12),
            HairColor::Brown => Color::srgb(0.36, 0.19, 0.08),
            // Darker than the road at night, to stand out against it
            HairColor::Black => Color::srgb(0.025, 0.025, 0.04),
            HairColor::Red => Color::srgb(0.74, 0.19, 0.05),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShirtColor {
    Black,
    White,
    Green,
    Red,
    Yellow,
}

impl ShirtColor {
    const ALL: [ShirtColor; 5] = [
        ShirtColor::Black,
        ShirtColor::White,
        ShirtColor::Green,
        ShirtColor::Red,
        ShirtColor::Yellow,
    ];

    pub fn color(self) -> Color {
        match self {
            ShirtColor::Black => Color::srgb(0.02, 0.02, 0.025),
            ShirtColor::White => Color::srgb(0.86, 0.86, 0.84),
            ShirtColor::Green => Color::srgb(0.05, 0.42, 0.14),
            ShirtColor::Red => Color::srgb(0.70, 0.05, 0.06),
            ShirtColor::Yellow => Color::srgb(0.90, 0.68, 0.06),
        }
    }

    /// The same shirt on a zombie: as if it came out of the ground
    pub fn dirty_color(self) -> Color {
        self.color().mix(&DIRT, 0.5)
    }
}

/// What changes in the appearance of the player from one game to the next
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerLook {
    pub hair: HairColor,
    pub shirt: ShirtColor,
}

impl PlayerLook {
    pub fn random(rng: &mut impl Rng) -> Self {
        loop {
            let look = PlayerLook {
                hair: HairColor::ALL[rng.gen_range(0..HairColor::ALL.len())],
                shirt: ShirtColor::ALL[rng.gen_range(0..ShirtColor::ALL.len())],
            };
            if look.is_easy_to_see() {
                return look;
            }
        }
    }

    /// Nobody would find a player all in black at night
    fn is_easy_to_see(self) -> bool {
        (self.hair, self.shirt) != (HairColor::Black, ShirtColor::Black)
    }

    /// Another random one, with neither the same hair nor the same shirt
    pub fn another(self, rng: &mut impl Rng) -> Self {
        loop {
            let look = PlayerLook::random(rng);
            if look.hair != self.hair && look.shirt != self.shirt {
                return look;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_always_changes_and_every_color_comes() {
        let mut rng = rand::thread_rng();
        let mut looks = vec![PlayerLook::random(&mut rng)];
        for _ in 0..500 {
            looks.push(looks[looks.len() - 1].another(&mut rng));
        }

        for pair in looks.windows(2) {
            assert_ne!(pair[0].hair, pair[1].hair);
            assert_ne!(pair[0].shirt, pair[1].shirt);
        }
        for hair in HairColor::ALL {
            for shirt in ShirtColor::ALL {
                let look = PlayerLook { hair, shirt };
                assert_eq!(looks.contains(&look), look.is_easy_to_see(), "{look:?}");
            }
        }
    }
}
