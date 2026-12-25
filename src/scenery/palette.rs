//! The colors of the city. Every district picks its own here, so they all look like the same place
//! on the same night: muted colors for what is solid, and warm ones for whatever still shines.

/// What the surface of a shape is made of. The shader `city.wesl` draws the pattern of each one: the
/// numbers shall be the same there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// A plain color
    Plain = 0,
    Grass = 1,
    /// With cracks and puddles
    Asphalt = 2,
    /// Slabs side by side. The detail is the size of a slab.
    Paving = 3,
    /// Earth, sand or gravel
    Earth = 4,
    Water = 5,
    /// Worn paint on the road
    Marking = 6,
    /// Two shades of tiles. The detail is the size of a tile.
    Tiles = 7,
    /// Shines by itself. The detail is the brightness: it blooms above 1.
    Glow = 8,
    /// Shines on and off, like a warning light. The detail is the brightness.
    Blink = 9,
    /// Shines with failures, like an old neon light or embers. The detail is the brightness.
    Flicker = 10,
}

/// The color and the surface of a shape
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub surface: Surface,
    /// Depends on the surface
    pub detail: f32,
}

impl Paint {
    pub const fn matte(red: f32, green: f32, blue: f32) -> Self {
        Paint::with(Surface::Plain, 0.0, red, green, blue)
    }

    pub const fn with(surface: Surface, detail: f32, red: f32, green: f32, blue: f32) -> Self {
        Paint {
            red,
            green,
            blue,
            surface,
            detail,
        }
    }

    /// The same surface, darker below 1 and lighter above
    pub const fn shaded(self, factor: f32) -> Self {
        Paint {
            red: self.red * factor,
            green: self.green * factor,
            blue: self.blue * factor,
            ..self
        }
    }

    /// The same color, without the pattern of its surface
    pub const fn as_plain(self) -> Self {
        Paint {
            surface: Surface::Plain,
            ..self
        }
    }

    /// True when it shines by itself, whatever the light around
    pub const fn is_shining(self) -> bool {
        matches!(
            self.surface,
            Surface::Glow | Surface::Blink | Surface::Flicker
        )
    }
}

// The ground
pub const GRASS: Paint = Paint::with(Surface::Grass, 0.0, 0.27, 0.37, 0.17);
pub const DRY_GRASS: Paint = Paint::with(Surface::Grass, 0.0, 0.33, 0.34, 0.19);
pub const ASPHALT: Paint = Paint::with(Surface::Asphalt, 0.0, 0.20, 0.21, 0.27);
pub const SIDEWALK: Paint = Paint::with(Surface::Paving, 44.0, 0.47, 0.48, 0.55);
pub const TERRACE: Paint = Paint::with(Surface::Paving, 26.0, 0.52, 0.46, 0.42);
pub const CONCRETE_FLOOR: Paint = Paint::with(Surface::Paving, 130.0, 0.46, 0.46, 0.48);
pub const EARTH: Paint = Paint::with(Surface::Earth, 0.0, 0.38, 0.29, 0.21);
pub const GRAVEL: Paint = Paint::with(Surface::Earth, 0.0, 0.47, 0.43, 0.38);
pub const SAND: Paint = Paint::with(Surface::Earth, 0.0, 0.66, 0.56, 0.38);
pub const ASH: Paint = Paint::with(Surface::Earth, 0.0, 0.13, 0.12, 0.13);
pub const WATER: Paint = Paint::with(Surface::Water, 0.0, 0.07, 0.17, 0.24);
pub const WHITE_MARKING: Paint = Paint::with(Surface::Marking, 0.0, 0.78, 0.80, 0.84);
pub const YELLOW_MARKING: Paint = Paint::with(Surface::Marking, 0.0, 0.84, 0.61, 0.17);
pub const KITCHEN_TILES: Paint = Paint::with(Surface::Tiles, 24.0, 0.60, 0.55, 0.48);
pub const PARQUET: Paint = Paint::with(Surface::Tiles, 18.0, 0.42, 0.29, 0.19);

// Stone, metal and wood
pub const CONCRETE: Paint = Paint::matte(0.52, 0.52, 0.55);
pub const STONE: Paint = Paint::matte(0.36, 0.38, 0.44);
pub const BRICK: Paint = Paint::matte(0.46, 0.25, 0.20);
pub const PLASTER: Paint = Paint::matte(0.62, 0.57, 0.50);
pub const METAL: Paint = Paint::matte(0.16, 0.17, 0.20);
pub const STEEL: Paint = Paint::matte(0.42, 0.45, 0.50);
pub const RUST: Paint = Paint::matte(0.38, 0.20, 0.12);
pub const WOOD: Paint = Paint::matte(0.43, 0.29, 0.18);
pub const DARK_WOOD: Paint = Paint::matte(0.27, 0.18, 0.12);
pub const CHARRED: Paint = Paint::matte(0.075, 0.07, 0.075);
pub const RUBBER: Paint = Paint::matte(0.05, 0.05, 0.06);
pub const GLASS: Paint = Paint::matte(0.07, 0.10, 0.15);

// Plants
pub const LEAVES: Paint = Paint::matte(0.20, 0.36, 0.16);
pub const PINE: Paint = Paint::matte(0.11, 0.25, 0.16);
pub const HEDGE: Paint = Paint::matte(0.16, 0.30, 0.15);
pub const TUFT: Paint = Paint::matte(0.34, 0.50, 0.20);

// The strong colors, on small things only
pub const RED: Paint = Paint::matte(0.62, 0.12, 0.09);
pub const ORANGE: Paint = Paint::matte(0.86, 0.38, 0.09);
pub const YELLOW: Paint = Paint::matte(0.85, 0.60, 0.12);
pub const GREEN: Paint = Paint::matte(0.16, 0.42, 0.28);
pub const BLUE: Paint = Paint::matte(0.15, 0.29, 0.48);
pub const WHITE: Paint = Paint::matte(0.78, 0.78, 0.76);
pub const CREAM: Paint = Paint::matte(0.74, 0.66, 0.50);

// What still shines
pub const LAMP_LIGHT: Paint = Paint::with(Surface::Glow, 9.0, 1.0, 0.70, 0.36);
pub const WARM_WINDOW: Paint = Paint::with(Surface::Glow, 1.5, 1.0, 0.68, 0.32);
pub const COLD_SCREEN: Paint = Paint::with(Surface::Glow, 1.6, 0.36, 0.72, 1.0);
pub const PINK_NEON: Paint = Paint::with(Surface::Flicker, 6.0, 1.0, 0.22, 0.36);
pub const EMBERS: Paint = Paint::with(Surface::Flicker, 3.0, 1.0, 0.28, 0.06);
pub const HEADLIGHT: Paint = Paint::with(Surface::Glow, 4.0, 1.0, 0.90, 0.68);
pub const TAIL_LIGHT: Paint = Paint::with(Surface::Glow, 1.6, 1.0, 0.07, 0.05);
pub const WARNING_LIGHT: Paint = Paint::with(Surface::Blink, 7.0, 1.0, 0.45, 0.06);
