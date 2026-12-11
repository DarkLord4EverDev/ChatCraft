//! Initial biome classification from continuous terrain and climate signals.

use crate::climate::ClimateSample;
use crate::terrain::TerrainSample;

/// Broad biome categories used by the first terrain classification pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Biome {
    Ocean,
    Beach,
    Desert,
    Grassland,
    Forest,
    Taiga,
    Tundra,
    Swamp,
    Mountain,
}

/// Classifies a location using provisional normalized thresholds.
///
/// The elevation thresholds are intentionally centralized here. They are
/// placeholders for a later sea-level/coast model and should be calibrated
/// against generated world distributions before tile materials are assigned.
#[must_use]
pub fn classify_biome(terrain: TerrainSample, climate: ClimateSample) -> Biome {
    if terrain.elevation <= -0.18 {
        return Biome::Ocean;
    }

    if terrain.elevation <= -0.08 {
        return Biome::Beach;
    }

    if terrain.elevation >= 0.62 {
        return Biome::Mountain;
    }

    if climate.temperature < -0.58 {
        return Biome::Tundra;
    }

    if climate.temperature < -0.28 {
        return Biome::Taiga;
    }

    if terrain.elevation < 0.12 && climate.humidity >= 0.78 && climate.temperature > 0.0 {
        return Biome::Swamp;
    }

    if climate.temperature >= 0.48 && climate.humidity < 0.30 {
        return Biome::Desert;
    }

    if climate.humidity >= 0.58 {
        return Biome::Forest;
    }

    Biome::Grassland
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

    fn climate(temperature: f64, humidity: f64) -> ClimateSample {
        ClimateSample {
            temperature,
            humidity,
        }
    }

    #[test]
    fn water_and_coast_thresholds_take_precedence() {
        assert_eq!(
            classify_biome(terrain(-0.18), climate(0.8, 0.2)),
            Biome::Ocean
        );
        assert_eq!(
            classify_biome(terrain(-0.08), climate(0.8, 0.2)),
            Biome::Beach
        );
    }

    #[test]
    fn high_elevation_is_mountain() {
        assert_eq!(
            classify_biome(terrain(0.62), climate(0.8, 0.8)),
            Biome::Mountain
        );
    }

    #[test]
    fn climate_selects_cold_and_dry_biomes() {
        assert_eq!(
            classify_biome(terrain(0.2), climate(-0.7, 0.8)),
            Biome::Tundra
        );
        assert_eq!(
            classify_biome(terrain(0.2), climate(-0.4, 0.8)),
            Biome::Taiga
        );
        assert_eq!(
            classify_biome(terrain(0.2), climate(0.7, 0.1)),
            Biome::Desert
        );
    }

    #[test]
    fn moisture_and_warmth_select_wet_or_temperate_biomes() {
        assert_eq!(
            classify_biome(terrain(0.05), climate(0.3, 0.9)),
            Biome::Swamp
        );
        assert_eq!(
            classify_biome(terrain(0.2), climate(0.2, 0.7)),
            Biome::Forest
        );
        assert_eq!(
            classify_biome(terrain(0.2), climate(0.2, 0.3)),
            Biome::Grassland
        );
    }

    #[test]
    fn thresholds_are_stable_at_boundaries() {
        assert_eq!(
            classify_biome(terrain(-0.179_999), climate(0.0, 0.0)),
            Biome::Beach
        );
        assert_eq!(
            classify_biome(terrain(0.619_999), climate(0.0, 0.0)),
            Biome::Grassland
        );
        assert_eq!(
            classify_biome(terrain(0.62), climate(0.0, 0.0)),
            Biome::Mountain
        );
    }
}
