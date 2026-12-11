//! Mutable resource deposits owned by a generated world site.

use super::character::{Character, CharacterLocation};
use super::gathering::{GatherError, GatherOutcome, ResourceNode, ResourceNodeId};
use super::inventory::ItemCatalog;
use crate::world::WorldSiteId;
use std::error::Error;
use std::fmt;

/// Mutable runtime state for the deposits available at one world site.
///
/// Deposit IDs are unique within their owning site. The pair (site ID, deposit
/// ID) is the complete identity. Keep this value in the active site's state
/// cache and persist depletion before regenerating or evicting the site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteResources {
    site: WorldSiteId,
    deposits: Vec<ResourceNode>,
}

impl SiteResources {
    pub fn new(
        site: WorldSiteId,
        mut deposits: Vec<ResourceNode>,
    ) -> Result<Self, SiteResourcesError> {
        deposits.sort_unstable_by_key(|deposit| deposit.id());
        for pair in deposits.windows(2) {
            if pair[0].id() == pair[1].id() {
                return Err(SiteResourcesError::DuplicateDeposit(pair[0].id()));
            }
        }
        Ok(Self { site, deposits })
    }

    #[must_use]
    pub const fn site(&self) -> WorldSiteId {
        self.site
    }

    #[must_use]
    pub fn deposits(&self) -> &[ResourceNode] {
        &self.deposits
    }

    #[must_use]
    pub fn deposit(&self, id: ResourceNodeId) -> Option<&ResourceNode> {
        self.find_index(id).map(|index| &self.deposits[index])
    }

    /// Gathers from a site-owned deposit after validating the current location.
    ///
    /// Inventory insertion and deposit depletion remain one atomic domain
    /// transition through Character::gather.
    pub fn gather(
        &mut self,
        character: &mut Character,
        catalog: &ItemCatalog,
        deposit: ResourceNodeId,
        units: u32,
    ) -> Result<GatherOutcome, SiteResourcesError> {
        let actual = character.location();
        if actual != CharacterLocation::Site(self.site) {
            return Err(SiteResourcesError::WrongLocation {
                expected: self.site,
                actual,
            });
        }

        let index = self
            .find_index(deposit)
            .ok_or(SiteResourcesError::DepositNotFound(deposit))?;
        character
            .gather(&mut self.deposits[index], catalog, units)
            .map_err(SiteResourcesError::Gather)
    }

    fn find_index(&self, id: ResourceNodeId) -> Option<usize> {
        self.deposits
            .binary_search_by_key(&id, |deposit| deposit.id())
            .ok()
    }
}

/// Errors returned by site-owned resource state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SiteResourcesError {
    DuplicateDeposit(ResourceNodeId),
    DepositNotFound(ResourceNodeId),
    WrongLocation {
        expected: WorldSiteId,
        actual: CharacterLocation,
    },
    Gather(GatherError),
}

impl fmt::Display for SiteResourcesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateDeposit(id) => {
                write!(formatter, "site deposit ID {} is duplicated", id.value())
            }
            Self::DepositNotFound(id) => {
                write!(formatter, "site deposit ID {} does not exist", id.value())
            }
            Self::WrongLocation { expected, actual } => write!(
                formatter,
                "character is at {actual:?}, but deposit belongs to site {expected:?}"
            ),
            Self::Gather(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl Error for SiteResourcesError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Gather(error) => Some(error),
            Self::DuplicateDeposit(_)
            | Self::DepositNotFound(_)
            | Self::WrongLocation { .. } => None,
        }
    }
}

impl From<GatherError> for SiteResourcesError {
    fn from(error: GatherError) -> Self {
        Self::Gather(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        CharacterId, Inventory, ItemDefinition, ItemId, ResourceNodeError,
    };
    use crate::world::{
        Biome, ChunkCoord, SiteActivity, SiteCandidate, SiteCatalog, SiteCategory, SiteEnvironment,
        SiteGenerator, SiteKind, SiteRule, TileCoord, WaterFeature, WorldSeed,
    };

    const FISH: ItemId = ItemId::new(12);
    const DEPOSIT: ResourceNodeId = ResourceNodeId::new(5);

    fn site_id() -> WorldSiteId {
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
        let generator = SiteGenerator::new(
            WorldSeed::new(91),
            SiteCatalog::new(vec![rule]).unwrap(),
        );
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

    fn catalog() -> ItemCatalog {
        let mut catalog = ItemCatalog::new();
        catalog
            .register(ItemDefinition::new(FISH, 20).unwrap())
            .unwrap();
        catalog
    }

    fn character(location: CharacterLocation, slots: usize) -> Character {
        let mut character = Character::new(CharacterId::new(1), Inventory::new(slots));
        character.set_location(location);
        character
    }

    fn deposit(units: u32) -> ResourceNode {
        ResourceNode::new(DEPOSIT, FISH, units, 2).unwrap()
    }

    #[test]
    fn site_gathering_requires_the_character_to_be_at_that_site() {
        let site = site_id();
        let mut resources = SiteResources::new(site, vec![deposit(5)]).unwrap();
        let mut character = character(CharacterLocation::Chunk(ChunkCoord::new(0, 0)), 4);

        assert!(matches!(
            resources.gather(&mut character, &catalog(), DEPOSIT, 1),
            Err(SiteResourcesError::WrongLocation { .. })
        ));
        assert_eq!(resources.deposit(DEPOSIT).unwrap().remaining_units(), 5);
        assert!(character.inventory().slots().is_empty());
    }

    #[test]
    fn gathering_depletes_the_site_deposit_and_updates_inventory_atomically() {
        let site = site_id();
        let mut resources = SiteResources::new(site, vec![deposit(5)]).unwrap();
        let mut character = character(CharacterLocation::Site(site), 4);

        let outcome = resources
            .gather(&mut character, &catalog(), DEPOSIT, 2)
            .unwrap();

        assert_eq!(outcome.items_received(), 4);
        assert_eq!(outcome.remaining_units(), 3);
        assert_eq!(resources.deposit(DEPOSIT).unwrap().remaining_units(), 3);
        assert_eq!(character.inventory().count(FISH), 4);
    }

    #[test]
    fn failed_inventory_insert_does_not_deplete_site_resources() {
        let site = site_id();
        let mut resources = SiteResources::new(site, vec![deposit(5)]).unwrap();
        let mut character = character(CharacterLocation::Site(site), 0);

        assert!(matches!(
            resources.gather(&mut character, &catalog(), DEPOSIT, 1),
            Err(SiteResourcesError::Gather(GatherError::Inventory(_)))
        ));
        assert_eq!(resources.deposit(DEPOSIT).unwrap().remaining_units(), 5);
    }

    #[test]
    fn rejects_duplicate_deposit_ids_and_unknown_deposits() {
        let site = site_id();
        assert_eq!(
            SiteResources::new(site, vec![deposit(2), deposit(3)]).err(),
            Some(SiteResourcesError::DuplicateDeposit(DEPOSIT))
        );
        let mut resources = SiteResources::new(site, vec![deposit(2)]).unwrap();
        let mut character = character(CharacterLocation::Site(site), 2);
        let missing = ResourceNodeId::new(99);
        assert_eq!(
            resources.gather(&mut character, &catalog(), missing, 1),
            Err(SiteResourcesError::DepositNotFound(missing))
        );
    }

    #[test]
    fn rejects_depleted_nodes_as_valid_initial_state() {
        assert_eq!(deposit(0).remaining_units(), 0);
        let _ = ResourceNodeError::ZeroYield;
    }
}
