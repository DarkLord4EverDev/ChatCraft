//! Stable world identity primitives.

/// The user-provided seed from which deterministic world generation begins.
///
/// A seed is an input, not a random-number generator. Individual generation
/// systems should derive independent, versioned streams from it so adding a
/// new feature does not silently reshuffle unrelated world content.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WorldSeed(u64);

impl WorldSeed {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_the_supplied_seed() {
        let seed = WorldSeed::new(0x00C0_FFEE);
        assert_eq!(seed.value(), 0x00C0_FFEE);
        assert_eq!(seed, WorldSeed::new(0x00C0_FFEE));
        assert_ne!(seed, WorldSeed::new(0xDEAD_BEEF));
    }
}
