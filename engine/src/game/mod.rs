//! Player-facing game systems that build on the world model.
//!
//! Keep these rules independent of transport, persistence, and chat adapters.

pub mod character;
pub mod gathering;
pub mod inventory;
pub mod resources;
pub mod site_resources;
pub mod site_resource_generation;

pub use character::{Character, CharacterId, CharacterLocation, InteractionRange};
pub use gathering::{GatherError, GatherOutcome, ResourceNode, ResourceNodeError, ResourceNodeId};
pub use inventory::{
    Inventory, InventoryError, ItemCatalog, ItemCatalogError, ItemDefinition, ItemDefinitionError,
    ItemId, ItemStack,
};
pub use resources::{
    ResourceChunk, ResourceChunkBuildError, ResourceChunkError, ResourceItemMap,
    ResourceItemMapError,
};
pub use site_resources::{SiteResources, SiteResourcesError};
pub use site_resource_generation::{
    SiteResourceBuildError, SiteResourceCatalog, SiteResourceCatalogError, SiteResourceGenerator,
    SiteResourceRule, resource_kinds,
};
