//! Foundational, platform-independent types for ChatCraft.
//!
//! This crate deliberately has no runtime, storage, networking, or rendering
//! dependencies. Keep domain concepts here only when they are genuinely shared
//! across engine subsystems.

pub mod coordinates;
pub mod world;

pub use coordinates::{CHUNK_SIZE, ChunkCoord, LocalTileCoord, TileCoord};
pub use world::WorldSeed;
