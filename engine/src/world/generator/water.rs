//! Climate-aware runoff and inland water-feature classification.
//!
//! This is a deterministic regional hydrology layer over the drainage graph.
//! Humidity is used as a game-friendly water-availability proxy, not as a
//! simulated rainfall or atmospheric water budget.

use super::hydrology::{DrainageError, DrainageGrid};
use std::error::Error;
use std::fmt;

/// Version of the runoff and water-feature classification rules.
pub const WATER_SYSTEM_VERSION: u32 = 1;

/// Water-related feature assigned to a land sample.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WaterFeature {
    /// No visible hydrological feature.
    #[default]
    None,
    /// A channel with sufficient accumulated upstream runoff.
    River,
    /// A water-filled inland depression.
    Lake,
    /// Moist, low-energy land receiving sustained water flow.
    Wetland,
    /// A topographic depression without enough available water to form a lake.
    DryBasin,
}

/// Thresholds for converting drainage and climate into visible water features.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HydrologyConfig {
    /// Minimum accumulated runoff for a river channel.
    pub minimum_river_runoff: f64,
    /// Minimum humidity proxy for an inland sink to retain a lake.
    pub minimum_lake_water_availability: f64,
    /// Minimum accumulated runoff required to fill an inland sink.
    pub minimum_lake_runoff: f64,
    /// Minimum accumulated runoff for a wetland.
    pub minimum_wetland_runoff: f64,
    /// Minimum humidity proxy for wetland classification.
    pub minimum_wetland_humidity: f64,
    /// Minimum depression depth for lake classification.
    pub minimum_lake_depth: f64,
    /// Minimum depression depth for a dry-basin classification.
    pub minimum_dry_basin_depth: f64,
    /// Continentalness at or below which samples are treated as ocean.
    pub ocean_threshold: f64,
}

impl Default for HydrologyConfig {
    fn default() -> Self {
        Self {
            minimum_river_runoff: 18.0,
            minimum_lake_water_availability: 0.58,
            minimum_lake_runoff: 10.0,
            minimum_wetland_runoff: 6.0,
            minimum_wetland_humidity: 0.68,
            minimum_lake_depth: 0.018,
            minimum_dry_basin_depth: 0.04,
            ocean_threshold: -0.16,
        }
    }
}

/// Errors encountered while constructing a regional hydrology field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HydrologyError {
    InvalidConfiguration,
    LengthMismatch { expected: usize, actual: usize },
    NonFiniteInput { index: usize },
    Drainage(DrainageError),
}

impl fmt::Display for HydrologyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration => formatter.write_str("invalid hydrology thresholds"),
            Self::LengthMismatch { expected, actual } => {
                write!(
                    formatter,
                    "expected {expected} climate samples, received {actual}"
                )
            }
            Self::NonFiniteInput { index } => {
                write!(formatter, "hydrology input at index {index} is not finite")
            }
            Self::Drainage(error) => error.fmt(formatter),
        }
    }
}

impl Error for HydrologyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Drainage(error) => Some(error),
            _ => None,
        }
    }
}

impl From<DrainageError> for HydrologyError {
    fn from(error: DrainageError) -> Self {
        Self::Drainage(error)
    }
}

/// Deterministic runoff accumulation and regional water-feature classification.
#[derive(Clone, Debug, PartialEq)]
pub struct HydrologyGrid {
    width: usize,
    height: usize,
    runoff: Vec<f64>,
    accumulated_runoff: Vec<f64>,
    features: Vec<WaterFeature>,
}

impl HydrologyGrid {
    /// Builds a hydrology field from terrain, humidity and continentalness.
    ///
    /// Ocean samples are explicit outlets. If a region contains no ocean,
    /// its lowest cell becomes a terminal inland sink. This remains regional
    /// context rather than a globally connected river basin.
    pub fn new(
        width: usize,
        height: usize,
        elevations: &[f64],
        humidity: &[f64],
        continentalness: &[f64],
        config: HydrologyConfig,
    ) -> Result<Self, HydrologyError> {
        let count = width
            .checked_mul(height)
            .ok_or(HydrologyError::InvalidConfiguration)?;
        if humidity.len() != count {
            return Err(HydrologyError::LengthMismatch {
                expected: count,
                actual: humidity.len(),
            });
        }
        if continentalness.len() != count {
            return Err(HydrologyError::LengthMismatch {
                expected: count,
                actual: continentalness.len(),
            });
        }
        if !config.minimum_river_runoff.is_finite()
            || config.minimum_river_runoff <= 0.0
            || !config.minimum_lake_water_availability.is_finite()
            || !(0.0..=1.0).contains(&config.minimum_lake_water_availability)
            || !config.minimum_lake_runoff.is_finite()
            || config.minimum_lake_runoff <= 0.0
            || !config.minimum_wetland_runoff.is_finite()
            || config.minimum_wetland_runoff <= 0.0
            || !config.minimum_wetland_humidity.is_finite()
            || !(0.0..=1.0).contains(&config.minimum_wetland_humidity)
            || !config.minimum_lake_depth.is_finite()
            || config.minimum_lake_depth <= 0.0
            || !config.minimum_dry_basin_depth.is_finite()
            || config.minimum_dry_basin_depth <= 0.0
            || !config.ocean_threshold.is_finite()
        {
            return Err(HydrologyError::InvalidConfiguration);
        }
        for index in 0..count {
            if !humidity[index].is_finite() || !continentalness[index].is_finite() {
                return Err(HydrologyError::NonFiniteInput { index });
            }
        }

        let ocean_outlets: Vec<bool> = continentalness
            .iter()
            .map(|value| *value <= config.ocean_threshold)
            .collect();
        let drainage = DrainageGrid::with_outlets(width, height, elevations, &ocean_outlets)?;
        let mut runoff = Vec::with_capacity(count);
        for index in 0..count {
            if continentalness[index] <= config.ocean_threshold {
                runoff.push(0.0);
            } else {
                // Humidity supplies water availability. A modest floor allows
                // dry-region channels when they collect enough wet upstream area.
                runoff.push(humidity[index].clamp(0.0, 1.0) * 0.85 + 0.05);
            }
        }

        let mut accumulated_runoff = runoff.clone();
        // A downstream cell always has a strictly larger cell-count
        // accumulation than its upstream child, giving a deterministic
        // topological order without storing another graph representation.
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by_key(|&index| (drainage.flow_accumulation(index).unwrap_or(u64::MAX), index));
        for index in order {
            if let Some(target) = drainage.downstream(index) {
                accumulated_runoff[target] += accumulated_runoff[index];
            }
        }

        let mut features = vec![WaterFeature::None; count];
        for index in 0..count {
            if continentalness[index] <= config.ocean_threshold {
                continue;
            }
            let depression = drainage.depression_depth(index).unwrap_or(0.0);
            let flow = accumulated_runoff[index];
            let inland_sink = drainage.downstream(index).is_none();
            let wet_sink = inland_sink
                && flow >= config.minimum_lake_runoff
                && humidity[index] >= config.minimum_lake_water_availability;
            features[index] = if (depression >= config.minimum_lake_depth
                && humidity[index] >= config.minimum_lake_water_availability)
                || wet_sink
            {
                WaterFeature::Lake
            } else if flow >= config.minimum_river_runoff {
                WaterFeature::River
            } else if humidity[index] >= config.minimum_wetland_humidity
                && flow >= config.minimum_wetland_runoff
            {
                WaterFeature::Wetland
            } else if depression >= config.minimum_dry_basin_depth
                || (inland_sink && flow < config.minimum_lake_runoff)
            {
                WaterFeature::DryBasin
            } else {
                WaterFeature::None
            };
        }

        Ok(Self {
            width,
            height,
            runoff,
            accumulated_runoff,
            features,
        })
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }

    #[must_use]
    pub fn runoff(&self) -> &[f64] {
        &self.runoff
    }

    #[must_use]
    pub fn accumulated_runoff(&self) -> &[f64] {
        &self.accumulated_runoff
    }

    #[must_use]
    pub fn features(&self) -> &[WaterFeature] {
        &self.features
    }

    #[must_use]
    pub fn feature(&self, index: usize) -> Option<WaterFeature> {
        self.features.get(index).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wet_upstream_area_creates_deterministic_river_channels() {
        let mut elevations = [1.0; 25];
        elevations[0] = -1.0;
        let humidity = [0.9; 25];
        let mut land = [0.5; 25];
        land[0] = -0.8;
        let config = HydrologyConfig {
            minimum_river_runoff: 1.0,
            ..HydrologyConfig::default()
        };
        let first = HydrologyGrid::new(
            5,
            5,
            &elevations,
            &humidity,
            &land,
            config,
        )
        .unwrap();
        let second = HydrologyGrid::new(
            5,
            5,
            &elevations,
            &humidity,
            &land,
            config,
        )
        .unwrap();
        assert_eq!(first, second);
        assert!(first.features().contains(&WaterFeature::River));
        assert!(first.accumulated_runoff().iter().any(|flow| *flow > 1.0));
    }

    #[test]
    fn dry_and_wet_climates_produce_different_runoff() {
        let elevations = [1.0; 9];
        let land = [0.5; 9];
        let dry = HydrologyGrid::new(
            3,
            3,
            &elevations,
            &[0.0; 9],
            &land,
            HydrologyConfig::default(),
        )
        .unwrap();
        let wet = HydrologyGrid::new(
            3,
            3,
            &elevations,
            &[1.0; 9],
            &land,
            HydrologyConfig::default(),
        )
        .unwrap();
        assert!(wet.accumulated_runoff()[4] > dry.accumulated_runoff()[4]);
    }

    #[test]
    fn ocean_samples_do_not_become_inland_water_features() {
        let elevations = [0.0; 9];
        let humidity = [1.0; 9];
        let ocean = [-0.8; 9];
        let grid = HydrologyGrid::new(
            3,
            3,
            &elevations,
            &humidity,
            &ocean,
            HydrologyConfig::default(),
        )
        .unwrap();
        assert!(
            grid.features()
                .iter()
                .all(|feature| *feature == WaterFeature::None)
        );
        assert!(grid.runoff().iter().all(|runoff| *runoff == 0.0));
    }

    #[test]
    fn wet_depressions_become_lakes_and_dry_ones_remain_basins() {
        let mut elevations = vec![1.0; 81];
        for y in 1..8 {
            for x in 1..8 {
                elevations[y * 9 + x] = 0.5;
            }
        }
        elevations[4 * 9 + 4] = 0.0;
        let land = [0.5; 81];
        let wet = HydrologyGrid::new(
            9,
            9,
            &elevations,
            &[0.9; 81],
            &land,
            HydrologyConfig::default(),
        )
        .unwrap();
        let dry = HydrologyGrid::new(
            9,
            9,
            &elevations,
            &[0.0; 81],
            &land,
            HydrologyConfig::default(),
        )
        .unwrap();
        assert!(wet.features().contains(&WaterFeature::Lake));
        assert!(dry.features().contains(&WaterFeature::DryBasin));
    }

    #[test]
    fn humid_lowlands_with_sustained_flow_can_become_wetlands() {
        let elevations = [1.0; 25];
        let humidity = [0.9; 25];
        let land = [0.5; 25];
        let config = HydrologyConfig {
            minimum_river_runoff: 100.0,
            minimum_wetland_runoff: 0.5,
            ..HydrologyConfig::default()
        };
        let grid = HydrologyGrid::new(
            5,
            5,
            &elevations,
            &humidity,
            &land,
            config,
        )
        .unwrap();
        assert!(grid.features().contains(&WaterFeature::Wetland));
    }

    #[test]
    fn rejects_non_finite_climate_inputs() {
        let error = HydrologyGrid::new(
            1,
            1,
            &[0.0],
            &[f64::NAN],
            &[0.5],
            HydrologyConfig::default(),
        )
        .unwrap_err();
        assert_eq!(error, HydrologyError::NonFiniteInput { index: 0 });
    }
}
