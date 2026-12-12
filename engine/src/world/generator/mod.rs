//! Deterministic procedural world generation.
//!
//! Generation depends on explicit inputs and remains independent from
//! persistence, networking, rendering, and chat-platform concerns.

pub mod biome;
pub mod climate;
pub mod hydrology;
pub mod noise;
pub mod random;
pub mod terrain;
pub mod water;

pub use biome::{Biome, classify_biome};
pub use climate::{ClimateConfig, ClimateConfigError, ClimateGenerator, ClimateSample};
pub use hydrology::{DRAINAGE_ALGORITHM_VERSION, DrainageError, DrainageGrid};
pub use noise::{FastNoiseField, Noise2D, NoiseAlgorithm, NoiseConfig, NoiseConfigError};
pub use random::RandomStream;
pub use terrain::{GeneratedChunk, TerrainGenerationError, TerrainGenerator, TerrainSample};
pub use water::{
    HydrologyConfig, HydrologyError, HydrologyGrid, WATER_SYSTEM_VERSION, WaterFeature,
};
