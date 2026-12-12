//! Multi-scale terrain fields and chunk generation.

use super::noise::{FastNoiseField, Noise2D, NoiseAlgorithm, NoiseConfig, NoiseConfigError};
use super::random::mix64;
use crate::world::{CHUNK_SIZE, ChunkCoord, LocalTileCoord, TileCoord, WorldSeed};
use std::error::Error;
use std::fmt;

/// Stable identifiers for independent terrain-generation streams.
const CONTINENTALNESS_STREAM: u64 = 0x434F_4E54_494E_454E;
const DETAIL_STREAM: u64 = 0x5445_5252_4445_5441;
const RIDGE_STREAM: u64 = 0x5249_4447_4553_4947;
const EROSION_STREAM: u64 = 0x4552_4F53_494F_4E53;

/// Version of the deterministic terrain field generator.
pub const TERRAIN_GENERATOR_VERSION: u32 = 2;

/// Initial, continuous terrain signals. These are not biomes or tile IDs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainSample {
    /// Large-scale landmass signal in approximately [-1, 1].
    pub continentalness: f64,
    /// Combined large- and small-scale elevation signal in approximately [-1, 1].
    pub elevation: f64,
}

/// A generated chunk in row-major order (north to south, west to east).
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedChunk {
    coord: ChunkCoord,
    samples: Vec<TerrainSample>,
}

impl GeneratedChunk {
    #[must_use]
    pub const fn coord(&self) -> ChunkCoord {
        self.coord
    }

    #[must_use]
    pub fn samples(&self) -> &[TerrainSample] {
        &self.samples
    }

    /// Returns the sample at a chunk-local coordinate.
    #[must_use]
    pub fn get(&self, local: LocalTileCoord) -> &TerrainSample {
        let index = usize::from(local.y()) * CHUNK_SIZE as usize + usize::from(local.x());
        &self.samples[index]
    }
}

/// Errors encountered while generating a chunk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerrainGenerationError {
    InvalidNoiseConfiguration(NoiseConfigError),
    CoordinateOverflow(ChunkCoord),
}

impl fmt::Display for TerrainGenerationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNoiseConfiguration(error) => error.fmt(formatter),
            Self::CoordinateOverflow(coord) => write!(
                formatter,
                "chunk coordinate ({}, {}) exceeds the representable tile grid",
                coord.x, coord.y
            ),
        }
    }
}

impl Error for TerrainGenerationError {}

impl From<NoiseConfigError> for TerrainGenerationError {
    fn from(error: NoiseConfigError) -> Self {
        Self::InvalidNoiseConfiguration(error)
    }
}

/// Deterministic, multi-scale terrain field generator.
pub struct TerrainGenerator {
    continentalness: FastNoiseField,
    detail: FastNoiseField,
    ridges: FastNoiseField,
    erosion: FastNoiseField,
}

impl TerrainGenerator {
    pub fn new(seed: WorldSeed) -> Result<Self, TerrainGenerationError> {
        let continental_seed = noise_seed(seed, CONTINENTALNESS_STREAM);
        let detail_seed = noise_seed(seed, DETAIL_STREAM);
        let ridge_seed = noise_seed(seed, RIDGE_STREAM);
        let erosion_seed = noise_seed(seed, EROSION_STREAM);

        Ok(Self {
            continentalness: FastNoiseField::new(NoiseConfig::new(
                continental_seed,
                0.0008,
                NoiseAlgorithm::OpenSimplex2,
            ))?,
            detail: FastNoiseField::new(NoiseConfig::new(
                detail_seed,
                0.008,
                NoiseAlgorithm::OpenSimplex2S,
            ))?,
            ridges: FastNoiseField::new(NoiseConfig::new(
                ridge_seed,
                0.00125,
                NoiseAlgorithm::OpenSimplex2,
            ))?,
            erosion: FastNoiseField::new(NoiseConfig::new(
                erosion_seed,
                0.00038,
                NoiseAlgorithm::OpenSimplex2S,
            ))?,
        })
    }

    /// Samples terrain at an absolute tile coordinate.
    ///
    /// Coordinates are converted to f64 for noise sampling. At extremely large
    /// magnitudes (beyond exact f64 integer precision), adjacent tiles may map
    /// to the same floating-point position; the supported precision boundary
    /// must be considered when defining world-size limits.
    #[must_use]
    pub fn sample(&self, coord: TileCoord) -> TerrainSample {
        self.sample_at(coord.x as f64, coord.y as f64)
    }

    /// Samples the continuous terrain field at world-space coordinates.
    ///
    /// This is used by map level-of-detail rendering. At integer coordinates
    /// it is exactly equivalent to sample(TileCoord), while larger steps let
    /// a fixed-size image cover a wider world area without generating skipped
    /// tiles.
    #[must_use]
    pub fn sample_at(&self, x: f64, y: f64) -> TerrainSample {
        let continentalness = self.continentalness.sample(x, y);
        let detail = self.detail.sample(x, y);
        let ridge_noise = self.ridges.sample(x, y);
        let erosion = (self.erosion.sample(x, y) * 0.5 + 0.5).clamp(0.0, 1.0);

        // Keep mountain relief on land while allowing the continental field to
        // define the broad ocean/coast transition. Ridged noise creates long,
        // narrow highlands; erosion suppresses relief in worn-down regions.
        let land_weight = smoothstep(-0.22, 0.18, continentalness);
        let ridge_strength = 1.0 - ridge_noise.abs();
        let erosion_factor = 1.0 - erosion * 0.55;
        let mountain_relief = ((ridge_strength - 0.48).max(0.0)
            * 1.1
            * erosion_factor
            * land_weight);
        let elevation = (continentalness * 0.78 + detail * 0.18 + mountain_relief)
            .clamp(-1.0, 1.0);

        TerrainSample {
            continentalness,
            elevation,
        }
    }

    /// Generates a complete chunk in row-major order.
    pub fn generate_chunk(
        &self,
        coord: ChunkCoord,
    ) -> Result<GeneratedChunk, TerrainGenerationError> {
        let origin = coord
            .origin()
            .ok_or(TerrainGenerationError::CoordinateOverflow(coord))?;
        let mut samples = Vec::with_capacity((CHUNK_SIZE * CHUNK_SIZE) as usize);

        for y in 0..CHUNK_SIZE {
            let world_y = origin
                .y
                .checked_add(y)
                .ok_or(TerrainGenerationError::CoordinateOverflow(coord))?;
            for x in 0..CHUNK_SIZE {
                let world_x = origin
                    .x
                    .checked_add(x)
                    .ok_or(TerrainGenerationError::CoordinateOverflow(coord))?;
                samples.push(self.sample(TileCoord::new(world_x, world_y)));
            }
        }

        Ok(GeneratedChunk { coord, samples })
    }
}

fn smoothstep(edge0: f64, edge1: f64, value: f64) -> f64 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn noise_seed(seed: WorldSeed, stream_id: u64) -> i32 {
    mix64(seed.value() ^ mix64(stream_id)) as u32 as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_sampling_matches_integer_sampling_at_native_scale() {
        let generator = TerrainGenerator::new(WorldSeed::new(101)).unwrap();
        for (x, y) in [(-65, 12), (0, 0), (1234, -987)] {
            assert_eq!(
                generator.sample(TileCoord::new(x, y)),
                generator.sample_at(x as f64, y as f64)
            );
        }
    }

    #[test]
    fn shaped_terrain_is_finite_bounded_and_seed_deterministic() {
        let seed = WorldSeed::new(0xC0A5_7A1);
        let first = TerrainGenerator::new(seed).unwrap();
        let second = TerrainGenerator::new(seed).unwrap();
        for y in (-20_000..=20_000).step_by(1_000) {
            for x in (-20_000..=20_000).step_by(1_000) {
                let coord = TileCoord::new(x, y);
                let a = first.sample(coord);
                let b = second.sample(coord);
                assert!(a.elevation.is_finite());
                assert!((-1.0..=1.0).contains(&a.elevation));
                assert_eq!(a, b);
            }
        }
    }

    #[test]
    fn same_seed_and_coordinate_reproduce_terrain() {
        let seed = WorldSeed::new(0x1234_5678);
        let first = TerrainGenerator::new(seed).unwrap();
        let second = TerrainGenerator::new(seed).unwrap();

        assert_eq!(
            first.sample(TileCoord::new(12_345, -6_789)),
            second.sample(TileCoord::new(12_345, -6_789))
        );
    }

    #[test]
    fn different_seeds_change_the_terrain_field() {
        let first = TerrainGenerator::new(WorldSeed::new(1)).unwrap();
        let second = TerrainGenerator::new(WorldSeed::new(2)).unwrap();

        assert_ne!(
            first.sample(TileCoord::new(1_000, 2_000)),
            second.sample(TileCoord::new(1_000, 2_000))
        );
    }

    #[test]
    fn chunk_generation_matches_absolute_sampling() {
        let generator = TerrainGenerator::new(WorldSeed::new(99)).unwrap();
        let coord = ChunkCoord::new(-2, 3);
        let chunk = generator.generate_chunk(coord).unwrap();
        let origin = coord.origin().unwrap();

        assert_eq!(chunk.samples().len(), (CHUNK_SIZE * CHUNK_SIZE) as usize);
        assert_eq!(
            chunk.get(LocalTileCoord::new(17, 29)),
            &generator.sample(TileCoord::new(origin.x + 17, origin.y + 29))
        );
    }

    #[test]
    fn chunk_generation_rejects_coordinate_overflow() {
        let generator = TerrainGenerator::new(WorldSeed::new(99)).unwrap();
        let coord = ChunkCoord::new(i64::MAX / CHUNK_SIZE + 1, 0);

        assert_eq!(
            generator.generate_chunk(coord).unwrap_err(),
            TerrainGenerationError::CoordinateOverflow(coord)
        );
    }

    #[test]
    fn generation_is_consistent_across_negative_chunk_boundaries() {
        let generator = TerrainGenerator::new(WorldSeed::new(99)).unwrap();
        let left = generator.generate_chunk(ChunkCoord::new(-1, 0)).unwrap();
        let right = generator.generate_chunk(ChunkCoord::new(0, 0)).unwrap();

        assert_eq!(
            left.get(LocalTileCoord::new(63, 20)),
            &generator.sample(TileCoord::new(-1, 20))
        );
        assert_eq!(
            right.get(LocalTileCoord::new(0, 20)),
            &generator.sample(TileCoord::new(0, 20))
        );
    }
}
