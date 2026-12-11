//! Finite resource nodes and atomic character gathering actions.

use super::character::Character;
use super::inventory::{InventoryError, ItemCatalog, ItemId};
use std::error::Error;
use std::fmt;

/// Stable identifier for a resource deposit in the world.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ResourceNodeId(u64);

impl ResourceNodeId {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// A finite deposit that yields one item kind at a fixed rate.
///
/// Position, access rules, regeneration, and persistence belong to the world
/// and application layers. This type only owns the deposit's remaining units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceNode {
    id: ResourceNodeId,
    item: ItemId,
    remaining_units: u32,
    yield_per_unit: u32,
}

impl ResourceNode {
    pub fn new(
        id: ResourceNodeId,
        item: ItemId,
        remaining_units: u32,
        yield_per_unit: u32,
    ) -> Result<Self, ResourceNodeError> {
        if yield_per_unit == 0 {
            return Err(ResourceNodeError::ZeroYield);
        }

        Ok(Self {
            id,
            item,
            remaining_units,
            yield_per_unit,
        })
    }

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

/// Invalid resource-node configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceNodeError {
    ZeroYield,
}

impl fmt::Display for ResourceNodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroYield => formatter.write_str("resource yield must be greater than zero"),
        }
    }
}

impl Error for ResourceNodeError {}

/// Result of a successful gathering action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GatherOutcome {
    node: ResourceNodeId,
    item: ItemId,
    units_gathered: u32,
    items_received: u32,
    remaining_units: u32,
}

impl GatherOutcome {
    #[must_use]
    pub const fn node(self) -> ResourceNodeId {
        self.node
    }

    #[must_use]
    pub const fn item(self) -> ItemId {
        self.item
    }

    #[must_use]
    pub const fn units_gathered(self) -> u32 {
        self.units_gathered
    }

    #[must_use]
    pub const fn items_received(self) -> u32 {
        self.items_received
    }

    #[must_use]
    pub const fn remaining_units(self) -> u32 {
        self.remaining_units
    }
}

/// Failure of a gathering action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GatherError {
    ZeroUnits,
    InsufficientResource { requested: u32, available: u32 },
    YieldOverflow,
    Inventory(InventoryError),
}

impl fmt::Display for GatherError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroUnits => formatter.write_str("gathering units must be greater than zero"),
            Self::InsufficientResource {
                requested,
                available,
            } => write!(
                formatter,
                "cannot gather {requested} units; resource node has {available} remaining"
            ),
            Self::YieldOverflow => {
                formatter.write_str("gathering yield exceeds supported quantity")
            }
            Self::Inventory(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl Error for GatherError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Inventory(error) => Some(error),
            _ => None,
        }
    }
}

impl From<InventoryError> for GatherError {
    fn from(error: InventoryError) -> Self {
        Self::Inventory(error)
    }
}

impl Character {
    /// Gathers a quantity from a finite resource node.
    ///
    /// The operation is all-or-nothing: inventory capacity and item validity
    /// are checked before the node is depleted. The caller must validate
    /// location, range, permissions, and any action cooldown before invoking
    /// this domain operation.
    pub fn gather(
        &mut self,
        node: &mut ResourceNode,
        catalog: &ItemCatalog,
        units: u32,
    ) -> Result<GatherOutcome, GatherError> {
        if units == 0 {
            return Err(GatherError::ZeroUnits);
        }

        if units > node.remaining_units {
            return Err(GatherError::InsufficientResource {
                requested: units,
                available: node.remaining_units,
            });
        }

        let items_received = units
            .checked_mul(node.yield_per_unit)
            .ok_or(GatherError::YieldOverflow)?;

        self.inventory_mut()
            .insert(catalog, node.item, items_received)?;

        node.remaining_units -= units;

        Ok(GatherOutcome {
            node: node.id,
            item: node.item,
            units_gathered: units,
            items_received,
            remaining_units: node.remaining_units,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{CharacterId, Inventory};

    const ORE: ItemId = ItemId::new(7);

    fn catalog() -> ItemCatalog {
        let mut catalog = ItemCatalog::new();
        catalog
            .register(super::super::inventory::ItemDefinition::new(ORE, 10).unwrap())
            .unwrap();
        catalog
    }

    fn character(slots: usize) -> Character {
        Character::new(CharacterId::new(1), Inventory::new(slots))
    }

    fn node(units: u32, yield_per_unit: u32) -> ResourceNode {
        ResourceNode::new(ResourceNodeId::new(9), ORE, units, yield_per_unit).unwrap()
    }

    #[test]
    fn gathering_adds_items_and_consumes_resource_units() {
        let mut character = character(3);
        let mut node = node(8, 2);

        let result = character.gather(&mut node, &catalog(), 3).unwrap();

        assert_eq!(result.node(), ResourceNodeId::new(9));
        assert_eq!(result.item(), ORE);
        assert_eq!(result.units_gathered(), 3);
        assert_eq!(result.items_received(), 6);
        assert_eq!(result.remaining_units(), 5);
        assert_eq!(node.remaining_units(), 5);
        assert_eq!(character.inventory().count(ORE), 6);
    }

    #[test]
    fn gathering_can_deplete_a_node_exactly() {
        let mut character = character(2);
        let mut node = node(2, 1);

        let result = character.gather(&mut node, &catalog(), 2).unwrap();

        assert_eq!(result.remaining_units(), 0);
        assert!(node.is_depleted());
    }

    #[test]
    fn rejects_zero_or_excessive_gathering_without_mutation() {
        let mut character = character(2);
        let mut node = node(3, 1);
        let before = character.clone();

        assert_eq!(
            character.gather(&mut node, &catalog(), 0),
            Err(GatherError::ZeroUnits)
        );
        assert_eq!(
            character.gather(&mut node, &catalog(), 4),
            Err(GatherError::InsufficientResource {
                requested: 4,
                available: 3
            })
        );
        assert_eq!(character, before);
        assert_eq!(node.remaining_units(), 3);
    }

    #[test]
    fn full_inventory_does_not_consume_resource() {
        let mut character = character(1);
        let mut node = node(5, 2);
        character
            .inventory_mut()
            .insert(&catalog(), ORE, 10)
            .unwrap();

        let before = character.clone();
        assert!(matches!(
            character.gather(&mut node, &catalog(), 1),
            Err(GatherError::Inventory(
                InventoryError::InsufficientSpace { .. }
            ))
        ));
        assert_eq!(character, before);
        assert_eq!(node.remaining_units(), 5);
    }

    #[test]
    fn unknown_item_does_not_consume_resource() {
        let mut character = character(2);
        let mut node = ResourceNode::new(ResourceNodeId::new(2), ItemId::new(99), 4, 1).unwrap();

        assert_eq!(
            character.gather(&mut node, &catalog(), 1),
            Err(GatherError::Inventory(InventoryError::UnknownItem(
                ItemId::new(99)
            )))
        );
        assert_eq!(node.remaining_units(), 4);
        assert!(character.inventory().slots().is_empty());
    }

    #[test]
    fn yield_overflow_does_not_consume_resource() {
        let mut character = character(2);
        let mut node = node(u32::MAX, 2);

        assert_eq!(
            character.gather(&mut node, &catalog(), u32::MAX),
            Err(GatherError::YieldOverflow)
        );
        assert_eq!(node.remaining_units(), u32::MAX);
        assert!(character.inventory().slots().is_empty());
    }

    #[test]
    fn resource_node_rejects_zero_yield_but_allows_depleted_state() {
        assert_eq!(
            ResourceNode::new(ResourceNodeId::new(1), ORE, 5, 0),
            Err(ResourceNodeError::ZeroYield)
        );
        assert!(node(0, 1).is_depleted());
    }
}
