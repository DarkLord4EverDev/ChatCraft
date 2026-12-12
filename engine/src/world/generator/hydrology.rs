//! Depression-conditioned drainage and flow accumulation.
//!
//! Supports explicit outlet cells and a deterministic closed-basin fallback.
//! The solver is local to its input window, not a cross-region hydrology pipeline.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::error::Error;
use std::fmt;

/// Version of the deterministic priority-flood drainage algorithm.
pub const DRAINAGE_ALGORITHM_VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrainageError {
    EmptyDimensions,
    DimensionOverflow,
    LengthMismatch { expected: usize, actual: usize },
    OutletLengthMismatch { expected: usize, actual: usize },
    NonFiniteElevation { index: usize },
    NonFiniteContribution { index: usize },
    AccumulationOverflow { index: usize },
}

impl fmt::Display for DrainageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDimensions => formatter.write_str("drainage dimensions must be non-zero"),
            Self::DimensionOverflow => formatter.write_str("drainage dimensions overflow usize"),
            Self::LengthMismatch { expected, actual } => write!(
                formatter,
                "expected {expected} elevations, received {actual}"
            ),
            Self::OutletLengthMismatch { expected, actual } => write!(
                formatter,
                "expected {expected} outlet flags, received {actual}"
            ),
            Self::NonFiniteElevation { index } => {
                write!(formatter, "elevation at index {index} is not finite")
            }
            Self::NonFiniteContribution { index } => {
                write!(
                    formatter,
                    "flow contribution at index {index} is not finite"
                )
            }
            Self::AccumulationOverflow { index } => {
                write!(formatter, "flow accumulation overflowed at index {index}")
            }
        }
    }
}
impl Error for DrainageError {}

#[derive(Clone, Copy, Debug)]
struct FloodCell {
    elevation: f64,
    index: usize,
}

impl PartialEq for FloodCell {
    fn eq(&self, other: &Self) -> bool {
        self.elevation.total_cmp(&other.elevation) == Ordering::Equal && self.index == other.index
    }
}
impl Eq for FloodCell {}
impl PartialOrd for FloodCell {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for FloodCell {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .elevation
            .total_cmp(&self.elevation)
            .then_with(|| other.index.cmp(&self.index))
    }
}

/// A priority-flood drainage solution for a rectangular elevation window.
///
/// Interior cells route to a previously visited neighbor, producing an
/// acyclic drainage forest rooted at the supplied outlets or fallback sink.
/// Flow accumulation is local to this input window and excludes outside inflow.
#[derive(Clone, Debug, PartialEq)]
pub struct DrainageGrid {
    width: usize,
    height: usize,
    downstream: Vec<Option<usize>>,
    filled_elevation: Vec<f64>,
    depression_depth: Vec<f64>,
    flow_accumulation: Vec<u64>,
    visit_order: Vec<usize>,
}

impl DrainageGrid {
    /// Conditions depressions and builds deterministic downstream routing.
    ///
    /// All perimeter cells are outlets. Priority-flood ordering resolves flats
    /// without cycles and assigns each interior cell a stable downstream parent.
    pub fn new(width: usize, height: usize, elevations: &[f64]) -> Result<Self, DrainageError> {
        if width == 0 || height == 0 {
            return Err(DrainageError::EmptyDimensions);
        }
        let count = width
            .checked_mul(height)
            .ok_or(DrainageError::DimensionOverflow)?;
        let mut outlets = vec![false; count];
        for y in 0..height {
            for x in 0..width {
                if x == 0 || x + 1 == width || y == 0 || y + 1 == height {
                    outlets[y * width + x] = true;
                }
            }
        }
        Self::with_outlets(width, height, elevations, &outlets)
    }

    /// Builds drainage toward explicit outlet cells.
    ///
    /// Ocean cells can be supplied as outlets by the hydrology layer. If no
    /// outlet is supplied, the lowest cell becomes a deterministic inland
    /// terminal sink, allowing a closed regional basin.
    pub fn with_outlets(
        width: usize,
        height: usize,
        elevations: &[f64],
        outlets: &[bool],
    ) -> Result<Self, DrainageError> {
        if width == 0 || height == 0 {
            return Err(DrainageError::EmptyDimensions);
        }
        let count = width
            .checked_mul(height)
            .ok_or(DrainageError::DimensionOverflow)?;
        if elevations.len() != count {
            return Err(DrainageError::LengthMismatch {
                expected: count,
                actual: elevations.len(),
            });
        }
        if outlets.len() != count {
            return Err(DrainageError::OutletLengthMismatch {
                expected: count,
                actual: outlets.len(),
            });
        }
        for (index, elevation) in elevations.iter().enumerate() {
            if !elevation.is_finite() {
                return Err(DrainageError::NonFiniteElevation { index });
            }
        }

        let mut downstream = vec![None; count];
        let mut filled_elevation = vec![0.0; count];
        let mut visited = vec![false; count];
        let mut frontier = BinaryHeap::new();

        for (index, &is_outlet) in outlets.iter().enumerate() {
            if is_outlet {
                visited[index] = true;
                filled_elevation[index] = elevations[index];
                frontier.push(FloodCell {
                    elevation: elevations[index],
                    index,
                });
            }
        }
        if frontier.is_empty() {
            let root = (0..count)
                .min_by(|&left, &right| {
                    elevations[left]
                        .total_cmp(&elevations[right])
                        .then_with(|| left.cmp(&right))
                })
                .expect("non-empty dimensions guarantee at least one cell");
            visited[root] = true;
            filled_elevation[root] = elevations[root];
            frontier.push(FloodCell {
                elevation: elevations[root],
                index: root,
            });
        }

        // Parents are popped before children. Reversing this order forwards
        // all upstream contributions before processing each parent.
        let mut visit_order = Vec::with_capacity(count);
        while let Some(current) = frontier.pop() {
            visit_order.push(current.index);
            let x = current.index % width;
            let y = current.index / width;
            for ny in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    if nx == x && ny == y {
                        continue;
                    }
                    let next = ny * width + nx;
                    if visited[next] {
                        continue;
                    }
                    visited[next] = true;
                    downstream[next] = Some(current.index);
                    let spill = elevations[next].max(current.elevation);
                    filled_elevation[next] = spill;
                    frontier.push(FloodCell {
                        elevation: spill,
                        index: next,
                    });
                }
            }
        }

        let depression_depth = elevations
            .iter()
            .zip(&filled_elevation)
            .map(|(original, filled)| (filled - original).max(0.0))
            .collect();
        let mut flow_accumulation = vec![1_u64; count];
        for &index in visit_order.iter().rev() {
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
            filled_elevation,
            depression_depth,
            flow_accumulation,
            visit_order,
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

    /// Returns the downstream row-major index, or None for an outlet or terminal sink.
    #[must_use]
    pub fn downstream(&self, index: usize) -> Option<usize> {
        self.downstream.get(index).copied().flatten()
    }

    /// Returns the conditioned spill elevation for a cell.
    #[must_use]
    pub fn filled_elevation(&self, index: usize) -> Option<f64> {
        self.filled_elevation.get(index).copied()
    }

    /// Returns the minimum fill depth required to reach an outlet.
    #[must_use]
    pub fn depression_depth(&self, index: usize) -> Option<f64> {
        self.depression_depth.get(index).copied()
    }

    /// Returns upstream cell count, including this cell, within this window.
    #[must_use]
    pub fn flow_accumulation(&self, index: usize) -> Option<u64> {
        self.flow_accumulation.get(index).copied()
    }

    /// Accumulates per-cell contributions along the solved drainage graph.
    ///
    /// Contributions are propagated in the same reverse visit order used by
    /// cell-count accumulation, avoiding a second graph sort.
    pub fn accumulate_weighted(&self, contributions: &[f64]) -> Result<Vec<f64>, DrainageError> {
        if contributions.len() != self.downstream.len() {
            return Err(DrainageError::LengthMismatch {
                expected: self.downstream.len(),
                actual: contributions.len(),
            });
        }
        for (index, contribution) in contributions.iter().enumerate() {
            if !contribution.is_finite() {
                return Err(DrainageError::NonFiniteContribution { index });
            }
        }

        let mut accumulated = contributions.to_vec();
        for &index in self.visit_order.iter().rev() {
            if let Some(target) = self.downstream[index] {
                let total = accumulated[target] + accumulated[index];
                if !total.is_finite() {
                    return Err(DrainageError::AccumulationOverflow { index: target });
                }
                accumulated[target] = total;
            }
        }
        Ok(accumulated)
    }

    /// Returns a row-major drainage mask using an inclusive flow threshold.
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

    fn reaches_boundary(grid: &DrainageGrid, start: usize) -> bool {
        let mut current = start;
        for _ in 0..=grid.width() * grid.height() {
            let Some(next) = grid.downstream(current) else {
                let x = current % grid.width();
                let y = current / grid.width();
                return x == 0 || x + 1 == grid.width() || y == 0 || y + 1 == grid.height();
            };
            current = next;
        }
        false
    }

    #[test]
    fn depression_is_filled_to_its_boundary_spill() {
        let grid = DrainageGrid::new(3, 3, &[3.0, 3.0, 3.0, 3.0, 0.0, 3.0, 3.0, 3.0, 3.0]).unwrap();
        assert_eq!(grid.filled_elevation(4), Some(3.0));
        assert_eq!(grid.depression_depth(4), Some(3.0));
        assert!(reaches_boundary(&grid, 4));
    }

    #[test]
    fn flat_terrain_routes_without_cycles_or_depression_depth() {
        let grid = DrainageGrid::new(3, 3, &[1.0; 9]).unwrap();
        for index in 0..9 {
            assert_eq!(grid.depression_depth(index), Some(0.0));
            assert!(reaches_boundary(&grid, index));
        }
    }

    #[test]
    fn all_cells_reach_a_boundary_outlet_and_accumulation_is_nonzero() {
        let elevations = [
            9.0, 8.0, 7.0, 6.0, 5.0, 8.0, 7.0, 6.0, 5.0, 4.0, 7.0, 6.0, 5.0, 4.0, 3.0, 6.0, 5.0,
            4.0, 3.0, 2.0, 5.0, 4.0, 3.0, 2.0, 1.0,
        ];
        let grid = DrainageGrid::new(5, 5, &elevations).unwrap();
        for index in 0..25 {
            assert!(reaches_boundary(&grid, index));
            assert!(grid.flow_accumulation(index).unwrap() >= 1);
        }
        assert!(grid.flow_accumulation.iter().any(|&flow| flow > 1));
    }

    #[test]
    fn accumulation_and_river_mask_follow_conditioned_routes() {
        let grid = DrainageGrid::new(3, 3, &[3.0, 3.0, 3.0, 3.0, 0.0, 3.0, 3.0, 3.0, 3.0]).unwrap();
        assert_eq!(grid.flow_accumulation(4), Some(1));
        assert_eq!(grid.flow_accumulation.iter().sum::<u64>(), 10);
        assert!(grid.river_mask(2).iter().any(|marked| *marked));
        assert!(!grid.river_mask(10).iter().any(|marked| *marked));
    }

    #[test]
    fn one_cell_grid_is_a_boundary_outlet() {
        let grid = DrainageGrid::new(1, 1, &[42.0]).unwrap();
        assert_eq!(grid.downstream(0), None);
        assert_eq!(grid.depression_depth(0), Some(0.0));
        assert_eq!(grid.flow_accumulation(0), Some(1));
        assert_eq!(grid.river_mask(2), vec![false]);
    }

    #[test]
    fn explicit_interior_outlet_collects_the_whole_catchment() {
        let elevations = [1.0; 9];
        let mut outlets = [false; 9];
        outlets[4] = true;
        let grid = DrainageGrid::with_outlets(3, 3, &elevations, &outlets).unwrap();
        assert_eq!(grid.downstream(4), None);
        assert_eq!(grid.flow_accumulation(4), Some(9));
        for index in 0..9 {
            assert!(reaches_boundary_or_outlet(&grid, index, 4));
        }
    }

    #[test]
    fn weighted_contributions_follow_the_same_drainage_order() {
        let elevations = [1.0; 9];
        let mut outlets = [false; 9];
        outlets[4] = true;
        let grid = DrainageGrid::with_outlets(3, 3, &elevations, &outlets).unwrap();
        let accumulated = grid
            .accumulate_weighted(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0])
            .unwrap();
        assert_eq!(accumulated[4], 45.0);
        assert_eq!(accumulated.len(), 9);
    }

    #[test]
    fn weighted_accumulation_rejects_invalid_contributions() {
        let grid = DrainageGrid::new(2, 2, &[1.0; 4]).unwrap();
        assert_eq!(
            grid.accumulate_weighted(&[1.0, 2.0]),
            Err(DrainageError::LengthMismatch {
                expected: 4,
                actual: 2,
            })
        );
        assert_eq!(
            grid.accumulate_weighted(&[1.0, f64::NAN, 2.0, 3.0]),
            Err(DrainageError::NonFiniteContribution { index: 1 })
        );
    }

    #[test]
    fn no_explicit_outlets_create_a_deterministic_lowest_cell_sink() {
        let elevations = [9.0, 8.0, 7.0, 8.0, 6.0, 5.0, 7.0, 5.0, 0.0];
        let grid = DrainageGrid::with_outlets(3, 3, &elevations, &[false; 9]).unwrap();
        assert_eq!(grid.downstream(8), None);
        assert_eq!(grid.flow_accumulation(8), Some(9));
        for index in 0..9 {
            assert!(reaches_boundary_or_outlet(&grid, index, 8));
        }
    }

    fn reaches_boundary_or_outlet(grid: &DrainageGrid, start: usize, outlet: usize) -> bool {
        let mut current = start;
        for _ in 0..=grid.width() * grid.height() {
            if current == outlet {
                return true;
            }
            let Some(next) = grid.downstream(current) else {
                return false;
            };
            current = next;
        }
        false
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
    fn equal_inputs_produce_equal_drainage() {
        let elevations = [8.0, 7.0, 6.0, 7.0, 0.0, 7.0, 6.0, 7.0, 8.0];
        assert_eq!(
            DrainageGrid::new(3, 3, &elevations).unwrap(),
            DrainageGrid::new(3, 3, &elevations).unwrap()
        );
    }
}
