//! Versioned, deterministic persistence for player-authored tile overrides.
//!
//! Generated base terrain is deliberately not serialized. Rebuild a chunk from
//! its world seed and generator version, then apply the saved sparse overrides.
//! The format is independent of the in-memory palette representation.

use super::{
    CHUNK_SIZE, Chunk, ChunkCoord, LocalTileCoord, REGION_SIZE_CHUNKS, RegionCoord, TileId,
};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;

const MAGIC: &[u8; 4] = b"CCRG";
const FORMAT_VERSION: u16 = 1;
const HEADER_LEN: usize = 4 + 2 + 2 + 8 + 8 + 2;
const CHECKSUM_LEN: usize = 4;
const MAX_CHUNKS: usize = (REGION_SIZE_CHUNKS * REGION_SIZE_CHUNKS) as usize;
const TILES_PER_CHUNK: usize = (CHUNK_SIZE * CHUNK_SIZE) as usize;
const MAX_FILE_BYTES: usize =
    HEADER_LEN + MAX_CHUNKS * (2 + 2 + TILES_PER_CHUNK * 4) + CHECKSUM_LEN;

/// One persisted tile modification, addressed by row-major local tile index.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PersistedTileOverride {
    index: u16,
    tile: TileId,
}

impl PersistedTileOverride {
    #[must_use]
    pub const fn index(self) -> u16 {
        self.index
    }

    #[must_use]
    pub const fn tile(self) -> TileId {
        self.tile
    }
}

/// A region's non-regenerable tile modifications.
///
/// Records are kept in canonical region-slot and tile-index order so identical
/// state always produces identical bytes, regardless of input chunk order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegionSnapshot {
    region: RegionCoord,
    chunks: BTreeMap<u16, Vec<PersistedTileOverride>>,
}

/// Errors returned while creating or applying a region snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionSnapshotError {
    InvalidRegionCoordinate(RegionCoord),
    ChunkOutsideRegion(ChunkCoord),
    DuplicateChunk(ChunkCoord),
}

impl fmt::Display for RegionSnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRegionCoordinate(region) => write!(
                f,
                "region ({}, {}) exceeds the representable world grid",
                region.x, region.y
            ),
            Self::ChunkOutsideRegion(coord) => write!(
                f,
                "chunk ({}, {}) does not belong to the requested region",
                coord.x, coord.y
            ),
            Self::DuplicateChunk(coord) => {
                write!(
                    f,
                    "chunk ({}, {}) was supplied more than once",
                    coord.x, coord.y
                )
            }
        }
    }
}

impl Error for RegionSnapshotError {}

/// Errors returned when decoding a region file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionDecodeError {
    TooShort,
    TooLarge,
    InvalidMagic,
    UnsupportedVersion(u16),
    ReservedBitsSet,
    ChecksumMismatch,
    InvalidChunkCount,
    InvalidChunkSlot(u16),
    DuplicateChunkSlot(u16),
    InvalidOverrideCount,
    InvalidTileIndex(u16),
    DuplicateTileIndex(u16),
    InvalidRegionCoordinate,
    Truncated,
    TrailingBytes,
}

impl fmt::Display for RegionDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => f.write_str("region file is shorter than its header and checksum"),
            Self::TooLarge => f.write_str("region file exceeds the maximum supported size"),
            Self::InvalidMagic => f.write_str("region file has an invalid magic header"),
            Self::UnsupportedVersion(version) => {
                write!(f, "region format version {version} is not supported")
            }
            Self::ReservedBitsSet => f.write_str("region file reserved header bits must be zero"),
            Self::ChecksumMismatch => {
                f.write_str("region file checksum does not match its contents")
            }
            Self::InvalidChunkCount => f.write_str("region file contains too many chunks"),
            Self::InvalidChunkSlot(slot) => write!(f, "region chunk slot {slot} is out of range"),
            Self::DuplicateChunkSlot(slot) => write!(f, "region chunk slot {slot} is duplicated"),
            Self::InvalidOverrideCount => f.write_str("chunk contains too many tile overrides"),
            Self::InvalidTileIndex(index) => write!(f, "tile index {index} is out of range"),
            Self::DuplicateTileIndex(index) => write!(f, "tile index {index} is duplicated"),
            Self::InvalidRegionCoordinate => {
                f.write_str("region coordinates exceed the world grid")
            }
            Self::Truncated => f.write_str("region file ended before all records were read"),
            Self::TrailingBytes => f.write_str("region file contains unexpected trailing data"),
        }
    }
}

impl Error for RegionDecodeError {}

impl RegionSnapshot {
    /// Captures sparse overrides from chunks belonging to one region.
    pub fn capture(region: RegionCoord, chunks: &[&Chunk]) -> Result<Self, RegionSnapshotError> {
        if !region_is_representable(region) {
            return Err(RegionSnapshotError::InvalidRegionCoordinate(region));
        }
        let mut seen = BTreeSet::new();
        let mut records = BTreeMap::new();

        for chunk in chunks {
            let coord = chunk.coord();
            let (actual_region, local) = coord.to_region();
            if actual_region != region {
                return Err(RegionSnapshotError::ChunkOutsideRegion(coord));
            }
            if !seen.insert(coord) {
                return Err(RegionSnapshotError::DuplicateChunk(coord));
            }
            if !chunk.overrides().is_empty() {
                records.insert(
                    local.index() as u16,
                    chunk
                        .overrides()
                        .iter()
                        .map(|entry| PersistedTileOverride {
                            index: entry.index(),
                            tile: entry.tile(),
                        })
                        .collect(),
                );
            }
        }

        Ok(Self {
            region,
            chunks: records,
        })
    }

    #[must_use]
    pub const fn region(&self) -> RegionCoord {
        self.region
    }

    #[must_use]
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    #[must_use]
    pub fn override_count(&self) -> usize {
        self.chunks.values().map(Vec::len).sum()
    }

    /// Applies saved overrides to a freshly regenerated chunk.
    ///
    /// This does not clear pre-existing overrides. Load into a fresh chunk, or
    /// explicitly reset its player state before applying a snapshot.
    pub fn apply_to_chunk(&self, chunk: &mut Chunk) -> Result<(), RegionSnapshotError> {
        let coord = chunk.coord();
        let (region, local_chunk) = coord.to_region();
        if region != self.region {
            return Err(RegionSnapshotError::ChunkOutsideRegion(coord));
        }

        if let Some(overrides) = self.chunks.get(&(local_chunk.index() as u16)) {
            for entry in overrides {
                let index = usize::from(entry.index);
                let local = LocalTileCoord::new(
                    (index % CHUNK_SIZE as usize) as u8,
                    (index / CHUNK_SIZE as usize) as u8,
                );
                chunk.set_tile(local, entry.tile);
            }
        }
        Ok(())
    }

    /// Encodes the snapshot using the versioned little-endian region format.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(
            HEADER_LEN + self.chunks.len() * 4 + self.override_count() * 4 + CHECKSUM_LEN,
        );
        bytes.extend_from_slice(MAGIC);
        push_u16(&mut bytes, FORMAT_VERSION);
        push_u16(&mut bytes, 0);
        push_i64(&mut bytes, self.region.x);
        push_i64(&mut bytes, self.region.y);
        push_u16(&mut bytes, self.chunks.len() as u16);

        for (&slot, overrides) in &self.chunks {
            push_u16(&mut bytes, slot);
            push_u16(&mut bytes, overrides.len() as u16);
            for entry in overrides {
                push_u16(&mut bytes, entry.index);
                push_u16(&mut bytes, entry.tile.value());
            }
        }

        let checksum = crc32(&bytes);
        push_u32(&mut bytes, checksum);
        bytes
    }

    /// Decodes a region file, validating bounds, ordering-independent uniqueness,
    /// version, reserved bits, and checksum before exposing any state.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, RegionDecodeError> {
        if bytes.len() < HEADER_LEN + CHECKSUM_LEN {
            return Err(RegionDecodeError::TooShort);
        }
        if bytes.len() > MAX_FILE_BYTES {
            return Err(RegionDecodeError::TooLarge);
        }
        if &bytes[..4] != MAGIC {
            return Err(RegionDecodeError::InvalidMagic);
        }

        let payload_len = bytes.len() - CHECKSUM_LEN;
        let expected_checksum = u32::from_le_bytes(
            bytes[payload_len..]
                .try_into()
                .map_err(|_| RegionDecodeError::Truncated)?,
        );
        if crc32(&bytes[..payload_len]) != expected_checksum {
            return Err(RegionDecodeError::ChecksumMismatch);
        }

        let mut cursor = Cursor::new(&bytes[..payload_len]);
        cursor.skip(4)?;
        let version = cursor.read_u16()?;
        if version != FORMAT_VERSION {
            return Err(RegionDecodeError::UnsupportedVersion(version));
        }
        if cursor.read_u16()? != 0 {
            return Err(RegionDecodeError::ReservedBitsSet);
        }
        let region = RegionCoord::new(cursor.read_i64()?, cursor.read_i64()?);
        if !region_is_representable(region) {
            return Err(RegionDecodeError::InvalidRegionCoordinate);
        }
        let chunk_count = usize::from(cursor.read_u16()?);
        if chunk_count > MAX_CHUNKS {
            return Err(RegionDecodeError::InvalidChunkCount);
        }

        let mut chunks = BTreeMap::new();
        for _ in 0..chunk_count {
            let slot = cursor.read_u16()?;
            if usize::from(slot) >= MAX_CHUNKS {
                return Err(RegionDecodeError::InvalidChunkSlot(slot));
            }
            if region
                .chunk_at(super::LocalChunkCoord::new(
                    (usize::from(slot) % REGION_SIZE_CHUNKS as usize) as u8,
                    (usize::from(slot) / REGION_SIZE_CHUNKS as usize) as u8,
                ))
                .is_none()
            {
                return Err(RegionDecodeError::InvalidRegionCoordinate);
            }

            let count = usize::from(cursor.read_u16()?);
            if count == 0 || count > TILES_PER_CHUNK {
                return Err(RegionDecodeError::InvalidOverrideCount);
            }
            let mut seen_indices = BTreeSet::new();
            let mut overrides = Vec::with_capacity(count);
            for _ in 0..count {
                let index = cursor.read_u16()?;
                if usize::from(index) >= TILES_PER_CHUNK {
                    return Err(RegionDecodeError::InvalidTileIndex(index));
                }
                if !seen_indices.insert(index) {
                    return Err(RegionDecodeError::DuplicateTileIndex(index));
                }
                overrides.push(PersistedTileOverride {
                    index,
                    tile: TileId::new(cursor.read_u16()?),
                });
            }
            overrides.sort_by_key(|entry| entry.index);
            if chunks.insert(slot, overrides).is_some() {
                return Err(RegionDecodeError::DuplicateChunkSlot(slot));
            }
        }

        if !cursor.is_finished() {
            return Err(RegionDecodeError::TrailingBytes);
        }
        Ok(Self { region, chunks })
    }

    /// Returns the chunk coordinate represented by a region-local slot.
    #[must_use]
    pub fn chunk_coord(&self, slot: u16) -> Option<ChunkCoord> {
        if usize::from(slot) >= MAX_CHUNKS {
            return None;
        }
        self.region.chunk_at(super::LocalChunkCoord::new(
            (usize::from(slot) % REGION_SIZE_CHUNKS as usize) as u8,
            (usize::from(slot) / REGION_SIZE_CHUNKS as usize) as u8,
        ))
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn read<const N: usize>(&mut self) -> Result<[u8; N], RegionDecodeError> {
        let end = self
            .offset
            .checked_add(N)
            .ok_or(RegionDecodeError::Truncated)?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or(RegionDecodeError::Truncated)?;
        self.offset = end;
        value.try_into().map_err(|_| RegionDecodeError::Truncated)
    }

    fn skip(&mut self, count: usize) -> Result<(), RegionDecodeError> {
        let end = self
            .offset
            .checked_add(count)
            .ok_or(RegionDecodeError::Truncated)?;
        if end > self.bytes.len() {
            return Err(RegionDecodeError::Truncated);
        }
        self.offset = end;
        Ok(())
    }

    fn read_u16(&mut self) -> Result<u16, RegionDecodeError> {
        Ok(u16::from_le_bytes(self.read()?))
    }

    fn read_i64(&mut self) -> Result<i64, RegionDecodeError> {
        Ok(i64::from_le_bytes(self.read()?))
    }

    fn is_finished(&self) -> bool {
        self.offset == self.bytes.len()
    }
}

fn region_is_representable(region: RegionCoord) -> bool {
    region
        .chunk_at(super::LocalChunkCoord::new(31, 31))
        .is_some()
}

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_i64(bytes: &mut Vec<u8>, value: i64) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = 0_u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Chunk;

    fn make_chunk(coord: ChunkCoord) -> Chunk {
        Chunk::from_tiles(coord, &vec![TileId::new(1); TILES_PER_CHUNK]).unwrap()
    }

    fn local(index: usize) -> LocalTileCoord {
        LocalTileCoord::new(
            (index % CHUNK_SIZE as usize) as u8,
            (index / CHUNK_SIZE as usize) as u8,
        )
    }

    #[test]
    fn round_trip_is_deterministic_and_preserves_sparse_overrides() {
        let region = RegionCoord::new(-2, 3);
        let mut first = make_chunk(ChunkCoord::new(-64, 96));
        let mut second = make_chunk(ChunkCoord::new(-63, 96));
        first.set_tile(local(4095), TileId::new(7));
        first.set_tile(local(4), TileId::new(8));
        second.set_tile(local(63), TileId::new(9));

        let snapshot = RegionSnapshot::capture(region, &[&second, &first]).unwrap();
        assert_eq!(snapshot.chunk_count(), 2);
        assert_eq!(snapshot.override_count(), 3);

        let encoded = snapshot.to_bytes();
        let decoded = RegionSnapshot::from_bytes(&encoded).unwrap();
        assert_eq!(decoded, snapshot);
        assert_eq!(decoded.to_bytes(), encoded);
    }

    #[test]
    fn generated_base_tiles_are_not_serialized() {
        let chunk = make_chunk(ChunkCoord::new(0, 0));
        let snapshot = RegionSnapshot::capture(RegionCoord::new(0, 0), &[&chunk]).unwrap();
        assert_eq!(snapshot.chunk_count(), 0);
        assert_eq!(snapshot.to_bytes().len(), HEADER_LEN + CHECKSUM_LEN);
    }

    #[test]
    fn restore_applies_overrides_to_regenerated_base_data() {
        let coord = ChunkCoord::new(-1, 0);
        let mut original = make_chunk(coord);
        original.set_tile(local(17), TileId::new(42));
        let region = coord.to_region().0;
        let snapshot = RegionSnapshot::capture(region, &[&original]).unwrap();
        let decoded = RegionSnapshot::from_bytes(&snapshot.to_bytes()).unwrap();

        let mut regenerated = make_chunk(coord);
        decoded.apply_to_chunk(&mut regenerated).unwrap();
        assert_eq!(regenerated.tile_at(local(17)), TileId::new(42));
        assert_eq!(regenerated.tile_at(local(18)), TileId::new(1));
    }

    #[test]
    fn rejects_chunks_outside_the_region_and_duplicate_inputs() {
        let first = make_chunk(ChunkCoord::new(0, 0));
        let outside = make_chunk(ChunkCoord::new(32, 0));
        assert!(matches!(
            RegionSnapshot::capture(RegionCoord::new(0, 0), &[&first, &outside]),
            Err(RegionSnapshotError::ChunkOutsideRegion(_))
        ));
        assert!(matches!(
            RegionSnapshot::capture(RegionCoord::new(0, 0), &[&first, &first]),
            Err(RegionSnapshotError::DuplicateChunk(_))
        ));
    }

    #[test]
    fn rejects_region_coordinates_outside_the_world_grid() {
        assert!(matches!(
            RegionSnapshot::capture(RegionCoord::new(i64::MAX, 0), &[]),
            Err(RegionSnapshotError::InvalidRegionCoordinate(_))
        ));
    }

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn rejects_corrupt_and_unsupported_files() {
        let snapshot = RegionSnapshot::capture(RegionCoord::new(0, 0), &[]).unwrap();
        let mut bytes = snapshot.to_bytes();
        bytes[0] ^= 0xFF;
        assert_eq!(
            RegionSnapshot::from_bytes(&bytes),
            Err(RegionDecodeError::InvalidMagic)
        );

        let mut bytes = snapshot.to_bytes();
        bytes[4] = 99;
        let checksum = crc32(&bytes[..bytes.len() - CHECKSUM_LEN]);
        let end = bytes.len();
        bytes[end - 4..].copy_from_slice(&checksum.to_le_bytes());
        assert_eq!(
            RegionSnapshot::from_bytes(&bytes),
            Err(RegionDecodeError::UnsupportedVersion(99))
        );
    }

    #[test]
    fn rejects_checksum_mismatch_and_trailing_bytes() {
        let snapshot = RegionSnapshot::capture(RegionCoord::new(0, 0), &[]).unwrap();
        let mut bytes = snapshot.to_bytes();
        bytes[10] ^= 1;
        assert_eq!(
            RegionSnapshot::from_bytes(&bytes),
            Err(RegionDecodeError::ChecksumMismatch)
        );

        let mut bytes = snapshot.to_bytes();
        let checksum_position = bytes.len() - CHECKSUM_LEN;
        bytes.splice(checksum_position..checksum_position, [0]);
        let checksum_position = bytes.len() - CHECKSUM_LEN;
        let checksum = crc32(&bytes[..checksum_position]);
        bytes[checksum_position..].copy_from_slice(&checksum.to_le_bytes());
        assert_eq!(
            RegionSnapshot::from_bytes(&bytes),
            Err(RegionDecodeError::TrailingBytes)
        );
    }
}
