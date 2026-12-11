//! Small deterministic random streams with explicit domain separation.

use chatcraft_core::WorldSeed;

/// A deterministic SplitMix64 stream derived from a world seed and stream ID.
///
/// Use a stable, documented stream ID for each generation subsystem. This
/// prevents adding draws to one subsystem from changing another subsystem's
/// output. This generator is for procedural content, not cryptography.
#[derive(Clone, Debug)]
pub struct RandomStream {
    state: u64,
}

impl RandomStream {
    /// Creates an independent stream for the supplied subsystem identifier.
    #[must_use]
    pub const fn new(world_seed: WorldSeed, stream_id: u64) -> Self {
        Self {
            state: mix64(world_seed.value() ^ mix64(stream_id)),
        }
    }

    /// Returns the next pseudorandom 64-bit value.
    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.state)
    }

    /// Returns a uniformly distributed value in the half-open unit interval.
    #[must_use]
    pub fn unit_f64(&mut self) -> f64 {
        let mantissa = self.next_u64() >> 11;
        mantissa as f64 * (1.0 / ((1_u64 << 53) as f64))
    }

    /// Returns a value below upper_exclusive, or None for an empty range.
    ///
    /// Rejection sampling avoids the modulo bias of a direct remainder.
    #[must_use]
    pub fn below(&mut self, upper_exclusive: u64) -> Option<u64> {
        if upper_exclusive == 0 {
            return None;
        }

        let threshold = upper_exclusive.wrapping_neg() % upper_exclusive;
        loop {
            let value = self.next_u64();
            if value >= threshold {
                return Some(value % upper_exclusive);
            }
        }
    }
}

/// SplitMix64's finalizer, used to diffuse seed and stream-ID bits.
#[must_use]
pub const fn mix64(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_reproduce_the_same_sequence() {
        let seed = WorldSeed::new(42);
        let mut first = RandomStream::new(seed, 7);
        let mut second = RandomStream::new(seed, 7);

        for _ in 0..128 {
            assert_eq!(first.next_u64(), second.next_u64());
        }
    }

    #[test]
    fn stream_ids_are_independent() {
        let seed = WorldSeed::new(42);
        let mut first = RandomStream::new(seed, 1);
        let mut second = RandomStream::new(seed, 2);

        assert_ne!(first.next_u64(), second.next_u64());
    }

    #[test]
    fn unit_values_are_in_the_half_open_unit_interval() {
        let mut random = RandomStream::new(WorldSeed::new(123), 99);

        for _ in 0..1_000 {
            let value = random.unit_f64();
            assert!((0.0..1.0).contains(&value));
        }
    }

    #[test]
    fn bounded_values_respect_the_requested_range() {
        let mut random = RandomStream::new(WorldSeed::new(123), 5);

        assert_eq!(random.below(0), None);
        for _ in 0..1_000 {
            assert!(random.below(7).unwrap() < 7);
        }
    }
}
