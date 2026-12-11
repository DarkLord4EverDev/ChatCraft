//! World identity, coordinates, chunk data, and procedural systems.

pub mod cache;
pub mod chunk;
pub mod coordinates;
pub mod generator;
pub mod region;
pub mod rendering;
pub mod seed;

pub use cache::{CacheConfig, ChunkCache, ChunkHandle, InsertReport, RemoveError};
pub use chunk::{Chunk, ChunkError, TileId, TileOverride, TileStorageKind};
pub use coordinates::{CHUNK_SIZE, ChunkCoord, LocalTileCoord, TileCoord};
pub use region::{LocalChunkCoord, REGION_SIZE_CHUNKS, RegionCoord};
pub use rendering::{BiomeMap, MapRenderError, MAX_MAP_PIXELS, ascii_legend};
pub use seed::WorldSeed;
