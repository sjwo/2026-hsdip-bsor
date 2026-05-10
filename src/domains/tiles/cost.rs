use strum::EnumString;

#[derive(EnumString, strum_macros::VariantNames)]
#[strum(serialize_all = "kebab-case", ascii_case_insensitive)]
pub enum Model {
    Unit,
    Heavy,
    Inverse,
    Sqrt,
    Reverse,
    ReverseInverse,
}

impl Model {
    pub fn cost(&self, tile: u8, n_tiles: usize) -> f32 {
        match self {
            Self::Unit => 1.0,
            Self::Heavy => tile as f32,
            Self::Inverse => 1.0 / (tile as f32),
            Self::Sqrt => (tile as f32).sqrt(),
            Self::Reverse => (n_tiles - tile as usize) as f32,
            Self::ReverseInverse => 1.0 / (n_tiles - tile as usize) as f32,
        }
    }
}
