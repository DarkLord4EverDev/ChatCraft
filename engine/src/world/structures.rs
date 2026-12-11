//! Deterministic biome- and water-aware world structure placement.
//!
//! Structure descriptors are immutable generated world content. Building damage,
//! ownership, loot depletion, and other mutable state belong to persistence and
//! gameplay systems, not this generator.

use super::generator::{Biome, random::mix64};
use super::{ChunkCoord, SiteCandidate, TileCoord, WaterFeature, WorldSeed};
use std::{error::Error, fmt};

pub const STRUCTURE_PLACEMENT_VERSION: u32 = 1;
const STREAM: u64 = 0x5354_5255_4354_5552;
const SCALE: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StructureCategory {
    Settlement,
    Industry,
    Maritime,
    Landmark,
    Dungeon,
    Wilderness,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StructureKind {
    Village,
    Hamlet,
    Farmstead,
    Ranch,
    LumberCamp,
    RangerOutpost,
    MiningCamp,
    Quarry,
    MountainFortress,
    Watchtower,
    DesertTemple,
    OasisSettlement,
    SwampHut,
    AncientRuins,
    DungeonEntrance,
    CaveEntrance,
    AncientGroveShrine,
    OceanMonument,
    Shipwreck,
    UnderwaterRuins,
    Harbor,
    Lighthouse,
    FishingVillage,
    RiverFishingCamp,
    RiverDock,
    Bridge,
}

impl StructureKind {
    /// Stable content code. Never reuse a code after it has shipped.
    #[must_use]
    pub const fn stable_code(self) -> u16 {
        match self {
            Self::Village => 1,
            Self::Hamlet => 2,
            Self::Farmstead => 3,
            Self::Ranch => 4,
            Self::LumberCamp => 5,
            Self::RangerOutpost => 6,
            Self::MiningCamp => 7,
            Self::Quarry => 8,
            Self::MountainFortress => 9,
            Self::Watchtower => 10,
            Self::DesertTemple => 11,
            Self::OasisSettlement => 12,
            Self::SwampHut => 13,
            Self::AncientRuins => 14,
            Self::DungeonEntrance => 15,
            Self::CaveEntrance => 16,
            Self::AncientGroveShrine => 17,
            Self::OceanMonument => 18,
            Self::Shipwreck => 19,
            Self::UnderwaterRuins => 20,
            Self::Harbor => 21,
            Self::Lighthouse => 22,
            Self::FishingVillage => 23,
            Self::RiverFishingCamp => 24,
            Self::RiverDock => 25,
            Self::Bridge => 26,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StructureFootprint {
    width: u8,
    height: u8,
}

impl StructureFootprint {
    pub fn new(width: u8, height: u8) -> Result<Self, StructureCatalogError> {
        if width == 0 || height == 0 || width > 64 || height > 64 {
            return Err(StructureCatalogError::InvalidFootprint);
        }
        Ok(Self { width, height })
    }
    #[must_use]
    pub const fn width(self) -> u8 {
        self.width
    }
    #[must_use]
    pub const fn height(self) -> u8 {
        self.height
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructureRule {
    kind: StructureKind,
    category: StructureCategory,
    biomes: Vec<Biome>,
    water: WaterFeature,
    density: u32,
    priority: u8,
    footprint: StructureFootprint,
}

impl StructureRule {
    pub fn new(
        kind: StructureKind,
        category: StructureCategory,
        biomes: Vec<Biome>,
        water: WaterFeature,
        density_per_million: u32,
        priority: u8,
        footprint: StructureFootprint,
    ) -> Result<Self, StructureCatalogError> {
        if biomes.is_empty()
            || density_per_million > SCALE
            || biomes
                .iter()
                .enumerate()
                .any(|(i, biome)| biomes[..i].contains(biome))
        {
            return Err(StructureCatalogError::InvalidRule(kind));
        }
        Ok(Self {
            kind,
            category,
            biomes,
            water,
            density: density_per_million,
            priority,
            footprint,
        })
    }
    #[must_use]
    pub const fn kind(&self) -> StructureKind {
        self.kind
    }
    #[must_use]
    pub const fn category(&self) -> StructureCategory {
        self.category
    }
    #[must_use]
    pub fn biomes(&self) -> &[Biome] {
        &self.biomes
    }
    #[must_use]
    pub const fn water(&self) -> WaterFeature {
        self.water
    }
    #[must_use]
    pub const fn density_per_million(&self) -> u32 {
        self.density
    }
    #[must_use]
    pub const fn priority(&self) -> u8 {
        self.priority
    }
    #[must_use]
    pub const fn footprint(&self) -> StructureFootprint {
        self.footprint
    }
    fn matches(&self, candidate: &SiteCandidate) -> bool {
        self.biomes.contains(&candidate.environment().biome())
            && self.water == candidate.environment().water()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructureCatalog {
    rules: Vec<StructureRule>,
}

impl StructureCatalog {
    pub fn new(mut rules: Vec<StructureRule>) -> Result<Self, StructureCatalogError> {
        rules.sort_unstable_by_key(|rule| rule.kind);
        for pair in rules.windows(2) {
            if pair[0].kind == pair[1].kind {
                return Err(StructureCatalogError::DuplicateKind(pair[0].kind));
            }
        }
        Ok(Self { rules })
    }

    /// Initial world-content catalogue. Densities are provisional tuning values,
    /// not claims about real-world settlement or archaeological distributions.
    #[must_use]
    pub fn standard() -> Self {
        use Biome::{Beach, Desert, Forest, Grassland, Mountain, Ocean, Swamp, Taiga, Tundra};
        use StructureCategory::{Dungeon, Industry, Landmark, Maritime, Settlement, Wilderness};
        use StructureKind::*;
        use WaterFeature::{DeepOcean, Lake, None as Dry, River, ShallowOcean};
        let rules = vec![
            rule(
                Village,
                Settlement,
                vec![Grassland, Forest, Taiga, Desert],
                Dry,
                1_500,
                10,
                footprint(24, 24),
            ),
            rule(
                Hamlet,
                Settlement,
                vec![Grassland, Forest, Taiga, Tundra],
                Dry,
                3_500,
                8,
                footprint(16, 16),
            ),
            rule(
                Farmstead,
                Settlement,
                vec![Grassland, Forest],
                Dry,
                12_000,
                5,
                footprint(12, 12),
            ),
            rule(
                Ranch,
                Settlement,
                vec![Grassland, Taiga],
                Dry,
                8_000,
                5,
                footprint(16, 16),
            ),
            rule(
                LumberCamp,
                Industry,
                vec![Forest, Taiga],
                Dry,
                5_000,
                12,
                footprint(16, 16),
            ),
            rule(
                RangerOutpost,
                Wilderness,
                vec![Forest, Taiga, Tundra],
                Dry,
                3_000,
                12,
                footprint(12, 12),
            ),
            rule(
                MiningCamp,
                Industry,
                vec![Mountain],
                Dry,
                7_000,
                12,
                footprint(18, 18),
            ),
            rule(
                Quarry,
                Industry,
                vec![Mountain],
                Dry,
                5_000,
                10,
                footprint(20, 16),
            ),
            rule(
                MountainFortress,
                Landmark,
                vec![Mountain],
                Dry,
                500,
                40,
                footprint(28, 28),
            ),
            rule(
                Watchtower,
                Wilderness,
                vec![Grassland, Forest, Desert, Taiga, Tundra],
                Dry,
                2_000,
                15,
                footprint(8, 8),
            ),
            rule(
                DesertTemple,
                Landmark,
                vec![Desert],
                Dry,
                1_200,
                35,
                footprint(20, 20),
            ),
            rule(
                OasisSettlement,
                Settlement,
                vec![Desert],
                Lake,
                5_000,
                20,
                footprint(18, 18),
            ),
            rule(
                SwampHut,
                Wilderness,
                vec![Swamp],
                Dry,
                3_000,
                20,
                footprint(8, 8),
            ),
            rule(
                AncientRuins,
                Landmark,
                vec![Grassland, Forest, Desert, Swamp, Taiga],
                Dry,
                2_500,
                24,
                footprint(16, 16),
            ),
            rule(
                DungeonEntrance,
                Dungeon,
                vec![Mountain, Forest, Desert, Swamp, Tundra],
                Dry,
                900,
                45,
                footprint(10, 10),
            ),
            rule(
                CaveEntrance,
                Wilderness,
                vec![Mountain, Forest, Taiga, Desert, Tundra],
                Dry,
                9_000,
                14,
                footprint(6, 6),
            ),
            rule(
                AncientGroveShrine,
                Landmark,
                vec![Forest],
                Dry,
                900,
                30,
                footprint(12, 12),
            ),
            rule(
                OceanMonument,
                Landmark,
                vec![Ocean],
                DeepOcean,
                350,
                50,
                footprint(28, 28),
            ),
            rule(
                Shipwreck,
                Maritime,
                vec![Ocean],
                DeepOcean,
                2_000,
                35,
                footprint(12, 18),
            ),
            rule(
                UnderwaterRuins,
                Landmark,
                vec![Ocean],
                ShallowOcean,
                1_500,
                30,
                footprint(12, 12),
            ),
            rule(
                Harbor,
                Maritime,
                vec![Beach],
                ShallowOcean,
                6_000,
                25,
                footprint(24, 16),
            ),
            rule(
                Lighthouse,
                Maritime,
                vec![Beach],
                ShallowOcean,
                1_500,
                30,
                footprint(8, 8),
            ),
            rule(
                FishingVillage,
                Settlement,
                vec![Grassland, Forest, Taiga, Swamp],
                River,
                4_000,
                22,
                footprint(18, 18),
            ),
            rule(
                RiverFishingCamp,
                Wilderness,
                vec![Grassland, Forest, Taiga, Tundra, Swamp],
                River,
                18_000,
                12,
                footprint(10, 10),
            ),
            rule(
                RiverDock,
                Maritime,
                vec![Grassland, Forest, Taiga, Swamp],
                River,
                8_000,
                15,
                footprint(8, 12),
            ),
            rule(
                Bridge,
                Maritime,
                vec![Grassland, Forest, Taiga, Tundra, Swamp],
                River,
                5_000,
                18,
                footprint(12, 6),
            ),
        ];
        Self::new(rules).expect("built-in structure catalogue is valid")
    }

    #[must_use]
    pub fn rules(&self) -> &[StructureRule] {
        &self.rules
    }
}

fn rule(
    kind: StructureKind,
    category: StructureCategory,
    biomes: Vec<Biome>,
    water: WaterFeature,
    density: u32,
    priority: u8,
    footprint: StructureFootprint,
) -> StructureRule {
    StructureRule::new(kind, category, biomes, water, density, priority, footprint)
        .expect("built-in structure rule is valid")
}

fn footprint(width: u8, height: u8) -> StructureFootprint {
    StructureFootprint::new(width, height).expect("built-in footprint is valid")
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WorldStructureId {
    seed: WorldSeed,
    kind: StructureKind,
    position: TileCoord,
}
impl WorldStructureId {
    #[must_use]
    pub const fn seed(self) -> WorldSeed {
        self.seed
    }
    #[must_use]
    pub const fn kind(self) -> StructureKind {
        self.kind
    }
    #[must_use]
    pub const fn position(self) -> TileCoord {
        self.position
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldStructure {
    id: WorldStructureId,
    category: StructureCategory,
    footprint: StructureFootprint,
    environment_biome: Biome,
    water: WaterFeature,
}
impl WorldStructure {
    #[must_use]
    pub const fn id(&self) -> WorldStructureId {
        self.id
    }
    #[must_use]
    pub const fn kind(&self) -> StructureKind {
        self.id.kind
    }
    #[must_use]
    pub const fn category(&self) -> StructureCategory {
        self.category
    }
    #[must_use]
    pub const fn position(&self) -> TileCoord {
        self.id.position
    }
    #[must_use]
    pub const fn footprint(&self) -> StructureFootprint {
        self.footprint
    }
    #[must_use]
    pub const fn biome(&self) -> Biome {
        self.environment_biome
    }
    #[must_use]
    pub const fn water(&self) -> WaterFeature {
        self.water
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructureCatalogError {
    InvalidRule(StructureKind),
    InvalidFootprint,
    DuplicateKind(StructureKind),
    CandidateOutsideChunk(TileCoord),
    DuplicateCandidate(TileCoord),
}
impl fmt::Display for StructureCatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule(kind) => write!(f, "structure rule for {kind:?} is invalid"),
            Self::InvalidFootprint => {
                f.write_str("structure footprint must be between 1 and 64 tiles")
            }
            Self::DuplicateKind(kind) => write!(f, "structure kind {kind:?} has multiple rules"),
            Self::CandidateOutsideChunk(p) => write!(
                f,
                "structure candidate ({}, {}) is outside the requested chunk",
                p.x, p.y
            ),
            Self::DuplicateCandidate(p) => {
                write!(f, "multiple structure candidates occupy ({}, {})", p.x, p.y)
            }
        }
    }
}
impl Error for StructureCatalogError {}

#[derive(Clone, Debug)]
pub struct StructureGenerator {
    seed: WorldSeed,
    catalog: StructureCatalog,
}
impl StructureGenerator {
    #[must_use]
    pub const fn new(seed: WorldSeed, catalog: StructureCatalog) -> Self {
        Self { seed, catalog }
    }

    /// Generates at most one structure per candidate. Candidates must come from
    /// sampled terrain/hydrology. Overlapping footprints are resolved in stable
    /// row-major order; the same chunk always produces the same result.
    pub fn generate_chunk(
        &self,
        coord: ChunkCoord,
        input: &[SiteCandidate],
    ) -> Result<Vec<WorldStructure>, StructureCatalogError> {
        let mut candidates = input.to_vec();
        candidates.sort_unstable_by_key(|c| (c.position().y, c.position().x));
        for candidate in &candidates {
            if candidate.position().to_chunk().0 != coord {
                return Err(StructureCatalogError::CandidateOutsideChunk(
                    candidate.position(),
                ));
            }
        }
        for pair in candidates.windows(2) {
            if pair[0].position() == pair[1].position() {
                return Err(StructureCatalogError::DuplicateCandidate(
                    pair[0].position(),
                ));
            }
        }

        let mut output: Vec<WorldStructure> = Vec::new();
        for candidate in candidates {
            let selected = self
                .catalog
                .rules
                .iter()
                .filter(|rule| rule.matches(&candidate))
                .filter(|rule| {
                    passes_density(
                        hash_structure(self.seed, candidate.position(), rule.kind),
                        rule.density,
                    )
                })
                .max_by(|a, b| {
                    a.priority
                        .cmp(&b.priority)
                        .then_with(|| b.kind.cmp(&a.kind))
                });
            let Some(rule) = selected else { continue };
            let position = candidate.position();
            let structure = WorldStructure {
                id: WorldStructureId {
                    seed: self.seed,
                    kind: rule.kind,
                    position,
                },
                category: rule.category,
                footprint: rule.footprint,
                environment_biome: candidate.environment().biome(),
                water: candidate.environment().water(),
            };
            if output.iter().any(|existing| overlaps(&structure, existing)) {
                continue;
            }
            output.push(structure);
        }
        Ok(output)
    }
}

fn overlaps(a: &WorldStructure, b: &WorldStructure) -> bool {
    let ax1 = i128::from(a.position().x) + i128::from(a.footprint().width);
    let ay1 = i128::from(a.position().y) + i128::from(a.footprint().height);
    let bx1 = i128::from(b.position().x) + i128::from(b.footprint().width);
    let by1 = i128::from(b.position().y) + i128::from(b.footprint().height);
    i128::from(a.position().x) < bx1
        && i128::from(b.position().x) < ax1
        && i128::from(a.position().y) < by1
        && i128::from(b.position().y) < ay1
}

fn hash_structure(seed: WorldSeed, position: TileCoord, kind: StructureKind) -> u64 {
    let mut value = mix64(seed.value() ^ STREAM);
    value = mix64(value ^ position.x as u64);
    value = mix64(value ^ (position.y as u64).rotate_left(31));
    value = mix64(value ^ u64::from(kind.stable_code()).rotate_left(47));
    mix64(value ^ u64::from(STRUCTURE_PLACEMENT_VERSION))
}
fn passes_density(hash: u64, density: u32) -> bool {
    u128::from(hash) * u128::from(SCALE) < u128::from(density) * (u128::from(u64::MAX) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{CHUNK_SIZE, SiteEnvironment};

    fn candidate(x: i64, y: i64, biome: Biome, water: WaterFeature) -> SiteCandidate {
        SiteCandidate::new(TileCoord::new(x, y), SiteEnvironment::new(biome, water))
    }
    fn only_rule(kind: StructureKind, biome: Biome, water: WaterFeature) -> StructureGenerator {
        let rule = StructureRule::new(
            kind,
            StructureCategory::Landmark,
            vec![biome],
            water,
            SCALE,
            1,
            StructureFootprint::new(8, 8).unwrap(),
        )
        .unwrap();
        StructureGenerator::new(
            WorldSeed::new(42),
            StructureCatalog::new(vec![rule]).unwrap(),
        )
    }
    fn generator() -> StructureGenerator {
        StructureGenerator::new(WorldSeed::new(42), StructureCatalog::standard())
    }

    #[test]
    fn standard_catalogue_contains_biome_and_water_specific_structures() {
        let catalog = StructureCatalog::standard();
        let has = |kind| catalog.rules().iter().any(|rule| rule.kind() == kind);
        assert!(has(StructureKind::OceanMonument));
        assert!(has(StructureKind::FishingVillage));
        assert!(has(StructureKind::Bridge));
        assert!(has(StructureKind::DesertTemple));
        assert!(has(StructureKind::MountainFortress));
    }

    #[test]
    fn ocean_monument_requires_deep_ocean() {
        let g = only_rule(
            StructureKind::OceanMonument,
            Biome::Ocean,
            WaterFeature::DeepOcean,
        );
        let candidates = [
            candidate(1, 1, Biome::Ocean, WaterFeature::DeepOcean),
            candidate(9, 1, Biome::Ocean, WaterFeature::ShallowOcean),
        ];
        let result = g
            .generate_chunk(ChunkCoord::new(0, 0), &candidates)
            .unwrap();
        assert!(
            result
                .iter()
                .any(|s| s.kind() == StructureKind::OceanMonument)
        );
        assert!(
            !result.iter().any(|s| s.position() == TileCoord::new(9, 1)
                && s.kind() == StructureKind::OceanMonument)
        );
    }

    #[test]
    fn river_structures_require_river_context() {
        let g = only_rule(StructureKind::Bridge, Biome::Forest, WaterFeature::River);
        let candidates = [
            candidate(1, 1, Biome::Forest, WaterFeature::River),
            candidate(9, 1, Biome::Forest, WaterFeature::None),
        ];
        let result = g
            .generate_chunk(ChunkCoord::new(0, 0), &candidates)
            .unwrap();
        assert!(result.iter().any(|s| matches!(
            s.kind(),
            StructureKind::FishingVillage
                | StructureKind::RiverFishingCamp
                | StructureKind::RiverDock
                | StructureKind::Bridge
        )));
        assert!(!result.iter().any(|s| s.position() == TileCoord::new(9, 1)
            && matches!(
                s.kind(),
                StructureKind::FishingVillage
                    | StructureKind::RiverFishingCamp
                    | StructureKind::RiverDock
                    | StructureKind::Bridge
            )));
    }

    #[test]
    fn placement_is_deterministic_and_row_major() {
        let g = generator();
        let candidates = [
            candidate(17, 17, Biome::Grassland, WaterFeature::None),
            candidate(1, 1, Biome::Grassland, WaterFeature::None),
            candidate(33, 33, Biome::Grassland, WaterFeature::None),
        ];
        let a = g
            .generate_chunk(ChunkCoord::new(0, 0), &candidates)
            .unwrap();
        let b = g
            .generate_chunk(ChunkCoord::new(0, 0), &candidates)
            .unwrap();
        assert_eq!(a, b);
        assert!(
            a.windows(2)
                .all(|pair| (pair[0].position().y, pair[0].position().x)
                    <= (pair[1].position().y, pair[1].position().x))
        );
    }

    #[test]
    fn rejects_duplicate_and_out_of_chunk_candidates() {
        let g = generator();
        let duplicate = [candidate(1, 1, Biome::Forest, WaterFeature::None); 2];
        assert_eq!(
            g.generate_chunk(ChunkCoord::new(0, 0), &duplicate)
                .unwrap_err(),
            StructureCatalogError::DuplicateCandidate(TileCoord::new(1, 1))
        );
        assert!(matches!(
            g.generate_chunk(
                ChunkCoord::new(0, 0),
                &[candidate(CHUNK_SIZE, 0, Biome::Forest, WaterFeature::None)]
            ),
            Err(StructureCatalogError::CandidateOutsideChunk(_))
        ));
    }

    #[test]
    fn footprint_validation_rejects_zero_and_oversized_dimensions() {
        assert_eq!(
            StructureFootprint::new(0, 1),
            Err(StructureCatalogError::InvalidFootprint)
        );
        assert_eq!(
            StructureFootprint::new(65, 1),
            Err(StructureCatalogError::InvalidFootprint)
        );
    }
}
