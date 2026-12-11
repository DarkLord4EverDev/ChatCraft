//! Item definitions and bounded, transactional inventory operations.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

/// Stable engine-level identifier for an item kind.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ItemId(u32);

impl ItemId {
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Immutable rules for one item kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemDefinition {
    id: ItemId,
    max_stack: u32,
}

impl ItemDefinition {
    pub fn new(id: ItemId, max_stack: u32) -> Result<Self, ItemDefinitionError> {
        if max_stack == 0 {
            return Err(ItemDefinitionError::InvalidStackLimit);
        }
        Ok(Self { id, max_stack })
    }

    #[must_use]
    pub const fn id(self) -> ItemId {
        self.id
    }

    #[must_use]
    pub const fn max_stack(self) -> u32 {
        self.max_stack
    }
}

/// Invalid item-definition configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemDefinitionError {
    InvalidStackLimit,
}

impl fmt::Display for ItemDefinitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStackLimit => {
                formatter.write_str("item stack limit must be greater than zero")
            }
        }
    }
}

impl Error for ItemDefinitionError {}

/// Errors while registering item definitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemCatalogError {
    DuplicateItem(ItemId),
}

impl fmt::Display for ItemCatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateItem(item) => {
                write!(formatter, "item {} is already registered", item.value())
            }
        }
    }
}

impl Error for ItemCatalogError {}

/// Registry of item rules used by inventory operations.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ItemCatalog {
    definitions: BTreeMap<ItemId, ItemDefinition>,
}

impl ItemCatalog {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, definition: ItemDefinition) -> Result<(), ItemCatalogError> {
        match self.definitions.entry(definition.id()) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(definition);
                Ok(())
            }
            std::collections::btree_map::Entry::Occupied(_) => {
                Err(ItemCatalogError::DuplicateItem(definition.id()))
            }
        }
    }

    #[must_use]
    pub fn get(&self, item: ItemId) -> Option<ItemDefinition> {
        self.definitions.get(&item).copied()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}

/// A non-empty stack of one item kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemStack {
    item: ItemId,
    quantity: u32,
}

impl ItemStack {
    #[must_use]
    pub const fn item(self) -> ItemId {
        self.item
    }

    #[must_use]
    pub const fn quantity(self) -> u32 {
        self.quantity
    }
}

/// Errors returned by inventory mutations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InventoryError {
    UnknownItem(ItemId),
    ZeroQuantity,
    StackLimitMismatch {
        item: ItemId,
        stack_quantity: u32,
        max_stack: u32,
    },
    InsufficientSpace {
        requested: u32,
        available: u64,
    },
    InsufficientItems {
        item: ItemId,
        requested: u32,
        available: u64,
    },
}

impl fmt::Display for InventoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(item) => write!(formatter, "item {} is not registered", item.value()),
            Self::ZeroQuantity => formatter.write_str("quantity must be greater than zero"),
            Self::StackLimitMismatch {
                item,
                stack_quantity,
                max_stack,
            } => write!(
                formatter,
                "item {} has an existing stack of {stack_quantity}, exceeding the supplied limit of {max_stack}",
                item.value()
            ),
            Self::InsufficientSpace {
                requested,
                available,
            } => write!(
                formatter,
                "cannot add {requested} items; inventory can fit {available} more"
            ),
            Self::InsufficientItems {
                item,
                requested,
                available,
            } => write!(
                formatter,
                "cannot remove {requested} of item {}; inventory contains {available}",
                item.value()
            ),
        }
    }
}

impl Error for InventoryError {}

/// A fixed-slot inventory. Every mutation either succeeds completely or leaves
/// the inventory unchanged.
///
/// Slot order is stable: inserts fill existing stacks from first to last, then
/// append new stacks. Removal consumes matching stacks in the same order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inventory {
    slot_capacity: usize,
    slots: Vec<ItemStack>,
}

impl Inventory {
    #[must_use]
    pub const fn new(slot_capacity: usize) -> Self {
        Self {
            slot_capacity,
            slots: Vec::new(),
        }
    }

    #[must_use]
    pub const fn slot_capacity(&self) -> usize {
        self.slot_capacity
    }

    #[must_use]
    pub fn used_slots(&self) -> usize {
        self.slots.len()
    }

    #[must_use]
    pub fn slots(&self) -> &[ItemStack] {
        &self.slots
    }

    #[must_use]
    pub fn count(&self, item: ItemId) -> u64 {
        self.slots
            .iter()
            .filter(|stack| stack.item == item)
            .map(|stack| u64::from(stack.quantity))
            .sum()
    }

    /// Returns the additional quantity of this item that currently fits.
    #[must_use]
    pub fn available_space(&self, definition: ItemDefinition) -> u64 {
        let occupied_space = self
            .slots
            .iter()
            .filter(|stack| stack.item == definition.id())
            .map(|stack| u64::from(definition.max_stack().saturating_sub(stack.quantity)))
            .fold(0_u64, u64::saturating_add);

        let free_slots = self.slot_capacity - self.slots.len();
        let free_capacity = u64::try_from(free_slots)
            .unwrap_or(u64::MAX)
            .saturating_mul(u64::from(definition.max_stack()));

        occupied_space.saturating_add(free_capacity)
    }

    /// Adds a quantity, splitting it across stacks as needed.
    ///
    /// If the full quantity does not fit, no slot is changed.
    pub fn insert(
        &mut self,
        catalog: &ItemCatalog,
        item: ItemId,
        quantity: u32,
    ) -> Result<(), InventoryError> {
        let definition = catalog.get(item).ok_or(InventoryError::UnknownItem(item))?;
        validate_quantity(quantity)?;
        self.validate_definition(definition)?;

        let available = self.available_space(definition);
        if u64::from(quantity) > available {
            return Err(InventoryError::InsufficientSpace {
                requested: quantity,
                available,
            });
        }

        self.insert_unchecked(definition, quantity);
        Ok(())
    }

    /// Removes a quantity across matching stacks.
    ///
    /// If the inventory does not contain enough, no slot is changed.
    pub fn remove(&mut self, item: ItemId, quantity: u32) -> Result<(), InventoryError> {
        validate_quantity(quantity)?;
        let available = self.count(item);
        if u64::from(quantity) > available {
            return Err(InventoryError::InsufficientItems {
                item,
                requested: quantity,
                available,
            });
        }

        self.remove_unchecked(item, quantity);
        Ok(())
    }

    /// Transfers items atomically between two inventories.
    ///
    /// Both inventories remain unchanged if the source lacks the requested
    /// quantity or the destination lacks capacity.
    pub fn transfer_to(
        &mut self,
        destination: &mut Self,
        catalog: &ItemCatalog,
        item: ItemId,
        quantity: u32,
    ) -> Result<(), InventoryError> {
        let definition = catalog.get(item).ok_or(InventoryError::UnknownItem(item))?;
        validate_quantity(quantity)?;

        self.validate_definition(definition)?;
        destination.validate_definition(definition)?;

        let available_items = self.count(item);
        if u64::from(quantity) > available_items {
            return Err(InventoryError::InsufficientItems {
                item,
                requested: quantity,
                available: available_items,
            });
        }

        let available_space = destination.available_space(definition);
        if u64::from(quantity) > available_space {
            return Err(InventoryError::InsufficientSpace {
                requested: quantity,
                available: available_space,
            });
        }

        self.remove_unchecked(item, quantity);
        destination.insert_unchecked(definition, quantity);
        Ok(())
    }

    fn validate_definition(&self, definition: ItemDefinition) -> Result<(), InventoryError> {
        if let Some(stack) = self
            .slots
            .iter()
            .find(|stack| stack.item == definition.id() && stack.quantity > definition.max_stack())
        {
            return Err(InventoryError::StackLimitMismatch {
                item: definition.id(),
                stack_quantity: stack.quantity,
                max_stack: definition.max_stack(),
            });
        }
        Ok(())
    }

    fn insert_unchecked(&mut self, definition: ItemDefinition, quantity: u32) {
        let mut remaining = quantity;

        for stack in self
            .slots
            .iter_mut()
            .filter(|stack| stack.item == definition.id())
        {
            let added = remaining.min(definition.max_stack() - stack.quantity);
            stack.quantity += added;
            remaining -= added;
            if remaining == 0 {
                return;
            }
        }

        while remaining > 0 {
            let added = remaining.min(definition.max_stack());
            self.slots.push(ItemStack {
                item: definition.id(),
                quantity: added,
            });
            remaining -= added;
        }
    }

    fn remove_unchecked(&mut self, item: ItemId, quantity: u32) {
        let mut remaining = quantity;

        for stack in self.slots.iter_mut().filter(|stack| stack.item == item) {
            let removed = remaining.min(stack.quantity);
            stack.quantity -= removed;
            remaining -= removed;
            if remaining == 0 {
                break;
            }
        }

        self.slots.retain(|stack| stack.quantity > 0);
    }
}

fn validate_quantity(quantity: u32) -> Result<(), InventoryError> {
    if quantity == 0 {
        Err(InventoryError::ZeroQuantity)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WOOD: ItemId = ItemId::new(1);
    const STONE: ItemId = ItemId::new(2);

    fn catalog() -> ItemCatalog {
        let mut catalog = ItemCatalog::new();
        catalog
            .register(ItemDefinition::new(WOOD, 10).unwrap())
            .unwrap();
        catalog
            .register(ItemDefinition::new(STONE, 20).unwrap())
            .unwrap();
        catalog
    }

    #[test]
    fn item_definitions_reject_zero_stack_limits() {
        assert_eq!(
            ItemDefinition::new(WOOD, 0),
            Err(ItemDefinitionError::InvalidStackLimit)
        );
    }

    #[test]
    fn catalog_rejects_duplicate_item_ids() {
        let mut catalog = catalog();
        assert_eq!(
            catalog.register(ItemDefinition::new(WOOD, 5).unwrap()),
            Err(ItemCatalogError::DuplicateItem(WOOD))
        );
        assert_eq!(catalog.get(WOOD).unwrap().max_stack(), 10);
    }

    #[test]
    fn insert_splits_quantity_into_bounded_stacks() {
        let mut inventory = Inventory::new(3);
        inventory.insert(&catalog(), WOOD, 25).unwrap();

        assert_eq!(inventory.count(WOOD), 25);
        assert_eq!(inventory.used_slots(), 3);
        assert_eq!(
            inventory
                .slots()
                .iter()
                .map(|stack| stack.quantity())
                .collect::<Vec<_>>(),
            vec![10, 10, 5]
        );
    }

    #[test]
    fn insert_fills_existing_stacks_before_allocating_slots() {
        let mut inventory = Inventory::new(3);
        let catalog = catalog();
        inventory.insert(&catalog, WOOD, 8).unwrap();
        inventory.insert(&catalog, STONE, 4).unwrap();
        inventory.insert(&catalog, WOOD, 5).unwrap();

        assert_eq!(
            inventory
                .slots()
                .iter()
                .map(|stack| (stack.item(), stack.quantity()))
                .collect::<Vec<_>>(),
            vec![(WOOD, 10), (STONE, 4), (WOOD, 3)]
        );
    }

    #[test]
    fn failed_insert_does_not_partially_mutate_inventory() {
        let catalog = catalog();
        let mut inventory = Inventory::new(1);
        inventory.insert(&catalog, WOOD, 8).unwrap();
        let before = inventory.clone();

        assert!(matches!(
            inventory.insert(&catalog, WOOD, 3),
            Err(InventoryError::InsufficientSpace { .. })
        ));
        assert_eq!(inventory, before);
    }

    #[test]
    fn remove_is_atomic_and_consumes_stacks_in_order() {
        let catalog = catalog();
        let mut inventory = Inventory::new(3);
        inventory.insert(&catalog, WOOD, 15).unwrap();
        inventory.remove(WOOD, 12).unwrap();

        assert_eq!(inventory.count(WOOD), 3);
        assert_eq!(inventory.used_slots(), 1);
        assert_eq!(inventory.slots()[0].quantity(), 3);

        let before = inventory.clone();
        assert!(matches!(
            inventory.remove(WOOD, 4),
            Err(InventoryError::InsufficientItems { .. })
        ));
        assert_eq!(inventory, before);
    }

    #[test]
    fn transfer_moves_items_only_when_both_sides_can_complete() {
        let catalog = catalog();
        let mut source = Inventory::new(3);
        let mut destination = Inventory::new(1);
        source.insert(&catalog, WOOD, 15).unwrap();
        destination.insert(&catalog, WOOD, 8).unwrap();

        source
            .transfer_to(&mut destination, &catalog, WOOD, 2)
            .unwrap();
        assert_eq!(source.count(WOOD), 13);
        assert_eq!(destination.count(WOOD), 10);

        let source_before = source.clone();
        let destination_before = destination.clone();
        assert!(matches!(
            source.transfer_to(&mut destination, &catalog, WOOD, 1),
            Err(InventoryError::InsufficientSpace { .. })
        ));
        assert_eq!(source, source_before);
        assert_eq!(destination, destination_before);
    }

    #[test]
    fn rejects_unknown_items_and_zero_quantities() {
        let catalog = catalog();
        let mut inventory = Inventory::new(2);
        assert_eq!(
            inventory.insert(&catalog, ItemId::new(99), 1),
            Err(InventoryError::UnknownItem(ItemId::new(99)))
        );
        assert_eq!(
            inventory.insert(&catalog, WOOD, 0),
            Err(InventoryError::ZeroQuantity)
        );
    }

    #[test]
    fn rejects_catalog_stack_limits_that_conflict_with_existing_stacks() {
        let original_catalog = catalog();
        let mut smaller_catalog = ItemCatalog::new();
        smaller_catalog
            .register(ItemDefinition::new(WOOD, 5).unwrap())
            .unwrap();

        let mut inventory = Inventory::new(2);
        inventory.insert(&original_catalog, WOOD, 8).unwrap();
        let before = inventory.clone();

        assert!(matches!(
            inventory.insert(&smaller_catalog, WOOD, 1),
            Err(InventoryError::StackLimitMismatch {
                item: WOOD,
                stack_quantity: 8,
                max_stack: 5
            })
        ));
        assert_eq!(inventory, before);
    }

    #[test]
    fn zero_slot_inventory_never_accepts_items() {
        let mut inventory = Inventory::new(0);
        assert!(matches!(
            inventory.insert(&catalog(), WOOD, 1),
            Err(InventoryError::InsufficientSpace { available: 0, .. })
        ));
        assert!(inventory.slots().is_empty());
    }
}
