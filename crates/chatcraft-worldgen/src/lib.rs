//! Deterministic procedural world generation.
//!
//! Generated values depend only on explicit inputs. Keep generation independent
//! from persistence, networking, rendering, and chat-platform concerns.

pub mod noise;
pub mod random;
pub mod terrain;

pub use noise::{FastNoiseField, Noise2D, NoiseAlgorithm, NoiseConfig, NoiseConfigError};
pub use random::RandomStream;
pub use terrain::{
    GeneratedChunk, TerrainGenerationError, TerrainGenerator, TerrainSample,
};
