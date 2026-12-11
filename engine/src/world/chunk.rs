//! Compact chunk tile data and sparse player modifications.
//!
//! Base tile IDs use palette compression when it saves space, otherwise they
//! are stored directly. Player edits remain separate sparse overrides.

use super::coordinates::{CHUNK_SIZE, ChunkCoord, LocalTileCoord};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

const CHUNK_TILE_COUNT: usize = (CHUNK_SIZE * CHUNK_SIZE) as usize;

/// Stable, engine-level identifier for a tile kind.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TileId(u16);

impl TileId {
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }
}

/// Encoding selected for a chunk's base tile data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TileStorageKind {
    /// Palette plus packed palette indices.
    Paletted,
    /// Raw 16-bit tile IDs, used when palette encoding would cost more.
    Direct,
}

/// A player-authored change to one tile in a chunk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TileOverride {
    index: u16,
    tile: TileId,
}

impl TileOverride {
    #[must_use]
    pub const fn index(self) -> u16 {
        self.index
    }

    #[must_use]
    pub const fn tile(self) -> TileId {
        self.tile
    }
}

/// Errors returned when constructing compact chunk data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChunkError {
    TileCountMismatch { expected: usize, actual: usize },
}

impl fmt::Display for ChunkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TileCountMismatch { expected, actual } => {
                write!(formatter, "expected {expected} tiles, received {actual}")
            }
        }
    }
}

impl Error for ChunkError {}

#[derive(Clone, Debug, Eq, PartialEq)]
enum BaseTiles {
    Paletted {
        palette: Vec<TileId>,
        bits_per_index: u8,
        packed_indices: Vec<u64>,
    },
    Direct(Vec<TileId>),
}

/// A chunk's base tile data and sparse modifications.
///
/// Base tile data is immutable after construction. Mutations are represented
/// by a sorted override list; setting a tile back to its base value removes
/// the override.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chunk {
    coord: ChunkCoord,
    base_tiles: BaseTiles,
    overrides: Vec<TileOverride>,
}

impl Chunk {
    /// Builds a chunk from exactly 64×64 row-major base tile IDs.
    pub fn from_tiles(coord: ChunkCoord, tiles: &[TileId]) -> Result<Self, ChunkError> {
        if tiles.len() != CHUNK_TILE_COUNT {
            return Err(ChunkError::TileCountMismatch {
                expected: CHUNK_TILE_COUNT,
                actual: tiles.len(),
            });
        }

        let mut palette = Vec::new();
        let mut palette_lookup = BTreeMap::new();
        let mut indices = Vec::with_capacity(CHUNK_TILE_COUNT);

        for &tile in tiles {
            let palette_index = if let Some(&index) = palette_lookup.get(&tile) {
                index
            } else {
                let index = u16::try_from(palette.len())
                    .expect("a chunk cannot contain more unique tile IDs than tiles");
                palette.push(tile);
                palette_lookup.insert(tile, index);
                index
            };
            indices.push(palette_index);
        }

        let bits_per_index = bits_required(palette.len());
        let packed_words = packed_word_count(bits_per_index);
        let palette_bytes = palette.len() * std::mem::size_of::<TileId>();
        let packed_bytes = packed_words * std::mem::size_of::<u64>();
        let direct_bytes = std::mem::size_of_val(tiles);

        let base_tiles = if palette_bytes + packed_bytes < direct_bytes {
            let mut packed_indices = vec![0; packed_words];
            for (index, palette_index) in indices.into_iter().enumerate() {
                write_packed_index(
                    &mut packed_indices,
                    index,
                    bits_per_index,
                    u64::from(palette_index),
                );
            }

            BaseTiles::Paletted {
                palette,
                bits_per_index,
                packed_indices,
            }
        } else {
            BaseTiles::Direct(tiles.to_vec())
        };

        Ok(Self {
            coord,
            base_tiles,
            overrides: Vec::new(),
        })
    }

    /// Estimates bytes owned by this chunk, including inline data and Vec capacities.
    /// Allocator metadata and spare allocations outside these vectors are excluded.
    #[must_use]
    pub fn estimated_memory_bytes(&self) -> usize {
        let base_bytes = match &self.base_tiles {
            BaseTiles::Paletted {
                palette,
                packed_indices,
                ..
            } => {
                palette.capacity() * std::mem::size_of::<TileId>()
                    + packed_indices.capacity() * std::mem::size_of::<u64>()
            }
            BaseTiles::Direct(tiles) => tiles.capacity() * std::mem::size_of::<TileId>(),
        };
        std::mem::size_of::<Self>()
            + base_bytes
            + self.overrides.capacity() * std::mem::size_of::<TileOverride>()
    }

    #[must_use]
    pub const fn coord(&self) -> ChunkCoord {
        self.coord
    }

    /// Returns the base tile before player modifications are applied.
    #[must_use]
    pub fn base_tile_at(&self, local: LocalTileCoord) -> TileId {
        match &self.base_tiles {
            BaseTiles::Paletted {
                palette,
                bits_per_index,
                packed_indices,
            } => {
                let palette_index =
                    read_packed_index(packed_indices, local.index(), *bits_per_index) as usize;
                palette[palette_index]
            }
            BaseTiles::Direct(tiles) => tiles[local.index()],
        }
    }

    /// Returns the effective tile after applying any player modification.
    #[must_use]
    pub fn tile_at(&self, local: LocalTileCoord) -> TileId {
        let index = local.index() as u16;
        match self
            .overrides
            .binary_search_by_key(&index, |entry| entry.index)
        {
            Ok(position) => self.overrides[position].tile,
            Err(_) => self.base_tile_at(local),
        }
    }

    /// Applies a player modification, or removes it when equal to base data.
    pub fn set_tile(&mut self, local: LocalTileCoord, tile: TileId) {
        let index = local.index() as u16;
        let base_tile = self.base_tile_at(local);

        match self
            .overrides
            .binary_search_by_key(&index, |entry| entry.index)
        {
            Ok(position) if tile == base_tile => {
                self.overrides.remove(position);
            }
            Ok(position) => self.overrides[position].tile = tile,
            Err(position) if tile != base_tile => {
                self.overrides
                    .insert(position, TileOverride { index, tile });
            }
            Err(_) => {}
        }
    }

    #[must_use]
    pub fn overrides(&self) -> &[TileOverride] {
        &self.overrides
    }

    #[must_use]
    pub const fn storage_kind(&self) -> TileStorageKind {
        match &self.base_tiles {
            BaseTiles::Paletted { .. } => TileStorageKind::Paletted,
            BaseTiles::Direct(_) => TileStorageKind::Direct,
        }
    }

    /// Number of palette entries, or None when direct storage is more compact.
    #[must_use]
    pub fn palette_len(&self) -> Option<usize> {
        match &self.base_tiles {
            BaseTiles::Paletted { palette, .. } => Some(palette.len()),
            BaseTiles::Direct(_) => None,
        }
    }

    /// Bits per palette index, or None when direct storage is used.
    #[must_use]
    pub const fn bits_per_index(&self) -> Option<u8> {
        match &self.base_tiles {
            BaseTiles::Paletted { bits_per_index, .. } => Some(*bits_per_index),
            BaseTiles::Direct(_) => None,
        }
    }

    /// Number of 64-bit words used by packed indices (zero for direct storage).
    #[must_use]
    pub fn packed_word_count(&self) -> usize {
        match &self.base_tiles {
            BaseTiles::Paletted { packed_indices, .. } => packed_indices.len(),
            BaseTiles::Direct(_) => 0,
        }
    }
}

fn bits_required(palette_len: usize) -> u8 {
    (usize::BITS - (palette_len.saturating_sub(1)).leading_zeros()).max(1) as u8
}

fn packed_word_count(bits_per_index: u8) -> usize {
    (CHUNK_TILE_COUNT * usize::from(bits_per_index)).div_ceil(u64::BITS as usize)
}

fn read_packed_index(words: &[u64], index: usize, bits: u8) -> u64 {
    let bit_offset = index * usize::from(bits);
    let word_index = bit_offset / u64::BITS as usize;
    let shift = bit_offset % u64::BITS as usize;
    let mut value = words[word_index] >> shift;

    if shift + usize::from(bits) > u64::BITS as usize {
        value |= words[word_index + 1] << (u64::BITS as usize - shift);
    }

    value & ((1_u64 << bits) - 1)
}

fn write_packed_index(words: &mut [u64], index: usize, bits: u8, value: u64) {
    let bit_offset = index * usize::from(bits);
    let word_index = bit_offset / u64::BITS as usize;
    let shift = bit_offset % u64::BITS as usize;
    let mask = (1_u64 << bits) - 1;
    let value = value & mask;

    if shift + usize::from(bits) <= u64::BITS as usize {
        words[word_index] &= !(mask << shift);
        words[word_index] |= value << shift;
        return;
    }

    let low_bits = u64::BITS as usize - shift;
    let low_mask = (1_u64 << low_bits) - 1;
    let high_bits = usize::from(bits) - low_bits;
    let high_mask = (1_u64 << high_bits) - 1;

    words[word_index] &= !(low_mask << shift);
    words[word_index] |= (value & low_mask) << shift;
    words[word_index + 1] &= !high_mask;
    words[word_index + 1] |= (value >> low_bits) & high_mask;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(index: usize) -> LocalTileCoord {
        LocalTileCoord::new(
            (index % CHUNK_SIZE as usize) as u8,
            (index / CHUNK_SIZE as usize) as u8,
        )
    }

    #[test]
    fn rejects_incomplete_tile_arrays() {
        assert_eq!(
            Chunk::from_tiles(ChunkCoord::new(0, 0), &[TileId::new(1)]).unwrap_err(),
            ChunkError::TileCountMismatch {
                expected: CHUNK_TILE_COUNT,
                actual: 1,
            }
        );
    }

    #[test]
    fn repeated_tiles_use_a_single_palette_entry() {
        let tiles = vec![TileId::new(7); CHUNK_TILE_COUNT];
        let chunk = Chunk::from_tiles(ChunkCoord::new(2, -1), &tiles).unwrap();

        assert_eq!(chunk.storage_kind(), TileStorageKind::Paletted);
        assert_eq!(chunk.palette_len(), Some(1));
        assert_eq!(chunk.bits_per_index(), Some(1));
        assert_eq!(chunk.packed_word_count(), 64);
        assert_eq!(chunk.base_tile_at(local(4095)), TileId::new(7));
    }

    #[test]
    fn packed_palette_round_trips_indices_across_word_boundaries() {
        let tiles: Vec<_> = (0..CHUNK_TILE_COUNT)
            .map(|index| TileId::new((index % 1024) as u16))
            .collect();
        let chunk = Chunk::from_tiles(ChunkCoord::new(0, 0), &tiles).unwrap();

        assert_eq!(chunk.storage_kind(), TileStorageKind::Paletted);
        assert_eq!(chunk.palette_len(), Some(1024));
        assert_eq!(chunk.bits_per_index(), Some(10));
        assert_eq!(chunk.packed_word_count(), 640);

        for index in [0, 5, 6, 12, 63, 64, 127, 2048, 4095] {
            assert_eq!(
                chunk.base_tile_at(local(index)),
                TileId::new((index % 1024) as u16)
            );
        }
    }

    #[test]
    fn direct_storage_avoids_palette_overhead_for_high_cardinality_chunks() {
        let tiles: Vec<_> = (0..CHUNK_TILE_COUNT)
            .map(|index| TileId::new(index as u16))
            .collect();
        let chunk = Chunk::from_tiles(ChunkCoord::new(0, 0), &tiles).unwrap();

        assert_eq!(chunk.storage_kind(), TileStorageKind::Direct);
        assert_eq!(chunk.palette_len(), None);
        assert_eq!(chunk.bits_per_index(), None);
        assert_eq!(chunk.packed_word_count(), 0);

        for index in [0, 5, 6, 63, 64, 2048, 4095] {
            assert_eq!(chunk.base_tile_at(local(index)), TileId::new(index as u16));
        }
    }

    #[test]
    fn modifications_are_sparse_sorted_and_revertible() {
        let tiles = vec![TileId::new(1); CHUNK_TILE_COUNT];
        let mut chunk = Chunk::from_tiles(ChunkCoord::new(0, 0), &tiles).unwrap();

        chunk.set_tile(local(300), TileId::new(9));
        chunk.set_tile(local(10), TileId::new(8));
        assert_eq!(chunk.tile_at(local(300)), TileId::new(9));
        assert_eq!(chunk.tile_at(local(10)), TileId::new(8));
        assert_eq!(chunk.tile_at(local(20)), TileId::new(1));
        assert_eq!(
            chunk
                .overrides()
                .iter()
                .map(|entry| entry.index())
                .collect::<Vec<_>>(),
            vec![10, 300]
        );

        chunk.set_tile(local(300), TileId::new(1));
        assert_eq!(chunk.tile_at(local(300)), TileId::new(1));
        assert_eq!(chunk.overrides().len(), 1);
    }

    #[test]
    fn setting_base_value_does_not_create_an_override() {
        let tiles = vec![TileId::new(3); CHUNK_TILE_COUNT];
        let mut chunk = Chunk::from_tiles(ChunkCoord::new(0, 0), &tiles).unwrap();

        chunk.set_tile(local(42), TileId::new(3));
        assert!(chunk.overrides().is_empty());
    }
}
