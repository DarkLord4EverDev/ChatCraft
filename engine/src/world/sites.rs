//! Biome-aware, deterministic gameplay-site placement.
use super::generator::{Biome, random::mix64};
use super::{ChunkCoord, TileCoord, WorldSeed};
use std::collections::BTreeSet;
use std::{error::Error, fmt};

pub const SITE_PLACEMENT_VERSION: u32 = 1;
const STREAM: u64 = 0x5349_5445_504C_4143;
const SCALE: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SiteCategory {
    Built,
    Natural,
    Special,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SiteKind {
    Village,
    FishingGround,
    OceanMonument,
    Shipwreck,
    Harbor,
    Lighthouse,
    Mineshaft,
    MiningCamp,
    HuntingGround,
    RangerCamp,
    AncientGrove,
    DesertTemple,
    Oasis,
    SwampHut,
    MountainPass,
    Cave,
    Ruins,
    Dungeon,
}
impl SiteKind {
    /// Stable numeric code used by deterministic world-content identities.\n    #[must_use]\n    pub const fn stable_code(self) -> u16 {
        match self {
            Self::Village => 1,
            Self::FishingGround => 2,
            Self::OceanMonument => 3,
            Self::Shipwreck => 4,
            Self::Harbor => 5,
            Self::Lighthouse => 6,
            Self::Mineshaft => 7,
            Self::MiningCamp => 8,
            Self::HuntingGround => 9,
            Self::RangerCamp => 10,
            Self::AncientGrove => 11,
            Self::DesertTemple => 12,
            Self::Oasis => 13,
            Self::SwampHut => 14,
            Self::MountainPass => 15,
            Self::Cave => 16,
            Self::Ruins => 17,
            Self::Dungeon => 18,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SiteActivity {
    Fish,
    Mine,
    Explore,
    Trade,
    Craft,
    Quest,
    Rest,
    Hunt,
    Gather,
    Fight,
    Salvage,
    Dive,
    Farm,
    Travel,
    Loot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WaterFeature {
    None,
    River,
    Lake,
    ShallowOcean,
    DeepOcean,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SiteEnvironment {
    biome: Biome,
    water: WaterFeature,
}
impl SiteEnvironment {
    #[must_use]
    pub const fn new(biome: Biome, water: WaterFeature) -> Self {
        Self { biome, water }
    }
    #[must_use]
    pub const fn biome(self) -> Biome {
        self.biome
    }
    #[must_use]
    pub const fn water(self) -> WaterFeature {
        self.water
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SiteCandidate {
    position: TileCoord,
    environment: SiteEnvironment,
}
impl SiteCandidate {
    #[must_use]
    pub const fn new(position: TileCoord, environment: SiteEnvironment) -> Self {
        Self {
            position,
            environment,
        }
    }
    #[must_use]
    pub const fn position(self) -> TileCoord {
        self.position
    }
    #[must_use]
    pub const fn environment(self) -> SiteEnvironment {
        self.environment
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteRule {
    kind: SiteKind,
    category: SiteCategory,
    biomes: Vec<Biome>,
    water: WaterFeature,
    density: u32,
    priority: u8,
    activities: Vec<SiteActivity>,
}
impl SiteRule {
    pub fn new(
        kind: SiteKind,
        category: SiteCategory,
        biomes: Vec<Biome>,
        water: WaterFeature,
        density_per_million: u32,
        priority: u8,
        activities: Vec<SiteActivity>,
    ) -> Result<Self, SiteCatalogError> {
        if biomes.is_empty()
            || density_per_million > SCALE
            || activities.is_empty()
            || biomes
                .iter()
                .enumerate()
                .any(|(i, biome)| biomes[..i].contains(biome))
            || activities
                .iter()
                .enumerate()
                .any(|(i, activity)| activities[..i].contains(activity))
        {
            return Err(SiteCatalogError::InvalidRule(kind));
        }
        Ok(Self {
            kind,
            category,
            biomes,
            water,
            density: density_per_million,
            priority,
            activities,
        })
    }
    #[must_use]
    pub const fn kind(&self) -> SiteKind {
        self.kind
    }
    #[must_use]
    pub const fn category(&self) -> SiteCategory {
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
    pub fn activities(&self) -> &[SiteActivity] {
        &self.activities
    }

    fn matches(&self, env: SiteEnvironment) -> bool {
        self.biomes.contains(&env.biome) && self.water == env.water
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteCatalog {
    rules: Vec<SiteRule>,
}
impl SiteCatalog {
    pub fn new(mut rules: Vec<SiteRule>) -> Result<Self, SiteCatalogError> {
        rules.sort_unstable_by_key(|rule| rule.kind);
        for pair in rules.windows(2) {
            if pair[0].kind == pair[1].kind {
                return Err(SiteCatalogError::DuplicateKind(pair[0].kind));
            }
        }
        Ok(Self { rules })
    }
    /// Initial content vocabulary and provisional rarity values.
    #[must_use]
    pub fn standard() -> Self {
        use Biome::{Beach, Desert, Forest, Grassland, Mountain, Ocean, Swamp, Taiga, Tundra};
        use SiteActivity::{
            Craft, Dive, Explore, Fight, Fish, Gather, Hunt, Loot, Mine, Quest, Rest, Salvage,
            Trade, Travel,
        };
        use SiteCategory::{Built, Natural, Special};
        use SiteKind::*;
        use WaterFeature::{DeepOcean, Lake, None as Dry, River, ShallowOcean};
        let rules = vec![
            rule(
                Village,
                Built,
                vec![Grassland, Forest, Taiga, Desert],
                Dry,
                2_000,
                10,
                vec![Trade, Quest, Craft, Rest],
            ),
            rule(
                FishingGround,
                Natural,
                vec![Grassland, Forest, Taiga, Tundra, Swamp],
                River,
                80_000,
                20,
                vec![Fish, Trade],
            ),
            rule(
                OceanMonument,
                Special,
                vec![Ocean],
                DeepOcean,
                350,
                50,
                vec![Dive, Explore, Fight, Loot],
            ),
            rule(
                Shipwreck,
                Special,
                vec![Ocean],
                DeepOcean,
                2_000,
                40,
                vec![Dive, Salvage, Loot],
            ),
            rule(
                Harbor,
                Built,
                vec![Beach],
                ShallowOcean,
                8_000,
                30,
                vec![Trade, Fish, Salvage],
            ),
            rule(
                Lighthouse,
                Built,
                vec![Beach],
                ShallowOcean,
                2_000,
                25,
                vec![Explore, Rest, Travel],
            ),
            rule(
                Mineshaft,
                Special,
                vec![Mountain],
                Dry,
                5_000,
                30,
                vec![Mine, Explore, Fight, Loot],
            ),
            rule(
                MiningCamp,
                Built,
                vec![Mountain],
                Dry,
                8_000,
                20,
                vec![Trade, Craft, Rest],
            ),
            rule(
                HuntingGround,
                Natural,
                vec![Forest, Taiga, Tundra, Grassland],
                Dry,
                55_000,
                10,
                vec![Hunt, Gather],
            ),
            rule(
                RangerCamp,
                Built,
                vec![Forest, Taiga, Tundra],
                Dry,
                3_000,
                20,
                vec![Hunt, Rest, Craft, Quest],
            ),
            rule(
                AncientGrove,
                Special,
                vec![Forest],
                Dry,
                1_000,
                30,
                vec![Explore, Gather, Quest],
            ),
            rule(
                DesertTemple,
                Special,
                vec![Desert],
                Dry,
                1_500,
                35,
                vec![Explore, Fight, Loot],
            ),
            rule(
                Oasis,
                Natural,
                vec![Desert],
                Lake,
                12_000,
                25,
                vec![Rest, Gather, Trade, Fish],
            ),
            rule(
                SwampHut,
                Built,
                vec![Swamp],
                Dry,
                2_000,
                25,
                vec![Quest, Craft, Explore],
            ),
            rule(
                MountainPass,
                Natural,
                vec![Mountain],
                Dry,
                20_000,
                15,
                vec![Travel, Explore],
            ),
            rule(
                Cave,
                Natural,
                vec![Mountain, Forest, Taiga, Desert, Tundra],
                Dry,
                12_000,
                12,
                vec![Explore, Mine, Fight],
            ),
            rule(
                Ruins,
                Special,
                vec![Grassland, Forest, Desert, Swamp, Taiga],
                Dry,
                3_000,
                22,
                vec![Explore, Loot, Quest],
            ),
            rule(
                Dungeon,
                Special,
                vec![Mountain, Forest, Desert, Swamp, Tundra],
                Dry,
                900,
                45,
                vec![Explore, Fight, Loot],
            ),
        ];
        Self::new(rules).expect("built-in site catalog is valid")
    }
    #[must_use]
    pub fn rules(&self) -> &[SiteRule] {
        &self.rules
    }
}
fn rule(
    kind: SiteKind,
    category: SiteCategory,
    biomes: Vec<Biome>,
    water: WaterFeature,
    density: u32,
    priority: u8,
    activities: Vec<SiteActivity>,
) -> SiteRule {
    SiteRule::new(kind, category, biomes, water, density, priority, activities)
        .expect("built-in site rule is valid")
}

/// Collision-free structured identity within a world; not a display name.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WorldSiteId {
    seed: WorldSeed,
    kind: SiteKind,
    position: TileCoord,
}
impl WorldSiteId {
    #[must_use]
    pub const fn seed(self) -> WorldSeed {
        self.seed
    }
    #[must_use]
    pub const fn kind(self) -> SiteKind {
        self.kind
    }
    #[must_use]
    pub const fn position(self) -> TileCoord {
        self.position
    }
}

/// Immutable generated site descriptor. Mutable gameplay state is stored separately.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldSite {
    id: WorldSiteId,
    category: SiteCategory,
    environment: SiteEnvironment,
    activities: Vec<SiteActivity>,
}
impl WorldSite {
    #[must_use]
    pub const fn id(&self) -> WorldSiteId {
        self.id
    }
    #[must_use]
    pub const fn kind(&self) -> SiteKind {
        self.id.kind
    }
    #[must_use]
    pub const fn category(&self) -> SiteCategory {
        self.category
    }
    #[must_use]
    pub const fn environment(&self) -> SiteEnvironment {
        self.environment
    }
    #[must_use]
    pub const fn position(&self) -> TileCoord {
        self.id.position
    }
    #[must_use]
    pub fn activities(&self) -> &[SiteActivity] {
        &self.activities
    }
}

/// Consolidated, deterministic view of the generated sites in one chunk.
///
/// This is the natural starting overview for a player at a chunk location.
/// Individual sites retain their own activity lists; activities() provides
/// the deduplicated set available somewhere in this chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldOverview {
    chunk: ChunkCoord,
    sites: Vec<WorldSite>,
}

impl WorldOverview {
    #[must_use]
    pub const fn chunk(&self) -> ChunkCoord {
        self.chunk
    }

    #[must_use]
    pub fn sites(&self) -> &[WorldSite] {
        &self.sites
    }

    #[must_use]
    pub fn activities(&self) -> Vec<SiteActivity> {
        let mut activities = BTreeSet::new();
        for site in &self.sites {
            activities.extend(site.activities().iter().copied());
        }
        activities.into_iter().collect()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SiteCatalogError {
    InvalidRule(SiteKind),
    DuplicateKind(SiteKind),
    CandidateOutsideChunk(TileCoord),
    DuplicateCandidate(TileCoord),
}
impl fmt::Display for SiteCatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule(kind) => write!(f, "site rule for {kind:?} is invalid"),
            Self::DuplicateKind(kind) => write!(f, "site kind {kind:?} has multiple rules"),
            Self::CandidateOutsideChunk(p) => write!(
                f,
                "site candidate ({}, {}) is outside the generated chunk",
                p.x, p.y
            ),
            Self::DuplicateCandidate(p) => {
                write!(f, "multiple site candidates occupy ({}, {})", p.x, p.y)
            }
        }
    }
}
impl Error for SiteCatalogError {}

#[derive(Clone, Debug)]
pub struct SiteGenerator {
    seed: WorldSeed,
    catalog: SiteCatalog,
}
impl SiteGenerator {
    #[must_use]
    pub const fn new(seed: WorldSeed, catalog: SiteCatalog) -> Self {
        Self { seed, catalog }
    }

    /// Selects at most one site per environment candidate in row-major order.
    /// Candidates must be derived from actual terrain and hydrology samples.
    pub fn generate_chunk(
        &self,
        coord: ChunkCoord,
        candidates: &[SiteCandidate],
    ) -> Result<Vec<WorldSite>, SiteCatalogError> {
        let mut candidates = candidates.to_vec();
        candidates.sort_unstable_by_key(|c| (c.position.y, c.position.x));
        for candidate in &candidates {
            if candidate.position.to_chunk().0 != coord {
                return Err(SiteCatalogError::CandidateOutsideChunk(candidate.position));
            }
        }
        for pair in candidates.windows(2) {
            if pair[0].position == pair[1].position {
                return Err(SiteCatalogError::DuplicateCandidate(pair[0].position));
            }
        }
        let mut sites = Vec::new();
        for candidate in candidates {
            let selected = self
                .catalog
                .rules
                .iter()
                .filter(|rule| rule.matches(candidate.environment))
                .filter(|rule| {
                    passes_density(
                        hash_site(self.seed, candidate.position, rule.kind),
                        rule.density,
                    )
                })
                .max_by(|a, b| {
                    a.priority
                        .cmp(&b.priority)
                        .then_with(|| b.kind.cmp(&a.kind))
                });
            if let Some(rule) = selected {
                sites.push(WorldSite {
                    id: WorldSiteId {
                        seed: self.seed,
                        kind: rule.kind,
                        position: candidate.position,
                    },
                    category: rule.category,
                    environment: candidate.environment,
                    activities: rule.activities.clone(),
                });
            }
        }
        Ok(sites)
    }

    /// Generates the consolidated chunk-level view used by location overviews.
    pub fn generate_overview(
        &self,
        coord: ChunkCoord,
        candidates: &[SiteCandidate],
    ) -> Result<WorldOverview, SiteCatalogError> {
        Ok(WorldOverview {
            chunk: coord,
            sites: self.generate_chunk(coord, candidates)?,
        })
    }
}
fn hash_site(seed: WorldSeed, p: TileCoord, kind: SiteKind) -> u64 {
    let mut value = mix64(seed.value() ^ STREAM);
    value = mix64(value ^ p.x as u64);
    value = mix64(value ^ (p.y as u64).rotate_left(29));
    value = mix64(value ^ u64::from(kind.stable_code()).rotate_left(47));
    mix64(value ^ u64::from(SITE_PLACEMENT_VERSION))
}
fn passes_density(hash: u64, density: u32) -> bool {
    u128::from(hash) * u128::from(SCALE) < u128::from(density) * (u128::from(u64::MAX) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate(x: i64, y: i64, biome: Biome, water: WaterFeature) -> SiteCandidate {
        SiteCandidate::new(TileCoord::new(x, y), SiteEnvironment::new(biome, water))
    }
    fn only_rule(kind: SiteKind, biome: Biome, water: WaterFeature) -> SiteGenerator {
        let rule = SiteRule::new(
            kind,
            SiteCategory::Special,
            vec![biome],
            water,
            SCALE,
            1,
            vec![SiteActivity::Explore],
        )
        .unwrap();
        SiteGenerator::new(WorldSeed::new(5), SiteCatalog::new(vec![rule]).unwrap())
    }

    #[test]
    fn ocean_monuments_require_deep_ocean() {
        let generator = only_rule(
            SiteKind::OceanMonument,
            Biome::Ocean,
            WaterFeature::DeepOcean,
        );
        let sites = generator
            .generate_chunk(
                ChunkCoord::new(0, 0),
                &[
                    candidate(1, 1, Biome::Ocean, WaterFeature::DeepOcean),
                    candidate(2, 1, Biome::Ocean, WaterFeature::ShallowOcean),
                ],
            )
            .unwrap();
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].position(), TileCoord::new(1, 1));
        assert_eq!(sites[0].kind(), SiteKind::OceanMonument);
    }

    #[test]
    fn river_fishing_sites_require_river_hydrology() {
        let generator = only_rule(SiteKind::FishingGround, Biome::Forest, WaterFeature::River);
        let sites = generator
            .generate_chunk(
                ChunkCoord::new(0, 0),
                &[
                    candidate(1, 1, Biome::Forest, WaterFeature::River),
                    candidate(2, 1, Biome::Forest, WaterFeature::None),
                ],
            )
            .unwrap();
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].position(), TileCoord::new(1, 1));
    }

    #[test]
    fn candidate_order_does_not_change_results_and_ids_are_stable() {
        let generator = SiteGenerator::new(WorldSeed::new(42), SiteCatalog::standard());
        let candidates = [
            candidate(9, 8, Biome::Forest, WaterFeature::River),
            candidate(2, 3, Biome::Ocean, WaterFeature::DeepOcean),
            candidate(7, 6, Biome::Mountain, WaterFeature::None),
        ];
        let mut reversed = candidates;
        reversed.reverse();
        let first = generator
            .generate_chunk(ChunkCoord::new(0, 0), &candidates)
            .unwrap();
        let second = generator
            .generate_chunk(ChunkCoord::new(0, 0), &reversed)
            .unwrap();
        assert_eq!(first, second);
        assert!(
            first
                .iter()
                .all(|site| site.id().seed() == WorldSeed::new(42))
        );
    }

    #[test]
    fn rejects_out_of_chunk_and_duplicate_candidates() {
        let generator = SiteGenerator::new(WorldSeed::new(1), SiteCatalog::standard());
        assert_eq!(
            generator.generate_chunk(
                ChunkCoord::new(0, 0),
                &[candidate(-1, 0, Biome::Forest, WaterFeature::None)]
            ),
            Err(SiteCatalogError::CandidateOutsideChunk(TileCoord::new(
                -1, 0
            )))
        );
        let point = candidate(1, 1, Biome::Forest, WaterFeature::None);
        assert_eq!(
            generator.generate_chunk(ChunkCoord::new(0, 0), &[point, point]),
            Err(SiteCatalogError::DuplicateCandidate(TileCoord::new(1, 1)))
        );
    }

    #[test]
    fn rejects_invalid_and_duplicate_rules() {
        assert!(matches!(
            SiteRule::new(
                SiteKind::Village,
                SiteCategory::Built,
                vec![],
                WaterFeature::None,
                1,
                1,
                vec![SiteActivity::Trade]
            ),
            Err(SiteCatalogError::InvalidRule(SiteKind::Village))
        ));
        let rule = SiteRule::new(
            SiteKind::Village,
            SiteCategory::Built,
            vec![Biome::Grassland],
            WaterFeature::None,
            1,
            1,
            vec![SiteActivity::Trade],
        )
        .unwrap();
        assert_eq!(
            SiteCatalog::new(vec![rule.clone(), rule]),
            Err(SiteCatalogError::DuplicateKind(SiteKind::Village))
        );
    }

    #[test]
    fn overview_lists_all_sites_and_deduplicates_available_activities() {
        let village = SiteRule::new(
            SiteKind::Village,
            SiteCategory::Built,
            vec![Biome::Forest],
            WaterFeature::None,
            SCALE,
            1,
            vec![SiteActivity::Trade, SiteActivity::Quest],
        )
        .unwrap();
        let fishing = SiteRule::new(
            SiteKind::FishingGround,
            SiteCategory::Natural,
            vec![Biome::Forest],
            WaterFeature::River,
            SCALE,
            1,
            vec![SiteActivity::Fish, SiteActivity::Trade],
        )
        .unwrap();
        let generator = SiteGenerator::new(
            WorldSeed::new(77),
            SiteCatalog::new(vec![village, fishing]).unwrap(),
        );
        let overview = generator
            .generate_overview(
                ChunkCoord::new(0, 0),
                &[
                    candidate(2, 3, Biome::Forest, WaterFeature::None),
                    candidate(8, 9, Biome::Forest, WaterFeature::River),
                ],
            )
            .unwrap();

        assert_eq!(overview.chunk(), ChunkCoord::new(0, 0));
        assert_eq!(overview.sites().len(), 2);
        assert_eq!(
            overview.activities(),
            vec![SiteActivity::Fish, SiteActivity::Trade, SiteActivity::Quest]
        );
    }

    #[test]
    fn standard_catalog_covers_built_natural_and_special_sites() {
        let catalog = SiteCatalog::standard();
        assert!(
            catalog
                .rules
                .iter()
                .any(|r| r.category == SiteCategory::Built)
        );
        assert!(
            catalog
                .rules
                .iter()
                .any(|r| r.category == SiteCategory::Natural)
        );
        assert!(
            catalog
                .rules
                .iter()
                .any(|r| r.category == SiteCategory::Special)
        );
        assert!(
            catalog
                .rules
                .iter()
                .any(|r| r.kind == SiteKind::OceanMonument)
        );
        assert!(
            catalog
                .rules
                .iter()
                .any(|r| r.kind == SiteKind::FishingGround)
        );
    }
}
