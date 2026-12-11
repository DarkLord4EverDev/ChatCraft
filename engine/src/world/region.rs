//! Region coordinate mapping.
//!
//! A region groups a square of chunks for locality and future persistence.
//! This grouping is an engine convention, not a binary storage-format promise.

use super::coordinates::ChunkCoord;

/// Number of chunks along one edge of a region.
pub const REGION_SIZE_CHUNKS: i64 = 32;

/// A region position in the world grid.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RegionCoord {
    pub x: i64,
    pub y: i64,
}

impl RegionCoord {
    #[must_use]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// Returns the chunk at a region-local position.
    #[must_use]
    pub fn chunk_at(self, local: LocalChunkCoord) -> Option<ChunkCoord> {
        let x = self.x.checked_mul(REGION_SIZE_CHUNKS)?;
        let y = self.y.checked_mul(REGION_SIZE_CHUNKS)?;
        Some(ChunkCoord::new(
            x.checked_add(i64::from(local.x))?,
            y.checked_add(i64::from(local.y))?,
        ))
    }

    /// Returns the world-tile origin of this region.
    #[must_use]
    pub fn tile_origin(self) -> Option<(i64, i64)> {
        let chunks_per_region = REGION_SIZE_CHUNKS;
        let tiles_per_region = chunks_per_region.checked_mul(super::coordinates::CHUNK_SIZE)?;
        Some((
            self.x.checked_mul(tiles_per_region)?,
            self.y.checked_mul(tiles_per_region)?,
        ))
    }
}

/// A chunk position relative to the north-west corner of a region.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct LocalChunkCoord {
    x: u8,
    y: u8,
}

impl LocalChunkCoord {
    #[must_use]
    pub const fn new(x: u8, y: u8) -> Self {
        assert!(i64::from(x) < REGION_SIZE_CHUNKS);
        assert!(i64::from(y) < REGION_SIZE_CHUNKS);
        Self { x, y }
    }

    #[must_use]
    pub const fn x(self) -> u8 {
        self.x
    }

    #[must_use]
    pub const fn y(self) -> u8 {
        self.y
    }

    /// Returns the row-major chunk slot within a region.
    #[must_use]
    pub const fn index(self) -> usize {
        self.y as usize * REGION_SIZE_CHUNKS as usize + self.x as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_positive_chunk_coordinates() {
        assert_eq!(
            ChunkCoord::new(65, 33).to_region(),
            (RegionCoord::new(2, 1), LocalChunkCoord::new(1, 1))
        );
    }

    #[test]
    fn maps_negative_chunk_coordinates_with_euclidean_division() {
        assert_eq!(
            ChunkCoord::new(-1, -33).to_region(),
            (RegionCoord::new(-1, -2), LocalChunkCoord::new(31, 31))
        );
    }

    #[test]
    fn region_local_coordinates_round_trip() {
        let region = RegionCoord::new(-4, 7);
        let local = LocalChunkCoord::new(31, 12);
        let chunk = region.chunk_at(local).unwrap();

        assert_eq!(chunk.to_region(), (region, local));
    }

    #[test]
    fn region_origin_is_checked() {
        assert_eq!(RegionCoord::new(0, 0).tile_origin(), Some((0, 0)));
        assert_eq!(RegionCoord::new(i64::MAX, 0).tile_origin(), None);
        assert_eq!(
            RegionCoord::new(-1, -1).tile_origin(),
            Some((-2048, -2048))
        );
    }

    #[test]
    fn local_chunk_index_is_row_major() {
        assert_eq!(LocalChunkCoord::new(3, 2).index(), 67);
    }
}
