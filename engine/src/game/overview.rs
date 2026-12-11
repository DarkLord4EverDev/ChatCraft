//! Consolidated player-facing summaries for chunk locations.

use crate::game::{ItemId, ResourceNodeId, SiteResources};
use crate::world::{ChunkCoord, SiteActivity, WorldOverview, WorldSite, WorldSiteId};
use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::fmt;

/// Read-only summary of one currently available resource deposit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceDepositSummary {
    id: ResourceNodeId,
    item: ItemId,
    remaining_units: u32,
    yield_per_unit: u32,
}

impl ResourceDepositSummary {
    #[must_use]
    pub const fn id(self) -> ResourceNodeId {
        self.id
    }

    #[must_use]
    pub const fn item(self) -> ItemId {
        self.item
    }

    #[must_use]
    pub const fn remaining_units(self) -> u32 {
        self.remaining_units
    }

    #[must_use]
    pub const fn yield_per_unit(self) -> u32 {
        self.yield_per_unit
    }

    #[must_use]
    pub const fn is_depleted(self) -> bool {
        self.remaining_units == 0
    }
}

/// One destination and everything currently exposed by its generated descriptor
/// and loaded resource state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteGameplayOverview {
    site: WorldSite,
    deposits: Option<Vec<ResourceDepositSummary>>,
}

impl SiteGameplayOverview {
    #[must_use]
    pub const fn site(&self) -> &WorldSite {
        &self.site
    }

    #[must_use]
    pub fn activities(&self) -> &[SiteActivity] {
        self.site.activities()
    }

    #[must_use]
    pub fn deposits(&self) -> Option<&[ResourceDepositSummary]> {
        self.deposits.as_deref()
    }
}

/// A single response-ready view of all sites, activities, and loaded deposits
/// available in a chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChunkGameplayOverview {
    chunk: ChunkCoord,
    sites: Vec<SiteGameplayOverview>,
    available_activities: Vec<SiteActivity>,
}

impl ChunkGameplayOverview {
    /// Joins generated world sites with their currently loaded mutable resource
    /// state. Missing resource state is allowed for sites with no resource
    /// population; orphaned or duplicated state is rejected.
    pub fn new(
        world: &WorldOverview,
        site_resources: &[SiteResources],
    ) -> Result<Self, ChunkGameplayOverviewError> {
        let mut resources_by_site = HashMap::with_capacity(site_resources.len());
        for resources in site_resources {
            let site_id = resources.site();
            if !world.sites().iter().any(|site| site.id() == site_id) {
                return Err(ChunkGameplayOverviewError::UnknownSite(site_id));
            }
            if resources_by_site.insert(site_id, resources).is_some() {
                return Err(ChunkGameplayOverviewError::DuplicateSiteState(site_id));
            }
        }

        let mut available_activities = BTreeSet::new();
        let mut sites = Vec::with_capacity(world.sites().len());
        for site in world.sites() {
            available_activities.extend(site.activities().iter().copied());
            let deposits = resources_by_site
                .get(&site.id())
                .map(|resources| {
                    resources
                        .deposits()
                        .iter()
                        .map(|deposit| ResourceDepositSummary {
                            id: deposit.id(),
                            item: deposit.item(),
                            remaining_units: deposit.remaining_units(),
                            yield_per_unit: deposit.yield_per_unit(),
                        })
                        .collect()
                });

            sites.push(SiteGameplayOverview {
                site: site.clone(),
                deposits,
            });
        }

        Ok(Self {
            chunk: world.chunk(),
            sites,
            available_activities: available_activities.into_iter().collect(),
        })
    }

    #[must_use]
    pub const fn chunk(&self) -> ChunkCoord {
        self.chunk
    }

    #[must_use]
    pub fn sites(&self) -> &[SiteGameplayOverview] {
        &self.sites
    }

    #[must_use]
    pub fn available_activities(&self) -> &[SiteActivity] {
        &self.available_activities
    }
}

/// Invalid joins between a generated chunk overview and loaded site state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChunkGameplayOverviewError {
    UnknownSite(WorldSiteId),
    DuplicateSiteState(WorldSiteId),
}

impl fmt::Display for ChunkGameplayOverviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSite(site) => {
                write!(formatter, "resource state references unknown site {site:?}")
            }
            Self::DuplicateSiteState(site) => {
                write!(
                    formatter,
                    "resource state for site {site:?} was supplied twice"
                )
            }
        }
    }
}

impl Error for ChunkGameplayOverviewError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{ResourceNode, SiteResources};
    use crate::world::generator::Biome;
    use crate::world::{
        SiteActivity, SiteCandidate, SiteCatalog, SiteCategory, SiteEnvironment, SiteGenerator,
        SiteKind, SiteRule, TileCoord, WaterFeature, WorldSeed,
    };

    const FISH: ItemId = ItemId::new(100);
    const ORE: ItemId = ItemId::new(101);

    fn world_overview() -> WorldOverview {
        let fishing = SiteRule::new(
            SiteKind::FishingGround,
            SiteCategory::Natural,
            vec![Biome::Forest],
            WaterFeature::River,
            1_000_000,
            10,
            vec![SiteActivity::Fish, SiteActivity::Trade],
        )
        .unwrap();
        let mineshaft = SiteRule::new(
            SiteKind::Mineshaft,
            SiteCategory::Special,
            vec![Biome::Mountain],
            WaterFeature::None,
            1_000_000,
            10,
            vec![SiteActivity::Mine, SiteActivity::Explore],
        )
        .unwrap();
        let generator = SiteGenerator::new(
            WorldSeed::new(55),
            SiteCatalog::new(vec![fishing, mineshaft]).unwrap(),
        );
        generator
            .generate_overview(
                ChunkCoord::new(0, 0),
                &[
                    SiteCandidate::new(
                        TileCoord::new(4, 7),
                        SiteEnvironment::new(Biome::Forest, WaterFeature::River),
                    ),
                    SiteCandidate::new(
                        TileCoord::new(12, 7),
                        SiteEnvironment::new(Biome::Mountain, WaterFeature::None),
                    ),
                ],
            )
            .unwrap()
    }

    fn unrelated_site_id() -> WorldSiteId {
        let rule = SiteRule::new(
            SiteKind::FishingGround,
            SiteCategory::Natural,
            vec![Biome::Forest],
            WaterFeature::River,
            1_000_000,
            1,
            vec![SiteActivity::Fish],
        )
        .unwrap();
        let generator =
            SiteGenerator::new(WorldSeed::new(56), SiteCatalog::new(vec![rule]).unwrap());
        generator
            .generate_chunk(
                ChunkCoord::new(0, 0),
                &[SiteCandidate::new(
                    TileCoord::new(4, 7),
                    SiteEnvironment::new(Biome::Forest, WaterFeature::River),
                )],
            )
            .unwrap()[0]
            .id()
    }

    fn resources(site: WorldSiteId, id: u64, item: ItemId, units: u32) -> SiteResources {
        SiteResources::new(
            site,
            vec![ResourceNode::new(ResourceNodeId::new(id), item, units, 2).unwrap()],
        )
        .unwrap()
    }

    #[test]
    fn combines_all_sites_activities_and_resource_deposits() {
        let world = world_overview();
        let fishing_site = world.sites()[0].id();
        let mine_site = world.sites()[1].id();
        let fishing = resources(fishing_site, 1, FISH, 6);
        let mining = resources(mine_site, 2, ORE, 9);

        let overview = ChunkGameplayOverview::new(&world, &[fishing, mining]).unwrap();

        assert_eq!(overview.chunk(), ChunkCoord::new(0, 0));
        assert_eq!(overview.sites().len(), 2);
        assert_eq!(
            overview.available_activities(),
            &[
                SiteActivity::Fish,
                SiteActivity::Mine,
                SiteActivity::Explore,
                SiteActivity::Trade
            ]
        );
        assert_eq!(overview.sites()[0].deposits().unwrap()[0].item(), FISH);
        assert_eq!(overview.sites()[0].deposits().unwrap()[0].remaining_units(), 6);
        assert_eq!(overview.sites()[1].deposits().unwrap()[0].item(), ORE);
        assert_eq!(overview.sites()[1].deposits().unwrap()[0].remaining_units(), 9);
    }

    #[test]
    fn missing_resource_state_is_an_empty_resource_summary() {
        let world = world_overview();
        let overview = ChunkGameplayOverview::new(&world, &[]).unwrap();

        assert_eq!(overview.sites().len(), 2);
        assert!(
            overview
                .sites()
                .iter()
                .all(|site| site.deposits().is_none())
        );
        assert_eq!(overview.available_activities().len(), 4);
    }

    #[test]
    fn rejects_resource_state_for_a_site_outside_the_chunk_overview() {
        let world = world_overview();
        let outside = resources(unrelated_site_id(), 3, FISH, 4);
        assert!(matches!(
            ChunkGameplayOverview::new(&world, &[outside]),
            Err(ChunkGameplayOverviewError::UnknownSite(_))
        ));
    }

    #[test]
    fn rejects_duplicate_resource_state_for_one_site() {
        let world = world_overview();
        let site = world.sites()[0].id();
        let state = resources(site, 1, FISH, 4);

        assert_eq!(
            ChunkGameplayOverview::new(&world, &[state.clone(), state]),
            Err(ChunkGameplayOverviewError::DuplicateSiteState(site))
        );
    }
}
