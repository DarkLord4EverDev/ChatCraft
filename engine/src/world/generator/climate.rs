//! Deterministic climate fields derived from world coordinates and terrain.

use super::noise::{FastNoiseField, Noise2D, NoiseAlgorithm, NoiseConfig, NoiseConfigError};
use super::random::mix64;
use super::terrain::TerrainSample;
use crate::world::{TileCoord, WorldSeed};
use std::error::Error;
use std::fmt;

const TEMPERATURE_STREAM: u64 = 0x434C_494D_4154_4554;
const MOISTURE_STREAM: u64 = 0x434C_494D_4154_454D;

/// Configuration for the first-pass climate model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClimateConfig {
    /// Distance from the equator to the modeled pole, in tiles.
    /// Coordinates beyond this distance remain in the polar band.
    pub latitude_span: f64,
    /// Spatial frequency of temperature variation.
    pub temperature_frequency: f32,
    /// Spatial frequency of moisture variation.
    pub moisture_frequency: f32,
}

impl Default for ClimateConfig {
    fn default() -> Self {
        Self {
            latitude_span: 100_000.0,
            temperature_frequency: 0.000_35,
            moisture_frequency: 0.000_55,
        }
    }
}

/// Errors encountered while constructing climate fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClimateConfigError {
    InvalidLatitudeSpan,
    InvalidNoiseConfiguration(NoiseConfigError),
}

impl fmt::Display for ClimateConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLatitudeSpan => {
                formatter.write_str("latitude span must be finite and greater than zero")
            }
            Self::InvalidNoiseConfiguration(error) => error.fmt(formatter),
        }
    }
}

impl Error for ClimateConfigError {}

impl From<NoiseConfigError> for ClimateConfigError {
    fn from(error: NoiseConfigError) -> Self {
        Self::InvalidNoiseConfiguration(error)
    }
}

/// Continuous first-pass climate signals.
///
/// Temperature is normalized to [-1, 1] (cold to hot). Humidity is normalized
/// to [0, 1] (dry to wet). Humidity is a moisture proxy, not a physical
/// precipitation or water-budget simulation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClimateSample {
    pub temperature: f64,
    pub humidity: f64,
}

/// Generates deterministic climate fields independently of terrain generation.
pub struct ClimateGenerator {
    temperature: FastNoiseField,
    moisture: FastNoiseField,
    config: ClimateConfig,
}

impl ClimateGenerator {
    pub fn new(seed: WorldSeed, config: ClimateConfig) -> Result<Self, ClimateConfigError> {
        if !config.latitude_span.is_finite() || config.latitude_span <= 0.0 {
            return Err(ClimateConfigError::InvalidLatitudeSpan);
        }

        Ok(Self {
            temperature: FastNoiseField::new(NoiseConfig::new(
                climate_seed(seed, TEMPERATURE_STREAM),
                config.temperature_frequency,
                NoiseAlgorithm::OpenSimplex2,
            ))?,
            moisture: FastNoiseField::new(NoiseConfig::new(
                climate_seed(seed, MOISTURE_STREAM),
                config.moisture_frequency,
                NoiseAlgorithm::OpenSimplex2S,
            ))?,
            config,
        })
    }

    /// Samples climate at a tile, using the matching terrain sample for
    /// elevation cooling. The y-axis is the latitude axis in this initial model.
    #[must_use]
    pub fn sample(&self, coord: TileCoord, terrain: TerrainSample) -> ClimateSample {
        self.sample_at(coord.x as f64, coord.y as f64, terrain)
    }

    /// Samples climate at continuous world coordinates for map level-of-detail.
    #[must_use]
    pub fn sample_at(&self, x: f64, y: f64, terrain: TerrainSample) -> ClimateSample {
        let latitude = (y / self.config.latitude_span).clamp(-1.0, 1.0);
        let equatorial_temperature = 1.0 - latitude.abs() * 0.85;
        let temperature_variation = self.temperature.sample(x, y) * 0.18;
        let elevation_cooling = terrain.elevation.max(0.0) * 0.35;
        let temperature =
            (equatorial_temperature + temperature_variation - elevation_cooling).clamp(-1.0, 1.0);

        let moisture_noise = self.moisture.sample(x, y);
        let humidity = (0.5 + moisture_noise * 0.5).clamp(0.0, 1.0);

        ClimateSample {
            temperature,
            humidity,
        }
    }
}

fn climate_seed(seed: WorldSeed, stream_id: u64) -> i32 {
    mix64(seed.value() ^ mix64(stream_id)) as u32 as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terrain(elevation: f64) -> TerrainSample {
        TerrainSample {
            continentalness: 0.0,
            elevation,
        }
    }


    #[test]
    fn continuous_sampling_matches_integer_sampling_at_native_scale() {
        let generator =
            ClimateGenerator::new(WorldSeed::new(102), ClimateConfig::default()).unwrap();
        let coord = TileCoord::new(-1234, 5678);
        let sample = terrain(0.31);
        assert_eq!(
            generator.sample(coord, sample),
            generator.sample_at(coord.x as f64, coord.y as f64, sample)
        );
    }

    #[test]
    fn same_seed_and_inputs_reproduce_climate() {
        let seed = WorldSeed::new(42);
        let first = ClimateGenerator::new(seed, ClimateConfig::default()).unwrap();
        let second = ClimateGenerator::new(seed, ClimateConfig::default()).unwrap();
        let coord = TileCoord::new(12_345, -6_789);

        assert_eq!(
            first.sample(coord, terrain(0.2)),
            second.sample(coord, terrain(0.2))
        );
    }

    #[test]
    fn climate_streams_change_with_world_seed() {
        let first = ClimateGenerator::new(WorldSeed::new(1), ClimateConfig::default()).unwrap();
        let second = ClimateGenerator::new(WorldSeed::new(2), ClimateConfig::default()).unwrap();
        let coord = TileCoord::new(1_234, 5_678);

        assert_ne!(
            first.sample(coord, terrain(0.0)),
            second.sample(coord, terrain(0.0))
        );
    }

    #[test]
    fn latitude_cools_toward_both_poles() {
        let generator = ClimateGenerator::new(WorldSeed::new(7), ClimateConfig::default()).unwrap();
        let equator = generator.sample(TileCoord::new(0, 0), terrain(0.0));
        let north = generator.sample(TileCoord::new(0, 100_000), terrain(0.0));
        let south = generator.sample(TileCoord::new(0, -100_000), terrain(0.0));

        assert!(equator.temperature > north.temperature);
        assert!(equator.temperature > south.temperature);
    }

    #[test]
    fn higher_land_is_cooler() {
        let generator = ClimateGenerator::new(WorldSeed::new(7), ClimateConfig::default()).unwrap();
        let coord = TileCoord::new(2_000, 3_000);
        let low = generator.sample(coord, terrain(0.0));
        let high = generator.sample(coord, terrain(1.0));

        assert!(high.temperature < low.temperature);
        assert_eq!(high.humidity, low.humidity);
    }

    #[test]
    fn climate_values_stay_in_documented_ranges() {
        let generator =
            ClimateGenerator::new(WorldSeed::new(99), ClimateConfig::default()).unwrap();

        for y in [-200_000, -100_000, -1, 0, 1, 100_000, 200_000] {
            for x in [-10_000, 0, 10_000] {
                let sample = generator.sample(TileCoord::new(x, y), terrain(0.8));
                assert!((-1.0..=1.0).contains(&sample.temperature));
                assert!((0.0..=1.0).contains(&sample.humidity));
            }
        }
    }

    #[test]
    fn rejects_invalid_latitude_span() {
        for latitude_span in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let config = ClimateConfig {
                latitude_span,
                ..ClimateConfig::default()
            };
            assert_eq!(
                ClimateGenerator::new(WorldSeed::new(1), config).err(),
                Some(ClimateConfigError::InvalidLatitudeSpan)
            );
        }
    }
}
