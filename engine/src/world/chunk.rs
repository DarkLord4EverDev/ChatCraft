//! Compact chunk tile data and sparse player modifications.
//!
//! Base tile IDs are palette-compressed. Player edits are kept separately as
//! sparse overrides so generated/base data can be regenerated independently.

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

/// A chunk's base tile data and sparse modifications.
///
/// Base tile data is immutable after construction. Mutations are represented
/// by a sorted override list; setting a tile back to its base value removes
/// the override.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chunk {
    coord: ChunkCoord,
    palette: Vec<TileId>,
    bits_per_index: u8,
    packed_indices: Vec<u64>,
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
        let mut packed_indices = vec![0; packed_word_count(bits_per_index)];

        for (index, palette_index) in indices.into_iter().enumerate() {
            write_packed_index(
                &mut packed_indices,
                index,
                bits_per_index,
                u64::from(palette_index),
            );
        }

        Ok(Self {
            coord,
            palette,
            bits_per_index,
            packed_indices,
            overrides: Vec::new(),
        })
    }

    #[must_use]
    pub const fn coord(&self) -> ChunkCoord {
        self.coord
    }

    /// Returns the base tile before player modifications are applied.
    #[must_use]
    pub fn base_tile_at(&self, local: LocalTileCoord) -> TileId {
        let palette_index = read_packed_index(
            &self.packed_indices,
            local.index(),
            self.bits_per_index,
        ) as usize;
        self.palette[palette_index]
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
            Err(_) if tile != base_tile => {
                self.overrides.insert(position_for(index, &self.overrides), TileOverride { index, tile });
            }
            Err(_) => {}
        }
    }

    #[must_use]
    pub fn overrides(&self) -> &[TileOverride] {
        &self.overrides
    }

    #[must_use]
    pub fn palette_len(&self) -> usize {
        self.palette.len()
    }

    /// Number of bits used for each base palette index.
    #[must_use]
    pub const fn bits_per_index(&self) -> u8 {
        self.bits_per_index
    }

    /// Number of 64-bit words used by the packed base palette indices.
    #[must_use]
    pub fn packed_word_count(&self) -> usize {
        self.packed_indices.len()
    }
}

fn position_for(index: u16, overrides: &[TileOverride]) -> usize {
    overrides
        .binary_search_by_key(&index, |entry| entry.index)
        .unwrap_or_else(|position| position)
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
        LocalTileCoord::new((index % CHUNK_SIZE as usize) as u8, (index / CHUNK_SIZE as usize) as u8)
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

        assert_eq!(chunk.palette_len(), 1);
        assert_eq!(chunk.bits_per_index(), 1);
        assert_eq!(chunk.packed_word_count(), 64);
        assert_eq!(chunk.base_tile_at(local(4095)), TileId::new(7));
    }

    #[test]
    fn packed_palette_round_trips_indices_across_word_boundaries() {
        let tiles: Vec<_> = (0..CHUNK_TILE_COUNT)
            .map(|index| TileId::new(index as u16))
            .collect();
        let chunk = Chunk::from_tiles(ChunkCoord::new(0, 0), &tiles).unwrap();

        assert_eq!(chunk.palette_len(), CHUNK_TILE_COUNT);
        assert_eq!(chunk.bits_per_index(), 12);
        assert_eq!(chunk.packed_word_count(), 768);

        for index in [0, 4, 5, 10, 21, 63, 64, 127, 2048, 4095] {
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
            chunk.overrides().iter().map(|entry| entry.index()).collect::<Vec<_>>(),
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
