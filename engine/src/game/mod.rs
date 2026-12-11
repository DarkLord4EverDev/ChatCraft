//! Player-facing game systems that build on the world model.
//!
//! Keep these rules independent of transport, persistence, and chat adapters.

pub mod character;
pub mod gathering;
pub mod inventory;

pub use character::{Character, CharacterId};
pub use gathering::{
    GatherError, GatherOutcome, ResourceNode, ResourceNodeError, ResourceNodeId,
};
pub use inventory::{
    Inventory, InventoryError, ItemCatalog, ItemCatalogError, ItemDefinition, ItemDefinitionError,
    ItemId, ItemStack,
};
