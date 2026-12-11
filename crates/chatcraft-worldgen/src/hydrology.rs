//! Grid-based drainage and flow accumulation.
//!
//! This module consumes an elevation grid rather than generating rivers from
//! random points. Callers should provide a sufficiently large, preferably
//! coarse world/region grid (with a halo where chunk seams matter).

use std::error::Error;
use std::fmt;

/// Errors returned while constructing a drainage grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrainageError {
    EmptyDimensions,
    DimensionOverflow,
    LengthMismatch { expected: usize, actual: usize },
    NonFiniteElevation { index: usize },
    AccumulationOverflow { index: usize },
}

impl fmt::Display for DrainageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDimensions => {
                formatter.write_str("drainage grid dimensions must be non-zero")
            }
            Self::DimensionOverflow => {
                formatter.write_str("drainage grid dimensions overflow usize")
            }
            Self::LengthMismatch { expected, actual } => {
                write!(
                    formatter,
                    "expected {expected} elevation samples, received {actual}"
                )
            }
            Self::NonFiniteElevation { index } => {
                write!(formatter, "elevation at grid index {index} is not finite")
            }
            Self::AccumulationOverflow { index } => {
                write!(
                    formatter,
                    "flow accumulation overflowed at grid index {index}"
                )
            }
        }
    }
}

impl Error for DrainageError {}

/// A deterministic D8 drainage solution for a rectangular elevation grid.
///
/// Each cell routes to at most one strictly lower neighbor. Flow accumulation
/// includes the cell itself and all upstream cells that drain into it. A cell
/// with no lower neighbor is a local sink or an outlet at the grid boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DrainageGrid {
    width: usize,
    height: usize,
    downstream: Vec<Option<usize>>,
    flow_accumulation: Vec<u64>,
}

impl DrainageGrid {
    /// Builds a drainage solution from row-major elevation samples.
    ///
    /// Equal-height neighbors do not connect, which prevents flat areas from
    /// creating cycles. Local pits remain sinks; depression filling and
    /// breaching are intentionally left to a later terrain/hydrology pass.
    pub fn new(width: usize, height: usize, elevations: &[f64]) -> Result<Self, DrainageError> {
        if width == 0 || height == 0 {
            return Err(DrainageError::EmptyDimensions);
        }

        let cell_count = width
            .checked_mul(height)
            .ok_or(DrainageError::DimensionOverflow)?;
        if elevations.len() != cell_count {
            return Err(DrainageError::LengthMismatch {
                expected: cell_count,
                actual: elevations.len(),
            });
        }

        for (index, elevation) in elevations.iter().enumerate() {
            if !elevation.is_finite() {
                return Err(DrainageError::NonFiniteElevation { index });
            }
        }

        let mut downstream = vec![None; cell_count];
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                let current = elevations[index];
                let mut best_slope = 0.0_f64;
                let mut best_target = None;

                let min_y = y.saturating_sub(1);
                let max_y = (y + 1).min(height - 1);
                let min_x = x.saturating_sub(1);
                let max_x = (x + 1).min(width - 1);

                for neighbor_y in min_y..=max_y {
                    for neighbor_x in min_x..=max_x {
                        if neighbor_x == x && neighbor_y == y {
                            continue;
                        }

                        let neighbor_index = neighbor_y * width + neighbor_x;
                        let drop = current - elevations[neighbor_index];
                        if drop <= 0.0 {
                            continue;
                        }

                        let diagonal = neighbor_x != x && neighbor_y != y;
                        let slope = if diagonal {
                            drop / std::f64::consts::SQRT_2
                        } else {
                            drop
                        };

                        // Stable iteration order breaks equal-slope ties.
                        if slope > best_slope {
                            best_slope = slope;
                            best_target = Some(neighbor_index);
                        }
                    }
                }

                downstream[index] = best_target;
            }
        }

        // Strictly downhill edges form a directed acyclic graph. Processing
        // cells from high to low ensures all upstream contributions arrive
        // before a cell forwards its accumulated flow.
        let mut order: Vec<usize> = (0..cell_count).collect();
        order.sort_by(|left, right| {
            elevations[*right]
                .total_cmp(&elevations[*left])
                .then_with(|| left.cmp(right))
        });

        let mut flow_accumulation = vec![1_u64; cell_count];
        for index in order {
            if let Some(target) = downstream[index] {
                flow_accumulation[target] = flow_accumulation[target]
                    .checked_add(flow_accumulation[index])
                    .ok_or(DrainageError::AccumulationOverflow { index: target })?;
            }
        }

        Ok(Self {
            width,
            height,
            downstream,
            flow_accumulation,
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

    /// Returns the downstream row-major index, or None for a sink/outlet.
    #[must_use]
    pub fn downstream(&self, index: usize) -> Option<usize> {
        self.downstream.get(index).copied().flatten()
    }

    /// Returns the accumulated upstream cell count, including this cell.
    #[must_use]
    pub fn flow_accumulation(&self, index: usize) -> Option<u64> {
        self.flow_accumulation.get(index).copied()
    }

    /// Returns a row-major river mask using an inclusive accumulation threshold.
    ///
    /// A threshold of 1 marks every cell; practical river thresholds should be
    /// chosen from the scale and resolution of the supplied elevation grid.
    #[must_use]
    pub fn river_mask(&self, minimum_flow: u64) -> Vec<bool> {
        self.flow_accumulation
            .iter()
            .map(|&flow| flow >= minimum_flow)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downhill_chain_accumulates_upstream_cells() {
        let drainage = DrainageGrid::new(4, 1, &[4.0, 3.0, 2.0, 1.0]).unwrap();

        assert_eq!(drainage.flow_accumulation(0), Some(1));
        assert_eq!(drainage.flow_accumulation(1), Some(2));
        assert_eq!(drainage.flow_accumulation(2), Some(3));
        assert_eq!(drainage.flow_accumulation(3), Some(4));
        assert_eq!(drainage.downstream(0), Some(1));
        assert_eq!(drainage.downstream(3), None);
    }

    #[test]
    fn bowl_collects_flow_from_all_surrounding_cells() {
        let elevations = [3.0, 3.0, 3.0, 3.0, 0.0, 3.0, 3.0, 3.0, 3.0];
        let drainage = DrainageGrid::new(3, 3, &elevations).unwrap();

        assert_eq!(drainage.flow_accumulation(4), Some(9));
        assert_eq!(drainage.downstream(4), None);
    }

    #[test]
    fn flat_terrain_does_not_create_cycles() {
        let drainage = DrainageGrid::new(3, 2, &[1.0; 6]).unwrap();

        for index in 0..6 {
            assert_eq!(drainage.downstream(index), None);
            assert_eq!(drainage.flow_accumulation(index), Some(1));
        }
    }

    #[test]
    fn equal_height_neighbors_do_not_receive_flow() {
        let drainage = DrainageGrid::new(2, 1, &[2.0, 2.0]).unwrap();

        assert_eq!(drainage.downstream(0), None);
        assert_eq!(drainage.downstream(1), None);
    }

    #[test]
    fn river_mask_uses_an_inclusive_threshold() {
        let drainage = DrainageGrid::new(4, 1, &[4.0, 3.0, 2.0, 1.0]).unwrap();

        assert_eq!(drainage.river_mask(3), vec![false, false, true, true]);
    }

    #[test]
    fn rejects_invalid_dimensions_and_sample_counts() {
        assert_eq!(
            DrainageGrid::new(0, 1, &[]).unwrap_err(),
            DrainageError::EmptyDimensions
        );
        assert_eq!(
            DrainageGrid::new(2, 2, &[1.0, 2.0, 3.0]).unwrap_err(),
            DrainageError::LengthMismatch {
                expected: 4,
                actual: 3
            }
        );
    }

    #[test]
    fn rejects_non_finite_elevations() {
        assert_eq!(
            DrainageGrid::new(2, 1, &[1.0, f64::NAN]).unwrap_err(),
            DrainageError::NonFiniteElevation { index: 1 }
        );
    }

    #[test]
    fn handles_single_cell_grid() {
        let drainage = DrainageGrid::new(1, 1, &[42.0]).unwrap();

        assert_eq!(drainage.downstream(0), None);
        assert_eq!(drainage.flow_accumulation(0), Some(1));
        assert_eq!(drainage.river_mask(2), vec![false]);
    }
}
