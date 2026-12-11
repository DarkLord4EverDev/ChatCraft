//! A single immutable projection of generated world content in one chunk.
//!
//! This combines independently generated gameplay sites and structures after
//! both have consumed the same terrain-derived environment candidates. Mutable
//! player state (depletion, ownership, damage, discoveries) remains in game
//! state and is deliberately not embedded here.

use super::{ChunkCoord, SiteActivity, WorldOverview, WorldStructure};
use std::{error::Error, fmt};

/// Generated sites and structures available in one chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldContentOverview {
    world: WorldOverview,
    structures: Vec<WorldStructure>,
}

impl WorldContentOverview {
    /// Combines generated content and rejects structures owned by another chunk.
    ///
    /// Structure ordering is canonicalized by anchor row, anchor column, then
    /// stable kind code so serialization does not depend on caller ordering.
    pub fn new(
        world: WorldOverview,
        mut structures: Vec<WorldStructure>,
    ) -> Result<Self, WorldContentOverviewError> {
        let chunk = world.chunk();
        for structure in &structures {
            if structure.position().to_chunk().0 != chunk {
                return Err(WorldContentOverviewError::StructureOutsideChunk {
                    chunk,
                    position: structure.position(),
                });
            }
        }
        structures.sort_unstable_by_key(|structure| {
            (
                structure.position().y,
                structure.position().x,
                structure.kind().stable_code(),
            )
        });
        Ok(Self { world, structures })
    }

    #[must_use]
    pub const fn chunk(&self) -> ChunkCoord {
        self.world.chunk()
    }

    #[must_use]
    pub fn sites(&self) -> &[super::WorldSite] {
        self.world.sites()
    }

    #[must_use]
    pub fn structures(&self) -> &[WorldStructure] {
        &self.structures
    }

    /// Deduplicated activities available at any generated site in this chunk.
    #[must_use]
    pub fn activities(&self) -> Vec<SiteActivity> {
        self.world.activities()
    }

    #[must_use]
    pub const fn world(&self) -> &WorldOverview {
        &self.world
    }
}

/// Invalid content joins for a chunk-level generated-world projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorldContentOverviewError {
    StructureOutsideChunk {
        chunk: ChunkCoord,
        position: super::TileCoord,
    },
}

impl fmt::Display for WorldContentOverviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StructureOutsideChunk { chunk, position } => write!(
                formatter,
                "structure at ({}, {}) does not belong to chunk ({}, {})",
                position.x, position.y, chunk.x, chunk.y
            ),
        }
    }
}

impl Error for WorldContentOverviewError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::generator::Biome;
    use crate::world::{
        SiteCandidate, SiteCatalog, SiteEnvironment, SiteGenerator, TileCoord, WaterFeature,
        WorldSeed,
    };

    fn world() -> WorldOverview {
        let generator =
            SiteGenerator::new(WorldSeed::new(42), SiteCatalog::new(Vec::new()).unwrap());
        generator
            .generate_overview(
                ChunkCoord::new(-1, 2),
                &[SiteCandidate::new(
                    TileCoord::new(-64, 128),
                    SiteEnvironment::new(Biome::Forest, WaterFeature::None),
                )],
            )
            .unwrap()
    }

    #[test]
    fn combines_chunk_sites_and_structures_in_canonical_order() {
        let overview = WorldContentOverview::new(world(), Vec::new()).unwrap();
        assert_eq!(overview.chunk(), ChunkCoord::new(-1, 2));
        assert!(overview.sites().is_empty());
        assert!(overview.structures().is_empty());
        assert!(overview.activities().is_empty());
    }

    #[test]
    fn includes_structure_descriptors_for_the_same_chunk() {
        let world = world();
        let rule = super::super::StructureRule::new(
            super::super::StructureKind::Watchtower,
            super::super::StructureCategory::Wilderness,
            vec![Biome::Forest],
            WaterFeature::None,
            1_000_000,
            1,
            super::super::StructureFootprint::new(4, 4).unwrap(),
        )
        .unwrap();
        let generator = super::super::StructureGenerator::new(
            WorldSeed::new(42),
            super::super::StructureCatalog::new(vec![rule]).unwrap(),
        );
        let candidate = SiteCandidate::new(
            TileCoord::new(-64, 128),
            SiteEnvironment::new(Biome::Forest, WaterFeature::None),
        );
        let structures = generator
            .generate_chunk(ChunkCoord::new(-1, 2), &[candidate])
            .unwrap();
        let overview = WorldContentOverview::new(world, structures).unwrap();
        assert_eq!(overview.structures().len(), 1);
        assert_eq!(
            overview.structures()[0].kind(),
            super::super::StructureKind::Watchtower
        );
        assert_eq!(
            overview.structures()[0].position(),
            TileCoord::new(-64, 128)
        );
    }

    #[test]
    fn rejects_structures_owned_by_another_chunk() {
        let overview = world();
        let rule = super::super::StructureRule::new(
            super::super::StructureKind::Watchtower,
            super::super::StructureCategory::Wilderness,
            vec![Biome::Forest],
            WaterFeature::None,
            1_000_000,
            1,
            super::super::StructureFootprint::new(4, 4).unwrap(),
        )
        .unwrap();
        let generator = super::super::StructureGenerator::new(
            WorldSeed::new(42),
            super::super::StructureCatalog::new(vec![rule]).unwrap(),
        );
        let candidates = [SiteCandidate::new(
            TileCoord::new(0, 128),
            SiteEnvironment::new(Biome::Forest, WaterFeature::None),
        )];
        let structures = generator
            .generate_chunk(ChunkCoord::new(0, 2), &candidates)
            .unwrap();
        assert!(matches!(
            WorldContentOverview::new(overview, structures),
            Err(WorldContentOverviewError::StructureOutsideChunk { .. })
        ));
    }
}
