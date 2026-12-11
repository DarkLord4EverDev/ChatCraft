//! Player-facing game systems that build on the world model.
//!
//! Keep these rules independent of transport, persistence, and chat adapters.

pub mod inventory;

pub use inventory::{
    Inventory, InventoryError, ItemCatalog, ItemCatalogError, ItemDefinition, ItemDefinitionError,
    ItemId, ItemStack,
};
