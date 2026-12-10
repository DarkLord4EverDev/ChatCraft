//! Integer world coordinates and their chunk-local representation.

/// Number of tiles along one edge of a chunk.
///
/// This is an initial engine convention, not a storage-format commitment.
pub const CHUNK_SIZE: i64 = 64;

/// A tile position in the infinite, two-dimensional world grid.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TileCoord {
    pub x: i64,
    pub y: i64,
}

impl TileCoord {
    #[must_use]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// Returns the containing chunk and the tile's position within that chunk.
    ///
    /// Euclidean division is intentional: it gives consistent chunk mapping
    /// for negative coordinates as well as positive coordinates.
    #[must_use]
    pub fn to_chunk(self) -> (ChunkCoord, LocalTileCoord) {
        let chunk_x = self.x.div_euclid(CHUNK_SIZE);
        let chunk_y = self.y.div_euclid(CHUNK_SIZE);
        let local_x = self.x.rem_euclid(CHUNK_SIZE) as u8;
        let local_y = self.y.rem_euclid(CHUNK_SIZE) as u8;

        (
            ChunkCoord::new(chunk_x, chunk_y),
            LocalTileCoord::new(local_x, local_y),
        )
    }
}

/// A chunk position in the world grid.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ChunkCoord {
    pub x: i64,
    pub y: i64,
}

impl ChunkCoord {
    #[must_use]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// Returns the world coordinate of this chunk's north-west tile.
    ///
    /// Returns None if the chunk lies outside the representable tile grid.
    #[must_use]
    pub const fn origin(self) -> Option<TileCoord> {
        let Some(x) = self.x.checked_mul(CHUNK_SIZE) else {
            return None;
        };
        let Some(y) = self.y.checked_mul(CHUNK_SIZE) else {
            return None;
        };

        Some(TileCoord::new(x, y))
    }
}

/// A tile position relative to the north-west corner of a chunk.
///
/// The private fields ensure values are always inside the chunk.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct LocalTileCoord {
    x: u8,
    y: u8,
}

impl LocalTileCoord {
    #[must_use]
    pub const fn new(x: u8, y: u8) -> Self {
        assert!(x < CHUNK_SIZE as u8);
        assert!(y < CHUNK_SIZE as u8);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_positive_coordinates() {
        let (chunk, local) = TileCoord::new(130, 65).to_chunk();
        assert_eq!(chunk, ChunkCoord::new(2, 1));
        assert_eq!(local, LocalTileCoord::new(2, 1));
    }

    #[test]
    fn maps_negative_coordinates_with_euclidean_division() {
        let (chunk, local) = TileCoord::new(-1, -65).to_chunk();
        assert_eq!(chunk, ChunkCoord::new(-1, -2));
        assert_eq!(local, LocalTileCoord::new(63, 63));
    }

    #[test]
    fn maps_chunk_boundaries() {
        assert_eq!(
            TileCoord::new(64, 64).to_chunk(),
            (ChunkCoord::new(1, 1), LocalTileCoord::new(0, 0))
        );
        assert_eq!(
            TileCoord::new(-64, -64).to_chunk(),
            (ChunkCoord::new(-1, -1), LocalTileCoord::new(0, 0))
        );
    }

    #[test]
    fn chunk_origin_round_trips_to_local_zero() {
        let chunk = ChunkCoord::new(-3, 7);
        assert_eq!(
            chunk.origin().unwrap().to_chunk(),
            (chunk, LocalTileCoord::new(0, 0))
        );
    }

    #[test]
    fn chunk_origin_reports_overflow() {
        assert_eq!(ChunkCoord::new(i64::MAX, 0).origin(), None);
    }
}
