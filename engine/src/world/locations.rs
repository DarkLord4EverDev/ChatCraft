//! Unified, deterministic generation of meaningful world locations.
//!
//! A location is a logical destination, not a rendered structure. Its
//! components describe gameplay areas and roles; visual layouts can be added
//! independently later. Candidate input must include a one-chunk halo so
//! spacing decisions are identical on both sides of chunk boundaries.

use super::generator::{Biome, random::mix64};
use super::sites::{SiteActivity, SiteCandidate, SiteEnvironment, WaterFeature};
use super::{ChunkCoord, TileCoord, WorldSeed};
use std::{collections::BTreeSet, error::Error, fmt};

pub const LOCATION_PLACEMENT_VERSION: u32 = 1;
const STREAM: u64 = 0x4C4F_4341_5449_4F4E;
const SCALE: u32 = 1_000_000;
const MAX_SPACING_TILES: u16 = 64;

/// Broad gameplay role of a location.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LocationCategory {
    Settlement,
    Industry,
    Maritime,
    Landmark,
    Dungeon,
    Wilderness,
    Natural,
}

/// Canonical location vocabulary. These are destinations or meaningful
/// geographical features, not individual buildings or rendered pieces.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LocationKind {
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
    Oasis,
    SwampHut,
    AncientRuins,
    Dungeon,
    Cave,
    AncientGrove,
    OceanMonument,
    Shipwreck,
    UnderwaterRuins,
    Harbor,
    Lighthouse,
    FishingVillage,
    FishingGround,
    HuntingGround,
    MountainPass,
    RiverFishingCamp,
    RiverDock,
}

impl LocationKind {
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
            Self::Oasis => 12,
            Self::SwampHut => 13,
            Self::AncientRuins => 14,
            Self::Dungeon => 15,
            Self::Cave => 16,
            Self::AncientGrove => 17,
            Self::OceanMonument => 18,
            Self::Shipwreck => 19,
            Self::UnderwaterRuins => 20,
            Self::Harbor => 21,
            Self::Lighthouse => 22,
            Self::FishingVillage => 23,
            Self::FishingGround => 24,
            Self::HuntingGround => 25,
            Self::MountainPass => 26,
            Self::RiverFishingCamp => 27,
            Self::RiverDock => 28,
        }
    }
}

/// Logical area or service provided by a location. These are not tile layouts.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LocationComponent {
    Residential,
    Agriculture,
    Trade,
    Crafting,
    Industry,
    Storage,
    Fishing,
    Hunting,
    Gathering,
    Travel,
    Exploration,
    Defense,
    Worship,
    Recreation,
    Salvage,
    Diving,
    Mining,
    Questing,
    Rest,
}

/// A logical 2D extent reserved by a location. It does not describe artwork.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocationFootprint {
    width: u8,
    height: u8,
}

impl LocationFootprint {
    pub fn new(width: u8, height: u8) -> Result<Self, LocationCatalogError> {
        if width == 0 || height == 0 || width > 64 || height > 64 {
            return Err(LocationCatalogError::InvalidFootprint);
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

/// Rules for where and how often a location may be generated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationRule {
    kind: LocationKind,
    category: LocationCategory,
    biomes: Vec<Biome>,
    water: WaterFeature,
    density: u32,
    priority: u8,
    minimum_spacing: u16,
    footprint: LocationFootprint,
    activities: Vec<SiteActivity>,
    components: Vec<LocationComponent>,
}

impl LocationRule {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        kind: LocationKind,
        category: LocationCategory,
        biomes: Vec<Biome>,
        water: WaterFeature,
        density_per_million: u32,
        priority: u8,
        minimum_spacing_tiles: u16,
        footprint: LocationFootprint,
        activities: Vec<SiteActivity>,
        components: Vec<LocationComponent>,
    ) -> Result<Self, LocationCatalogError> {
        if biomes.is_empty()
            || density_per_million > SCALE
            || activities.is_empty()
            || components.is_empty()
            || minimum_spacing_tiles > MAX_SPACING_TILES
            || has_duplicates(&biomes)
            || has_duplicates(&activities)
            || has_duplicates(&components)
        {
            return Err(LocationCatalogError::InvalidRule(kind));
        }
        Ok(Self {
            kind,
            category,
            biomes,
            water,
            density: density_per_million,
            priority,
            minimum_spacing: minimum_spacing_tiles,
            footprint,
            activities,
            components,
        })
    }

    #[must_use]
    pub const fn kind(&self) -> LocationKind {
        self.kind
    }

    #[must_use]
    pub const fn category(&self) -> LocationCategory {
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
    pub const fn minimum_spacing_tiles(&self) -> u16 {
        self.minimum_spacing
    }

    #[must_use]
    pub const fn footprint(&self) -> LocationFootprint {
        self.footprint
    }

    #[must_use]
    pub fn activities(&self) -> &[SiteActivity] {
        &self.activities
    }

    #[must_use]
    pub fn components(&self) -> &[LocationComponent] {
        &self.components
    }

    fn matches(&self, environment: SiteEnvironment) -> bool {
        self.biomes.contains(&environment.biome()) && self.water == environment.water()
    }
}

fn has_duplicates<T: Eq>(values: &[T]) -> bool {
    values
        .iter()
        .enumerate()
        .any(|(index, value)| values[..index].contains(value))
}

/// Validated, stable catalog of location-generation rules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationCatalog {
    rules: Vec<LocationRule>,
}

impl LocationCatalog {
    pub fn new(mut rules: Vec<LocationRule>) -> Result<Self, LocationCatalogError> {
        rules.sort_unstable_by_key(|rule| rule.kind);
        for pair in rules.windows(2) {
            if pair[0].kind == pair[1].kind {
                return Err(LocationCatalogError::DuplicateKind(pair[0].kind));
            }
        }
        Ok(Self { rules })
    }

    /// Initial location vocabulary. Densities and spacing are tuning defaults.
    #[must_use]
    pub fn standard() -> Self {
        use Biome::{Beach, Desert, Forest, Grassland, Mountain, Ocean, Swamp, Taiga, Tundra};
        use LocationCategory::{Industry, Landmark, Maritime, Natural, Settlement, Wilderness};
        use LocationComponent as C;
        use LocationKind::*;
        use SiteActivity as A;
        use WaterFeature::{DeepOcean, Lake, None as Dry, River, ShallowOcean};
        let rules = vec![
            location_rule(
                Village,
                Settlement,
                vec![Grassland, Forest, Taiga, Desert],
                Dry,
                1_500,
                30,
                64,
                (24, 24),
                vec![A::Trade, A::Quest, A::Craft, A::Rest],
                vec![
                    C::Residential,
                    C::Trade,
                    C::Agriculture,
                    C::Crafting,
                    C::Rest,
                ],
            ),
            location_rule(
                Hamlet,
                Settlement,
                vec![Grassland, Forest, Taiga, Tundra],
                Dry,
                3_500,
                20,
                48,
                (16, 16),
                vec![A::Trade, A::Rest, A::Craft],
                vec![C::Residential, C::Trade, C::Crafting, C::Rest],
            ),
            location_rule(
                Farmstead,
                Settlement,
                vec![Grassland, Forest],
                Dry,
                8_000,
                10,
                24,
                (12, 12),
                vec![A::Farm, A::Gather, A::Trade],
                vec![C::Residential, C::Agriculture, C::Storage],
            ),
            location_rule(
                Ranch,
                Settlement,
                vec![Grassland, Taiga],
                Dry,
                3_000,
                12,
                32,
                (14, 14),
                vec![A::Farm, A::Trade],
                vec![C::Residential, C::Agriculture, C::Storage],
            ),
            location_rule(
                LumberCamp,
                Industry,
                vec![Forest, Taiga],
                Dry,
                4_000,
                14,
                32,
                (12, 12),
                vec![A::Gather, A::Craft, A::Trade],
                vec![C::Industry, C::Storage, C::Residential],
            ),
            location_rule(
                RangerOutpost,
                Wilderness,
                vec![Forest, Taiga, Tundra],
                Dry,
                2_000,
                18,
                40,
                (10, 10),
                vec![A::Hunt, A::Rest, A::Quest],
                vec![C::Residential, C::Defense, C::Hunting, C::Rest],
            ),
            location_rule(
                MiningCamp,
                Industry,
                vec![Mountain],
                Dry,
                5_000,
                22,
                40,
                (14, 14),
                vec![A::Mine, A::Craft, A::Trade],
                vec![C::Industry, C::Mining, C::Storage, C::Residential],
            ),
            location_rule(
                Quarry,
                Industry,
                vec![Mountain],
                Dry,
                2_500,
                16,
                32,
                (12, 12),
                vec![A::Mine, A::Gather],
                vec![C::Industry, C::Mining, C::Storage],
            ),
            location_rule(
                MountainFortress,
                Landmark,
                vec![Mountain],
                Dry,
                500,
                45,
                64,
                (28, 28),
                vec![A::Explore, A::Fight, A::Rest],
                vec![C::Defense, C::Residential, C::Storage],
            ),
            location_rule(
                Watchtower,
                Wilderness,
                vec![Grassland, Forest, Taiga, Tundra, Mountain],
                Dry,
                1_500,
                15,
                40,
                (8, 8),
                vec![A::Explore, A::Travel],
                vec![C::Defense, C::Travel],
            ),
            location_rule(
                DesertTemple,
                Landmark,
                vec![Desert],
                Dry,
                1_200,
                40,
                64,
                (20, 20),
                vec![A::Explore, A::Fight, A::Loot],
                vec![C::Worship, C::Exploration],
            ),
            location_rule(
                Oasis,
                Natural,
                vec![Desert],
                Lake,
                8_000,
                35,
                48,
                (16, 16),
                vec![A::Rest, A::Gather, A::Trade, A::Fish],
                vec![C::Recreation, C::Gathering, C::Fishing, C::Rest],
            ),
            location_rule(
                SwampHut,
                Wilderness,
                vec![Swamp],
                Dry,
                2_000,
                25,
                32,
                (8, 8),
                vec![A::Quest, A::Craft, A::Explore],
                vec![C::Residential, C::Crafting, C::Questing],
            ),
            location_rule(
                AncientRuins,
                Landmark,
                vec![Grassland, Forest, Desert, Swamp, Taiga],
                Dry,
                2_500,
                28,
                48,
                (18, 18),
                vec![A::Explore, A::Loot, A::Quest],
                vec![C::Exploration, C::Worship],
            ),
            location_rule(
                Dungeon,
                Landmark,
                vec![Mountain, Forest, Desert, Swamp, Tundra],
                Dry,
                700,
                50,
                64,
                (12, 12),
                vec![A::Explore, A::Fight, A::Loot],
                vec![C::Exploration, C::Defense],
            ),
            location_rule(
                Cave,
                Natural,
                vec![Mountain, Forest, Taiga, Desert, Tundra],
                Dry,
                8_000,
                18,
                24,
                (10, 10),
                vec![A::Explore, A::Mine, A::Fight],
                vec![C::Exploration, C::Mining],
            ),
            location_rule(
                AncientGrove,
                Natural,
                vec![Forest],
                Dry,
                1_000,
                30,
                48,
                (16, 16),
                vec![A::Explore, A::Gather, A::Quest],
                vec![C::Gathering, C::Recreation, C::Worship],
            ),
            location_rule(
                OceanMonument,
                Landmark,
                vec![Ocean],
                DeepOcean,
                350,
                50,
                64,
                (28, 28),
                vec![A::Dive, A::Explore, A::Fight, A::Loot],
                vec![C::Diving, C::Exploration],
            ),
            location_rule(
                Shipwreck,
                Maritime,
                vec![Ocean],
                DeepOcean,
                1_500,
                35,
                48,
                (12, 18),
                vec![A::Dive, A::Salvage, A::Loot],
                vec![C::Diving, C::Salvage, C::Storage],
            ),
            location_rule(
                UnderwaterRuins,
                Maritime,
                vec![Ocean],
                ShallowOcean,
                1_200,
                30,
                40,
                (12, 12),
                vec![A::Dive, A::Explore, A::Loot],
                vec![C::Diving, C::Exploration],
            ),
            location_rule(
                Harbor,
                Maritime,
                vec![Beach],
                ShallowOcean,
                4_000,
                35,
                64,
                (24, 16),
                vec![A::Trade, A::Fish, A::Salvage],
                vec![C::Trade, C::Fishing, C::Storage, C::Travel],
            ),
            location_rule(
                Lighthouse,
                Maritime,
                vec![Beach],
                ShallowOcean,
                1_200,
                28,
                40,
                (8, 8),
                vec![A::Explore, A::Rest, A::Travel],
                vec![C::Travel, C::Rest],
            ),
            location_rule(
                FishingVillage,
                Settlement,
                vec![Grassland, Forest, Taiga, Swamp],
                River,
                2_500,
                26,
                48,
                (18, 18),
                vec![A::Fish, A::Trade, A::Rest],
                vec![C::Residential, C::Fishing, C::Trade, C::Storage],
            ),
            location_rule(
                FishingGround,
                Natural,
                vec![Grassland, Forest, Taiga, Tundra, Swamp],
                River,
                35_000,
                12,
                24,
                (8, 8),
                vec![A::Fish, A::Gather],
                vec![C::Fishing, C::Gathering],
            ),
            location_rule(
                HuntingGround,
                Natural,
                vec![Forest, Taiga, Tundra, Grassland],
                Dry,
                30_000,
                10,
                24,
                (12, 12),
                vec![A::Hunt, A::Gather],
                vec![C::Hunting, C::Gathering],
            ),
            location_rule(
                MountainPass,
                Natural,
                vec![Mountain],
                Dry,
                12_000,
                18,
                32,
                (12, 8),
                vec![A::Travel, A::Explore],
                vec![C::Travel, C::Exploration],
            ),
            location_rule(
                RiverFishingCamp,
                Wilderness,
                vec![Grassland, Forest, Taiga, Tundra, Swamp],
                River,
                10_000,
                15,
                32,
                (10, 10),
                vec![A::Fish, A::Rest],
                vec![C::Fishing, C::Rest, C::Storage],
            ),
            location_rule(
                RiverDock,
                Maritime,
                vec![Grassland, Forest, Taiga, Swamp],
                River,
                5_000,
                20,
                40,
                (8, 12),
                vec![A::Travel, A::Trade, A::Fish],
                vec![C::Travel, C::Trade, C::Fishing],
            ),
        ];
        Self::new(rules).expect("built-in location catalog is valid")
    }

    #[must_use]
    pub fn rules(&self) -> &[LocationRule] {
        &self.rules
    }
}

#[allow(clippy::too_many_arguments)]
fn location_rule(
    kind: LocationKind,
    category: LocationCategory,
    biomes: Vec<Biome>,
    water: WaterFeature,
    density: u32,
    priority: u8,
    spacing: u16,
    footprint: (u8, u8),
    activities: Vec<SiteActivity>,
    components: Vec<LocationComponent>,
) -> LocationRule {
    LocationRule::new(
        kind,
        category,
        biomes,
        water,
        density,
        priority,
        spacing,
        LocationFootprint::new(footprint.0, footprint.1).expect("built-in footprint is valid"),
        activities,
        components,
    )
    .expect("built-in location rule is valid")
}

/// Stable identity of a generated location.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WorldLocationId {
    seed: WorldSeed,
    kind: LocationKind,
    position: TileCoord,
}

impl WorldLocationId {
    #[must_use]
    pub const fn seed(self) -> WorldSeed {
        self.seed
    }
    #[must_use]
    pub const fn kind(self) -> LocationKind {
        self.kind
    }
    #[must_use]
    pub const fn position(self) -> TileCoord {
        self.position
    }
}

/// Immutable logical description of a meaningful place in the world.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldLocation {
    id: WorldLocationId,
    category: LocationCategory,
    environment: SiteEnvironment,
    footprint: LocationFootprint,
    activities: Vec<SiteActivity>,
    components: Vec<LocationComponent>,
}

impl WorldLocation {
    #[must_use]
    pub const fn id(&self) -> WorldLocationId {
        self.id
    }
    #[must_use]
    pub const fn kind(&self) -> LocationKind {
        self.id.kind
    }
    #[must_use]
    pub const fn category(&self) -> LocationCategory {
        self.category
    }
    #[must_use]
    pub const fn position(&self) -> TileCoord {
        self.id.position
    }
    #[must_use]
    pub const fn environment(&self) -> SiteEnvironment {
        self.environment
    }
    #[must_use]
    pub const fn footprint(&self) -> LocationFootprint {
        self.footprint
    }
    #[must_use]
    pub fn activities(&self) -> &[SiteActivity] {
        &self.activities
    }
    #[must_use]
    pub fn components(&self) -> &[LocationComponent] {
        &self.components
    }
}

/// Canonical generated-location summary for one chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldLocationOverview {
    chunk: ChunkCoord,
    locations: Vec<WorldLocation>,
}

impl WorldLocationOverview {
    #[must_use]
    pub const fn chunk(&self) -> ChunkCoord {
        self.chunk
    }
    #[must_use]
    pub fn locations(&self) -> &[WorldLocation] {
        &self.locations
    }
    #[must_use]
    pub fn activities(&self) -> Vec<SiteActivity> {
        let mut activities = BTreeSet::new();
        for location in &self.locations {
            activities.extend(location.activities().iter().copied());
        }
        activities.into_iter().collect()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocationCatalogError {
    InvalidRule(LocationKind),
    InvalidFootprint,
    DuplicateKind(LocationKind),
    DuplicateCandidate(TileCoord),
    CandidateOutsideHalo(TileCoord),
}

impl fmt::Display for LocationCatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule(kind) => write!(formatter, "location rule for {kind:?} is invalid"),
            Self::InvalidFootprint => {
                formatter.write_str("location footprint must be between 1 and 64 tiles")
            }
            Self::DuplicateKind(kind) => {
                write!(formatter, "location kind {kind:?} has multiple rules")
            }
            Self::DuplicateCandidate(position) => write!(
                formatter,
                "duplicate location candidate at ({}, {})",
                position.x, position.y
            ),
            Self::CandidateOutsideHalo(position) => write!(
                formatter,
                "location candidate at ({}, {}) is outside the requested chunk's one-chunk halo",
                position.x, position.y
            ),
        }
    }
}
impl Error for LocationCatalogError {}

#[derive(Clone, Debug)]
pub struct LocationGenerator {
    seed: WorldSeed,
    catalog: LocationCatalog,
}

impl LocationGenerator {
    #[must_use]
    pub const fn new(seed: WorldSeed, catalog: LocationCatalog) -> Self {
        Self { seed, catalog }
    }

    /// Generates locations owned by `coord`.
    ///
    /// `candidates` must contain the requested chunk and its surrounding
    /// one-chunk halo. Halo candidates participate in spacing decisions but
    /// are never emitted by this chunk. This makes boundary decisions
    /// independent of chunk request order.
    pub fn generate_chunk(
        &self,
        coord: ChunkCoord,
        candidates: &[SiteCandidate],
    ) -> Result<Vec<WorldLocation>, LocationCatalogError> {
        let mut candidates = candidates.to_vec();
        candidates
            .sort_unstable_by_key(|candidate| (candidate.position().y, candidate.position().x));

        let mut seen = BTreeSet::new();
        for candidate in &candidates {
            let position = candidate.position();
            let owner = position.to_chunk().0;
            if (i128::from(owner.x) - i128::from(coord.x)).abs() > 1
                || (i128::from(owner.y) - i128::from(coord.y)).abs() > 1
            {
                return Err(LocationCatalogError::CandidateOutsideHalo(position));
            }
            if !seen.insert(position) {
                return Err(LocationCatalogError::DuplicateCandidate(position));
            }
        }

        let mut proposed = Vec::new();
        for candidate in candidates {
            let selected = self
                .catalog
                .rules
                .iter()
                .filter(|rule| rule.matches(candidate.environment()))
                .filter(|rule| {
                    passes_density(
                        hash_location(self.seed, candidate.position(), rule.kind),
                        rule.density,
                    )
                })
                .max_by(|a, b| {
                    a.priority
                        .cmp(&b.priority)
                        .then_with(|| b.kind.cmp(&a.kind))
                });
            if let Some(rule) = selected {
                let location = WorldLocation {
                    id: WorldLocationId {
                        seed: self.seed,
                        kind: rule.kind,
                        position: candidate.position(),
                    },
                    category: rule.category,
                    environment: candidate.environment(),
                    footprint: rule.footprint,
                    activities: rule.activities.clone(),
                    components: rule.components.clone(),
                };
                proposed.push(ProposedLocation {
                    location,
                    spacing: rule.minimum_spacing,
                    rank: hash_location(self.seed, candidate.position(), rule.kind),
                });
            }
        }

        // A seed-derived global ordering makes the spacing winner independent
        // of candidate enumeration and chunk generation order.
        proposed.sort_unstable_by_key(|item| {
            (
                item.rank,
                item.location.position().y,
                item.location.position().x,
                item.location.kind().stable_code(),
            )
        });

        // Resolve each candidate against every better-ranked proposal in
        // its neighborhood, not only previously accepted proposals. This
        // keeps the decision local: a chain of conflicts cannot make a
        // distant candidate outside the halo affect this chunk.
        let accepted: Vec<_> = proposed
            .iter()
            .enumerate()
            .filter(|(index, candidate)| {
                !proposed.iter().enumerate().any(|(other_index, other)| {
                    if *index == other_index || !proposal_precedes(other, candidate) {
                        return false;
                    }
                    let spacing = i128::from(candidate.spacing.max(other.spacing));
                    distance_squared(candidate.location.position(), other.location.position())
                        < spacing * spacing
                })
            })
            .map(|(_, candidate)| candidate.location.clone())
            .collect();

        let mut output: Vec<_> = accepted
            .into_iter()
            .filter(|location| location.position().to_chunk().0 == coord)
            .collect();
        output.sort_unstable_by_key(|location| {
            (
                location.position().y,
                location.position().x,
                location.kind().stable_code(),
            )
        });
        Ok(output)
    }

    pub fn generate_overview(
        &self,
        coord: ChunkCoord,
        candidates: &[SiteCandidate],
    ) -> Result<WorldLocationOverview, LocationCatalogError> {
        Ok(WorldLocationOverview {
            chunk: coord,
            locations: self.generate_chunk(coord, candidates)?,
        })
    }
}

struct ProposedLocation {
    location: WorldLocation,
    spacing: u16,
    rank: u64,
}

fn proposal_precedes(a: &ProposedLocation, b: &ProposedLocation) -> bool {
    (
        a.rank,
        a.location.position().y,
        a.location.position().x,
        a.location.kind().stable_code(),
    ) < (
        b.rank,
        b.location.position().y,
        b.location.position().x,
        b.location.kind().stable_code(),
    )
}

fn distance_squared(a: TileCoord, b: TileCoord) -> i128 {
    let dx = i128::from(a.x) - i128::from(b.x);
    let dy = i128::from(a.y) - i128::from(b.y);
    dx * dx + dy * dy
}

fn hash_location(seed: WorldSeed, position: TileCoord, kind: LocationKind) -> u64 {
    let mut value = mix64(seed.value() ^ STREAM);
    value = mix64(value ^ position.x as u64);
    value = mix64(value ^ (position.y as u64).rotate_left(29));
    value = mix64(value ^ u64::from(kind.stable_code()).rotate_left(47));
    mix64(value ^ u64::from(LOCATION_PLACEMENT_VERSION))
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

    fn only_rule(spacing: u16, water: WaterFeature) -> LocationGenerator {
        let rule = LocationRule::new(
            LocationKind::FishingGround,
            LocationCategory::Natural,
            vec![Biome::Forest],
            water,
            SCALE,
            1,
            spacing,
            LocationFootprint::new(8, 8).unwrap(),
            vec![SiteActivity::Fish],
            vec![LocationComponent::Fishing],
        )
        .unwrap();
        LocationGenerator::new(
            WorldSeed::new(42),
            LocationCatalog::new(vec![rule]).unwrap(),
        )
    }

    #[test]
    fn standard_catalog_has_one_vocabulary_for_destinations_and_sites() {
        let catalog = LocationCatalog::standard();
        assert!(
            catalog
                .rules()
                .iter()
                .any(|rule| rule.kind() == LocationKind::Village)
        );
        assert!(
            catalog
                .rules()
                .iter()
                .any(|rule| rule.kind() == LocationKind::FishingGround)
        );
        assert!(
            catalog
                .rules()
                .iter()
                .any(|rule| rule.kind() == LocationKind::Harbor)
        );
        assert_eq!(catalog.rules().len(), 28);
    }

    #[test]
    fn location_requires_its_declared_environment() {
        let generator = only_rule(0, WaterFeature::River);
        let locations = generator
            .generate_chunk(
                ChunkCoord::new(0, 0),
                &[
                    candidate(4, 4, Biome::Forest, WaterFeature::River),
                    candidate(12, 4, Biome::Forest, WaterFeature::None),
                    candidate(20, 4, Biome::Desert, WaterFeature::River),
                ],
            )
            .unwrap();
        assert_eq!(locations.len(), 1);
        assert_eq!(locations[0].position(), TileCoord::new(4, 4));
    }

    #[test]
    fn spacing_is_deterministic_and_uses_halo_candidates() {
        let generator = only_rule(24, WaterFeature::None);
        let candidates = [
            candidate(60, 16, Biome::Forest, WaterFeature::None),
            candidate(68, 16, Biome::Forest, WaterFeature::None),
            candidate(92, 16, Biome::Forest, WaterFeature::None),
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
                .all(|location| location.position().to_chunk().0 == ChunkCoord::new(0, 0))
        );
    }

    #[test]
    fn halo_candidate_can_suppress_location_at_chunk_edge() {
        let generator = only_rule(24, WaterFeature::None);
        let candidates = [
            candidate(60, 16, Biome::Forest, WaterFeature::None),
            candidate(68, 16, Biome::Forest, WaterFeature::None),
        ];
        let in_left = generator
            .generate_chunk(ChunkCoord::new(0, 0), &candidates)
            .unwrap();
        let in_right = generator
            .generate_chunk(ChunkCoord::new(1, 0), &candidates)
            .unwrap();
        assert_ne!(in_left.is_empty(), in_right.is_empty());
        assert_eq!(in_left.len() + in_right.len(), 1);
    }

    #[test]
    fn rejects_candidates_outside_one_chunk_halo_and_duplicates() {
        let generator = only_rule(8, WaterFeature::None);
        assert_eq!(
            generator
                .generate_chunk(
                    ChunkCoord::new(0, 0),
                    &[candidate(128, 0, Biome::Forest, WaterFeature::None)],
                )
                .unwrap_err(),
            LocationCatalogError::CandidateOutsideHalo(TileCoord::new(128, 0)),
        );
        assert_eq!(
            generator
                .generate_chunk(
                    ChunkCoord::new(0, 0),
                    &[
                        candidate(4, 4, Biome::Forest, WaterFeature::None),
                        candidate(4, 4, Biome::Forest, WaterFeature::None),
                    ],
                )
                .unwrap_err(),
            LocationCatalogError::DuplicateCandidate(TileCoord::new(4, 4)),
        );
    }
}
