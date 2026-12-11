//! Deterministic population of resource deposits owned by world sites.

use crate::game::ResourceNodeError;
use crate::game::{
    ResourceItemMap, ResourceNode, ResourceNodeId, SiteResources, SiteResourcesError,
};
use crate::world::generator::random::mix64;
use crate::world::{ResourceKindId, SiteKind, WorldSite};
use std::error::Error;
use std::fmt;

/// Changes when deterministic site resource generation rules or hashing change.\npub const SITE_RESOURCE_GENERATOR_VERSION: u32 = 1;\n\nconst SITE_RESOURCE_STREAM: u64 = 0x5349_5445_5253_4F55;
const DEPOSIT_COUNT_DOMAIN: u64 = 0x4445_504F_5349_5443;
const DEPOSIT_UNITS_DOMAIN: u64 = 0x4445_504F_5349_5455;
const MAX_DEPOSITS_PER_RULE: u32 = 4_096;

/// Stable resource-kind identifiers used by the standard site resource catalog.
pub mod resource_kinds {
    use crate::world::ResourceKindId;

    pub const FISH: ResourceKindId = ResourceKindId::new(1);
    pub const IRON_ORE: ResourceKindId = ResourceKindId::new(2);
    pub const COAL: ResourceKindId = ResourceKindId::new(3);
    pub const COPPER_ORE: ResourceKindId = ResourceKindId::new(4);
    pub const GAME_MEAT: ResourceKindId = ResourceKindId::new(5);
    pub const HERB: ResourceKindId = ResourceKindId::new(6);
    pub const SALVAGE: ResourceKindId = ResourceKindId::new(7);
    pub const RELIC: ResourceKindId = ResourceKindId::new(8);
}

/// Rule for one resource kind available at a particular site kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SiteResourceRule {
    site_kind: SiteKind,
    resource_kind: ResourceKindId,
    min_deposits: u32,
    max_deposits: u32,
    min_units: u32,
    max_units: u32,
    yield_per_unit: u32,
}

impl SiteResourceRule {
    pub fn new(
        site_kind: SiteKind,
        resource_kind: ResourceKindId,
        min_deposits: u32,
        max_deposits: u32,
        min_units: u32,
        max_units: u32,
        yield_per_unit: u32,
    ) -> Result<Self, SiteResourceCatalogError> {
        if min_deposits == 0
            || min_deposits > max_deposits
            || max_deposits > MAX_DEPOSITS_PER_RULE
            || min_units == 0
            || min_units > max_units
            || yield_per_unit == 0
        {
            return Err(SiteResourceCatalogError::InvalidRule {
                site_kind,
                resource_kind,
            });
        }

        Ok(Self {
            site_kind,
            resource_kind,
            min_deposits,
            max_deposits,
            min_units,
            max_units,
            yield_per_unit,
        })
    }

    #[must_use]
    pub const fn site_kind(self) -> SiteKind {
        self.site_kind
    }

    #[must_use]
    pub const fn resource_kind(self) -> ResourceKindId {
        self.resource_kind
    }

    #[must_use]
    pub const fn deposit_range(self) -> (u32, u32) {
        (self.min_deposits, self.max_deposits)
    }

    #[must_use]
    pub const fn unit_range(self) -> (u32, u32) {
        (self.min_units, self.max_units)
    }

    #[must_use]
    pub const fn yield_per_unit(self) -> u32 {
        self.yield_per_unit
    }
}

/// Immutable, canonical rules for the resource deposits belonging to site kinds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteResourceCatalog {
    rules: Vec<SiteResourceRule>,
}

impl SiteResourceCatalog {
    pub fn new(mut rules: Vec<SiteResourceRule>) -> Result<Self, SiteResourceCatalogError> {
        rules.sort_unstable_by_key(|rule| (rule.site_kind, rule.resource_kind));
        for pair in rules.windows(2) {
            if pair[0].site_kind == pair[1].site_kind
                && pair[0].resource_kind == pair[1].resource_kind
            {
                return Err(SiteResourceCatalogError::DuplicateRule {
                    site_kind: pair[0].site_kind,
                    resource_kind: pair[0].resource_kind,
                });
            }
        }
        Ok(Self { rules })
    }

    /// Starting site/resource associations. Item IDs remain application-owned.
    #[must_use]
    pub fn standard() -> Self {
        use self::resource_kinds::{
            COAL, COPPER_ORE, FISH, GAME_MEAT, HERB, IRON_ORE, RELIC, SALVAGE,
        };
        use SiteKind::{
            AncientGrove, FishingGround, HuntingGround, Mineshaft, Oasis, OceanMonument, Shipwreck,
        };

        let rules = vec![
            resource_rule(FishingGround, FISH, 3, 6, 3, 8, 1),
            resource_rule(Mineshaft, IRON_ORE, 2, 5, 4, 12, 1),
            resource_rule(Mineshaft, COAL, 1, 3, 4, 10, 1),
            resource_rule(Mineshaft, COPPER_ORE, 1, 2, 2, 8, 1),
            resource_rule(HuntingGround, GAME_MEAT, 1, 3, 1, 4, 1),
            resource_rule(AncientGrove, HERB, 1, 3, 2, 5, 1),
            resource_rule(Oasis, HERB, 1, 2, 1, 3, 1),
            resource_rule(Shipwreck, SALVAGE, 1, 4, 1, 5, 1),
            resource_rule(OceanMonument, RELIC, 1, 2, 1, 2, 1),
        ];
        Self::new(rules).expect("built-in site resource catalog is valid")
    }

    #[must_use]
    pub fn rules(&self) -> &[SiteResourceRule] {
        &self.rules
    }
}

fn resource_rule(
    site_kind: SiteKind,
    resource_kind: ResourceKindId,
    min_deposits: u32,
    max_deposits: u32,
    min_units: u32,
    max_units: u32,
    yield_per_unit: u32,
) -> SiteResourceRule {
    SiteResourceRule::new(
        site_kind,
        resource_kind,
        min_deposits,
        max_deposits,
        min_units,
        max_units,
        yield_per_unit,
    )
    .expect("built-in site resource rule is valid")
}

/// Invalid or conflicting site resource rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SiteResourceCatalogError {
    InvalidRule {
        site_kind: SiteKind,
        resource_kind: ResourceKindId,
    },
    DuplicateRule {
        site_kind: SiteKind,
        resource_kind: ResourceKindId,
    },
}

impl fmt::Display for SiteResourceCatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule {
                site_kind,
                resource_kind,
            } => write!(
                formatter,
                "resource rule for {resource_kind:?} at {site_kind:?} is invalid"
            ),
            Self::DuplicateRule {
                site_kind,
                resource_kind,
            } => write!(
                formatter,
                "resource rule for {resource_kind:?} at {site_kind:?} is duplicated"
            ),
        }
    }
}

impl Error for SiteResourceCatalogError {}

/// Errors while generating the deposits for a site.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SiteResourceBuildError {
    MissingItemMapping(ResourceKindId),
    InvalidGeneratedNode(ResourceNodeError),
    InvalidSiteState(SiteResourcesError),
}

impl fmt::Display for SiteResourceBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingItemMapping(kind) => write!(
                formatter,
                "resource kind {} has no gameplay item mapping",
                kind.value()
            ),
            Self::InvalidGeneratedNode(error) => fmt::Display::fmt(error, formatter),
            Self::InvalidSiteState(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl Error for SiteResourceBuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MissingItemMapping(_) => None,
            Self::InvalidGeneratedNode(error) => Some(error),
            Self::InvalidSiteState(error) => Some(error),
        }
    }
}

/// Builds stable, site-owned resource deposits from explicit content rules.
#[derive(Clone, Copy, Debug, Default)]
pub struct SiteResourceGenerator;

impl SiteResourceGenerator {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    pub fn generate(
        &self,
        site: &WorldSite,
        catalog: &SiteResourceCatalog,
        item_map: &ResourceItemMap,
    ) -> Result<SiteResources, SiteResourceBuildError> {
        let mut deposits = Vec::new();

        for rule in catalog
            .rules()
            .iter()
            .filter(|rule| rule.site_kind == site.kind())
        {
            let item = item_map.get(rule.resource_kind).ok_or(
                SiteResourceBuildError::MissingItemMapping(rule.resource_kind),
            )?;
            let count_hash = resource_hash(site, rule.resource_kind, 0, DEPOSIT_COUNT_DOMAIN);
            let count = sample_range(count_hash, rule.min_deposits, rule.max_deposits);

            for ordinal in 0..count {
                let node_id = ResourceNodeId::new(
                    (u64::from(rule.resource_kind.value()) << 48) | u64::from(ordinal),
                );
                let units_hash =
                    resource_hash(site, rule.resource_kind, ordinal, DEPOSIT_UNITS_DOMAIN);
                let units = sample_range(units_hash, rule.min_units, rule.max_units);
                let node = ResourceNode::new(node_id, item, units, rule.yield_per_unit)
                    .map_err(SiteResourceBuildError::InvalidGeneratedNode)?;
                deposits.push(node);
            }
        }

        SiteResources::new(site.id(), deposits).map_err(SiteResourceBuildError::InvalidSiteState)
    }
}

fn resource_hash(
    site: &WorldSite,
    resource_kind: ResourceKindId,
    ordinal: u32,
    domain: u64,
) -> u64 {
    let id = site.id();
    let mut value = mix64(id.seed().value() ^ SITE_RESOURCE_STREAM);
    value = mix64(value ^ id.position().x as u64);
    value = mix64(value ^ (id.position().y as u64).rotate_left(27));
    value = mix64(value ^ u64::from(id.kind().stable_code()).rotate_left(43));
    value = mix64(value ^ u64::from(resource_kind.value()).rotate_left(13));
    value = mix64(value ^ u64::from(ordinal).rotate_left(37));
    mix64(value ^ domain ^ u64::from(SITE_RESOURCE_GENERATOR_VERSION))
}

fn sample_range(hash: u64, minimum: u32, maximum: u32) -> u32 {
    let span = u64::from(maximum) - u64::from(minimum) + 1;
    let offset = ((u128::from(hash) * u128::from(span)) >> 64) as u64;
    minimum + offset as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::ItemId;
    use crate::world::generator::Biome;
    use crate::world::{
        ChunkCoord, SiteActivity, SiteCandidate, SiteCategory, SiteEnvironment, SiteGenerator,
        SiteKind, SiteRule, TileCoord, WaterFeature, WorldSeed,
    };

    fn site(kind: SiteKind, x: i64) -> WorldSite {
        let rule = SiteRule::new(
            kind,
            SiteCategory::Natural,
            vec![Biome::Forest],
            WaterFeature::River,
            1_000_000,
            1,
            vec![SiteActivity::Fish],
        )
        .unwrap();
        let generator = SiteGenerator::new(
            WorldSeed::new(77),
            crate::world::SiteCatalog::new(vec![rule]).unwrap(),
        );
        generator
            .generate_chunk(
                ChunkCoord::new(0, 0),
                &[SiteCandidate::new(
                    TileCoord::new(x, 7),
                    SiteEnvironment::new(Biome::Forest, WaterFeature::River),
                )],
            )
            .unwrap()
            .remove(0)
    }

    fn item_map() -> ResourceItemMap {
        let mut map = ResourceItemMap::new();
        for kind in 1..=8 {
            map.register(
                ResourceKindId::new(kind),
                ItemId::new(100 + u32::from(kind)),
            )
            .unwrap();
        }
        map
    }

    fn catalog() -> SiteResourceCatalog {
        SiteResourceCatalog::new(vec![resource_rule(
            SiteKind::FishingGround,
            ResourceKindId::new(1),
            3,
            6,
            3,
            8,
            1,
        )])
        .unwrap()
    }

    #[test]
    fn generates_deterministic_deposits_for_a_site() {
        let site = site(SiteKind::FishingGround, 4);
        let generator = SiteResourceGenerator::new();
        let first = generator.generate(&site, &catalog(), &item_map()).unwrap();
        let second = generator.generate(&site, &catalog(), &item_map()).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.site(), site.id());
        assert!((3..=6).contains(&(first.deposits().len() as u32)));
        assert!(
            first
                .deposits()
                .iter()
                .all(|deposit| (3..=8).contains(&deposit.remaining_units()))
        );
        assert!(
            first
                .deposits()
                .iter()
                .all(|deposit| deposit.item() == ItemId::new(101))
        );
    }

    #[test]
    fn site_identity_separates_same_kind_destinations() {
        let generator = SiteResourceGenerator::new();
        let rules = catalog();
        let items = item_map();
        let first = generator
            .generate(&site(SiteKind::FishingGround, 4), &rules, &items)
            .unwrap();
        let second = generator
            .generate(&site(SiteKind::FishingGround, 12), &rules, &items)
            .unwrap();

        assert_ne!(first.site(), second.site());
    }

    #[test]
    fn missing_item_mapping_prevents_partial_site_construction() {
        let site = site(SiteKind::FishingGround, 4);
        let error = SiteResourceGenerator::new()
            .generate(&site, &catalog(), &ResourceItemMap::new())
            .unwrap_err();

        assert_eq!(
            error,
            SiteResourceBuildError::MissingItemMapping(ResourceKindId::new(1))
        );
    }

    #[test]
    fn rejects_invalid_and_duplicate_rules() {
        assert!(matches!(
            SiteResourceRule::new(
                SiteKind::FishingGround,
                ResourceKindId::new(1),
                0,
                2,
                1,
                2,
                1
            ),
            Err(SiteResourceCatalogError::InvalidRule { .. })
        ));
        assert!(matches!(
            SiteResourceRule::new(
                SiteKind::FishingGround,
                ResourceKindId::new(1),
                1,
                MAX_DEPOSITS_PER_RULE + 1,
                1,
                2,
                1
            ),
            Err(SiteResourceCatalogError::InvalidRule { .. })
        ));
        let rule = resource_rule(
            SiteKind::FishingGround,
            ResourceKindId::new(1),
            1,
            2,
            1,
            2,
            1,
        );
        assert_eq!(
            SiteResourceCatalog::new(vec![rule, rule]),
            Err(SiteResourceCatalogError::DuplicateRule {
                site_kind: SiteKind::FishingGround,
                resource_kind: ResourceKindId::new(1),
            })
        );
    }

    #[test]
    fn standard_catalog_covers_distinct_site_resource_types() {
        let catalog = SiteResourceCatalog::standard();
        assert!(
            catalog
                .rules()
                .iter()
                .any(|rule| rule.site_kind() == SiteKind::FishingGround)
        );
        assert!(
            catalog
                .rules()
                .iter()
                .any(|rule| rule.site_kind() == SiteKind::Mineshaft)
        );
        assert!(
            catalog
                .rules()
                .iter()
                .any(|rule| rule.site_kind() == SiteKind::OceanMonument)
        );
    }
}
