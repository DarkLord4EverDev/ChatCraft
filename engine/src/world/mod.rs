//! World identity, coordinates, chunk data, and procedural systems.

pub mod cache;
pub mod chunk;
pub mod coordinates;
pub mod generator;
pub mod locations;
pub mod overview;
pub mod region;
pub mod region_storage;
pub mod rendering;
pub mod resources;
pub mod seed;
pub mod site_candidates;
pub mod sites;
pub mod structures;

pub use cache::{CacheConfig, ChunkCache, ChunkHandle, InsertReport, RemoveError};
pub use chunk::{Chunk, ChunkError, TileId, TileOverride, TileStorageKind};
pub use coordinates::{CHUNK_SIZE, ChunkCoord, LocalTileCoord, TileCoord};
pub use locations::{
    LOCATION_PLACEMENT_VERSION, LocationCatalog, LocationCatalogError, LocationCategory,
    LocationComponent, LocationFootprint, LocationGenerator, LocationKind, LocationRule,
    WorldLocation, WorldLocationId, WorldLocationOverview,
};
pub use overview::{WorldContentOverview, WorldContentOverviewError};
pub use region::{LocalChunkCoord, REGION_SIZE_CHUNKS, RegionCoord};
pub use region_storage::{
    PersistedTileOverride, RegionDecodeError, RegionSnapshot, RegionSnapshotError,
};
pub use rendering::{BiomeMap, BiomeRenderer, MapRenderError, ascii_legend};
pub use resources::{
    RESOURCE_PLACEMENT_VERSION, ResourceKindId, ResourcePlacementError, ResourcePlacementGenerator,
    ResourceRule, ResourceSpawn,
};
pub use seed::WorldSeed;
pub use site_candidates::{SiteCandidateError, SiteCandidateGenerator};
pub use sites::{
    SITE_PLACEMENT_VERSION, SiteActivity, SiteCandidate, SiteCatalog, SiteCatalogError,
    SiteCategory, SiteEnvironment, SiteGenerator, SiteKind, SiteRule, WaterFeature, WorldOverview,
    WorldSite, WorldSiteId,
};
pub use structures::{
    STRUCTURE_PLACEMENT_VERSION, StructureCatalog, StructureCatalogError, StructureCategory,
    StructureFootprint, StructureGenerator, StructureKind, StructureRule, WorldStructure,
    WorldStructureId,
};
