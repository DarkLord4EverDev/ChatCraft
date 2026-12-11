//! Deterministic procedural world generation.
//!
//! Generated values depend only on explicit inputs. Keep generation independent
//! from persistence, networking, rendering, and chat-platform concerns.

pub mod biome;
pub mod climate;
pub mod hydrology;
pub mod noise;
pub mod random;
pub mod terrain;

pub use biome::{Biome, classify_biome};
pub use climate::{ClimateConfig, ClimateConfigError, ClimateGenerator, ClimateSample};
pub use hydrology::{DrainageError, DrainageGrid};
pub use noise::{FastNoiseField, Noise2D, NoiseAlgorithm, NoiseConfig, NoiseConfigError};
pub use random::RandomStream;
pub use terrain::{GeneratedChunk, TerrainGenerationError, TerrainGenerator, TerrainSample};
