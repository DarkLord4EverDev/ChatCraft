//! Noise algorithms behind a small engine-owned sampling interface.

use fastnoise_lite::{FastNoiseLite, NoiseType};
use std::error::Error;
use std::fmt;

/// Noise algorithm choices exposed by the world-generation layer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoiseAlgorithm {
    Perlin,
    OpenSimplex2,
    OpenSimplex2S,
    Value,
    Cellular,
}

/// Configuration shared by noise implementations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseConfig {
    pub seed: i32,
    pub frequency: f64,
    pub algorithm: NoiseAlgorithm,
}

impl NoiseConfig {
    #[must_use]
    pub const fn new(seed: i32, frequency: f64, algorithm: NoiseAlgorithm) -> Self {
        Self {
            seed,
            frequency,
            algorithm,
        }
    }
}

/// Errors returned when a noise field is configured incorrectly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoiseConfigError {
    InvalidFrequency,
}

impl fmt::Display for NoiseConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFrequency => {
                formatter.write_str("noise frequency must be finite and greater than zero")
            }
        }
    }
}

impl Error for NoiseConfigError {}

/// Samples a continuous two-dimensional scalar field.
///
/// Implementations should return finite values in or near the range [-1, 1].
pub trait Noise2D: Send + Sync {
    fn sample(&self, x: f64, y: f64) -> f64;
}

/// FastNoise Lite adapter. The rest of the engine depends on Noise2D,
/// not directly on the third-party crate.
pub struct FastNoiseField {
    inner: FastNoiseLite,
}

impl FastNoiseField {
    pub fn new(config: NoiseConfig) -> Result<Self, NoiseConfigError> {
        if !config.frequency.is_finite() || config.frequency <= 0.0 {
            return Err(NoiseConfigError::InvalidFrequency);
        }

        let mut inner = FastNoiseLite::with_seed(config.seed);
        inner.set_frequency(Some(config.frequency));
        inner.set_noise_type(Some(match config.algorithm {
            NoiseAlgorithm::Perlin => NoiseType::Perlin,
            NoiseAlgorithm::OpenSimplex2 => NoiseType::OpenSimplex2,
            NoiseAlgorithm::OpenSimplex2S => NoiseType::OpenSimplex2S,
            NoiseAlgorithm::Value => NoiseType::Value,
            NoiseAlgorithm::Cellular => NoiseType::Cellular,
        }));

        Ok(Self { inner })
    }
}

impl Noise2D for FastNoiseField {
    fn sample(&self, x: f64, y: f64) -> f64 {
        self.inner.get_noise_2d(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_finite_and_non_positive_frequencies() {
        for frequency in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                FastNoiseField::new(NoiseConfig::new(
                    1,
                    frequency,
                    NoiseAlgorithm::OpenSimplex2
                ))
                .err(),
                Some(NoiseConfigError::InvalidFrequency)
            );
        }
    }

    #[test]
    fn same_configuration_produces_same_samples() {
        let config = NoiseConfig::new(123, 0.01, NoiseAlgorithm::OpenSimplex2);
        let first = FastNoiseField::new(config).unwrap();
        let second = FastNoiseField::new(config).unwrap();

        assert_eq!(first.sample(12.5, -8.25), second.sample(12.5, -8.25));
    }

    #[test]
    fn supported_algorithms_produce_finite_samples() {
        for algorithm in [
            NoiseAlgorithm::Perlin,
            NoiseAlgorithm::OpenSimplex2,
            NoiseAlgorithm::OpenSimplex2S,
            NoiseAlgorithm::Value,
            NoiseAlgorithm::Cellular,
        ] {
            let field =
                FastNoiseField::new(NoiseConfig::new(7, 0.01, algorithm)).unwrap();
            assert!(field.sample(123.0, -456.0).is_finite());
        }
    }
}
