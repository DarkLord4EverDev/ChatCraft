//! Runtime resource state for one generated world chunk.
//!
//! Generated spawn descriptors are immutable. This module maps them to game
//! items and owns mutable depletion state for the lifetime of the loaded chunk.
//! Persistence and chunk-cache policy remain application concerns.

use super::gathering::{
    GatherError, GatherOutcome, ResourceNode, ResourceNodeError, ResourceNodeId,
};
use super::inventory::{ItemCatalog, ItemId};
use crate::world::{
    ChunkCoord, ResourceKindId, ResourcePlacementError, ResourcePlacementGenerator, TileCoord,
};
use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::fmt;

/// Maps procedural resource kinds to gameplay item identifiers.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ResourceItemMap {
    items: BTreeMap<ResourceKindId, ItemId>,
}

impl ResourceItemMap {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the item yielded by a resource kind.
    pub fn register(
        &mut self,
        kind: ResourceKindId,
        item: ItemId,
    ) -> Result<(), ResourceItemMapError> {
        if self.items.contains_key(&kind) {
            return Err(ResourceItemMapError::DuplicateKind(kind));
        }
        self.items.insert(kind, item);
        Ok(())
    }

    #[must_use]
    pub fn get(&self, kind: ResourceKindId) -> Option<ItemId> {
        self.items.get(&kind).copied()
    }
}

/// Errors returned while registering resource-to-item mappings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceItemMapError {
    DuplicateKind(ResourceKindId),
}

impl fmt::Display for ResourceItemMapError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKind(kind) => write!(
                formatter,
                "resource kind {} already has an item mapping",
                kind.value()
            ),
        }
    }
}

impl Error for ResourceItemMapError {}

/// Errors while building a runtime resource chunk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceChunkBuildError {
    Placement(ResourcePlacementError),
    MissingItemMapping(ResourceKindId),
    InvalidGeneratedNode(ResourceNodeError),
    DuplicateNodeId(ResourceNodeId),
}

impl fmt::Display for ResourceChunkBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Placement(error) => fmt::Display::fmt(error, formatter),
            Self::MissingItemMapping(kind) => write!(
                formatter,
                "resource kind {} has no gameplay item mapping",
                kind.value()
            ),
            Self::InvalidGeneratedNode(error) => fmt::Display::fmt(error, formatter),
            Self::DuplicateNodeId(id) => {
                write!(
                    formatter,
                    "generated resource node ID {} is duplicated",
                    id.value()
                )
            }
        }
    }
}

impl Error for ResourceChunkBuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Placement(error) => Some(error),
            Self::InvalidGeneratedNode(error) => Some(error),
            Self::MissingItemMapping(_) | Self::DuplicateNodeId(_) => None,
        }
    }
}

impl From<ResourcePlacementError> for ResourceChunkBuildError {
    fn from(error: ResourcePlacementError) -> Self {
        Self::Placement(error)
    }
}

impl From<ResourceNodeError> for ResourceChunkBuildError {
    fn from(error: ResourceNodeError) -> Self {
        Self::InvalidGeneratedNode(error)
    }
}

/// Errors returned by resource lookup and gathering in a loaded chunk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceChunkError {
    ResourceNotFound {
        position: TileCoord,
        kind: ResourceKindId,
    },
    CharacterNotPlaced,
    OutOfRange {
        character: TileCoord,
        target: TileCoord,
        range: u32,
    },
    Gather(GatherError),
}

impl fmt::Display for ResourceChunkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ResourceNotFound { position, kind } => write!(
                formatter,
                "resource kind {} was not found at tile ({}, {})",
                kind.value(),
                position.x,
                position.y
            ),
            Self::CharacterNotPlaced => formatter.write_str("character has no world position"),
            Self::OutOfRange {
                character,
                target,
                range,
            } => write!(
                formatter,
                "target tile ({}, {}) is outside interaction range {range} of character at ({}, {})",
                target.x, target.y, character.x, character.y
            ),
            Self::Gather(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl Error for ResourceChunkError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Gather(error) => Some(error),
            Self::ResourceNotFound { .. } | Self::CharacterNotPlaced | Self::OutOfRange { .. } => {
                None
            }
        }
    }
}

impl From<GatherError> for ResourceChunkError {
    fn from(error: GatherError) -> Self {
        Self::Gather(error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PlacedResourceNode {
    position: TileCoord,
    kind: ResourceKindId,
    node: ResourceNode,
}

/// Mutable resource deposits associated with one generated chunk.
///
/// Construct once when a chunk's runtime state is first loaded. Keep the value
/// in the application's chunk-state cache while players can interact with it.
/// Reconstructing it from the generator resets depletion; persistence must
/// restore saved node state before exposing a reloaded chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceChunk {
    coord: ChunkCoord,
    nodes: Vec<PlacedResourceNode>,
}

impl ResourceChunk {
    /// Generates this chunk's resource nodes and resolves them to gameplay items.
    pub fn generate(
        generator: &ResourcePlacementGenerator,
        coord: ChunkCoord,
        item_map: &ResourceItemMap,
    ) -> Result<Self, ResourceChunkBuildError> {
        let spawns = generator.generate_chunk(coord)?;
        let mut nodes = Vec::with_capacity(spawns.len());
        let mut ids = HashSet::with_capacity(spawns.len());

        for spawn in spawns {
            let id = ResourceNodeId::new(spawn.id());
            if !ids.insert(id) {
                return Err(ResourceChunkBuildError::DuplicateNodeId(id));
            }
            let item = item_map
                .get(spawn.kind())
                .ok_or(ResourceChunkBuildError::MissingItemMapping(spawn.kind()))?;
            let node = ResourceNode::new(id, item, spawn.units(), spawn.yield_per_unit())?;
            nodes.push(PlacedResourceNode {
                position: spawn.position(),
                kind: spawn.kind(),
                node,
            });
        }

        Ok(Self { coord, nodes })
    }

    #[must_use]
    pub const fn coord(&self) -> ChunkCoord {
        self.coord
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Returns the current node state at a tile for a particular resource kind.
    #[must_use]
    pub fn resource_at(&self, position: TileCoord, kind: ResourceKindId) -> Option<&ResourceNode> {
        self.find_index(position, kind)
            .map(|index| &self.nodes[index].node)
    }

    /// Gathers from a deposit at an absolute world tile coordinate.
    ///
    /// The character gather operation owns the all-or-nothing inventory/depletion transition.
    /// Position and range are validated here; tools, ownership, permissions, and
    /// cooldowns remain caller rules. The range is an inclusive Euclidean radius
    /// measured in tiles.
    pub fn gather_at(
        &mut self,
        character: &mut super::character::Character,
        catalog: &ItemCatalog,
        position: TileCoord,
        kind: ResourceKindId,
        units: u32,
        range: super::character::InteractionRange,
    ) -> Result<GatherOutcome, ResourceChunkError> {
        let index = self
            .find_index(position, kind)
            .ok_or(ResourceChunkError::ResourceNotFound { position, kind })?;

        let character_position = character
            .position()
            .ok_or(ResourceChunkError::CharacterNotPlaced)?;
        if !character.can_reach(position, range) {
            return Err(ResourceChunkError::OutOfRange {
                character: character_position,
                target: position,
                range: range.radius_tiles(),
            });
        }

        character
            .gather(&mut self.nodes[index].node, catalog, units)
            .map_err(ResourceChunkError::Gather)
    }

    fn find_index(&self, position: TileCoord, kind: ResourceKindId) -> Option<usize> {
        if position.to_chunk().0 != self.coord {
            return None;
        }
        self.nodes
            .binary_search_by_key(&(position.y, position.x, kind), |entry| {
                (entry.position.y, entry.position.x, entry.kind)
            })
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Character, CharacterId, InteractionRange, Inventory, ItemDefinition};
    use crate::world::{CHUNK_SIZE, ResourceRule, WorldSeed};

    const ORE_KIND: ResourceKindId = ResourceKindId::new(4);
    const WOOD_KIND: ResourceKindId = ResourceKindId::new(8);
    const ORE_ITEM: ItemId = ItemId::new(40);
    const WOOD_ITEM: ItemId = ItemId::new(80);

    fn generator() -> ResourcePlacementGenerator {
        ResourcePlacementGenerator::new(
            WorldSeed::new(0xC0FFEE),
            vec![
                ResourceRule::new(ORE_KIND, 1_000_000, 3, 3, 2).unwrap(),
                ResourceRule::new(WOOD_KIND, 1_000_000, 2, 2, 1).unwrap(),
            ],
        )
        .unwrap()
    }

    fn item_map() -> ResourceItemMap {
        let mut map = ResourceItemMap::new();
        map.register(ORE_KIND, ORE_ITEM).unwrap();
        map.register(WOOD_KIND, WOOD_ITEM).unwrap();
        map
    }

    fn catalog() -> ItemCatalog {
        let mut catalog = ItemCatalog::new();
        catalog
            .register(ItemDefinition::new(ORE_ITEM, 20).unwrap())
            .unwrap();
        catalog
            .register(ItemDefinition::new(WOOD_ITEM, 20).unwrap())
            .unwrap();
        catalog
    }

    fn character() -> Character {
        let mut character = Character::new(CharacterId::new(1), Inventory::new(4));
        character.set_position(TileCoord::new(12, 19));
        character
    }

    #[test]
    fn generated_chunk_resolves_resource_kinds_to_gatherable_items() {
        let chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(-1, 2), &item_map()).unwrap();
        assert_eq!(chunk.coord(), ChunkCoord::new(-1, 2));
        assert_eq!(chunk.len(), (CHUNK_SIZE * CHUNK_SIZE * 2) as usize);

        let position = TileCoord::new(-64, 128);
        assert_eq!(
            chunk.resource_at(position, ORE_KIND).unwrap().item(),
            ORE_ITEM
        );
        assert_eq!(
            chunk.resource_at(position, WOOD_KIND).unwrap().item(),
            WOOD_ITEM
        );
    }

    #[test]
    fn gathering_by_world_position_depletes_the_actual_chunk_node() {
        let mut chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &item_map()).unwrap();
        let position = TileCoord::new(12, 19);
        let mut character = character();

        let outcome = chunk
            .gather_at(
                &mut character,
                &catalog(),
                position,
                ORE_KIND,
                2,
                InteractionRange::new(0),
            )
            .unwrap();
        assert_eq!(outcome.items_received(), 4);
        assert_eq!(outcome.remaining_units(), 1);
        assert_eq!(
            chunk
                .resource_at(position, ORE_KIND)
                .unwrap()
                .remaining_units(),
            1
        );
        assert_eq!(character.inventory().count(ORE_ITEM), 4);
    }

    #[test]
    fn depleted_nodes_remain_depleted_in_the_loaded_chunk() {
        let mut chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &item_map()).unwrap();
        let position = TileCoord::new(0, 0);
        let mut character = character();
        character.set_position(position);

        chunk
            .gather_at(
                &mut character,
                &catalog(),
                position,
                ORE_KIND,
                3,
                InteractionRange::new(0),
            )
            .unwrap();
        assert!(chunk.resource_at(position, ORE_KIND).unwrap().is_depleted());
        assert!(matches!(
            chunk.gather_at(
                &mut character,
                &catalog(),
                position,
                ORE_KIND,
                1,
                InteractionRange::new(0)
            ),
            Err(ResourceChunkError::Gather(
                GatherError::InsufficientResource {
                    requested: 1,
                    available: 0
                }
            ))
        ));
    }

    #[test]
    fn missing_item_mapping_prevents_partial_chunk_construction() {
        let mut map = ResourceItemMap::new();
        map.register(ORE_KIND, ORE_ITEM).unwrap();
        assert_eq!(
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &map).err(),
            Some(ResourceChunkBuildError::MissingItemMapping(WOOD_KIND))
        );
    }

    #[test]
    fn lookup_rejects_positions_outside_the_chunk() {
        let chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &item_map()).unwrap();
        assert!(chunk.resource_at(TileCoord::new(-1, 0), ORE_KIND).is_none());
    }

    #[test]
    fn duplicate_resource_kind_mappings_are_rejected() {
        let mut map = ResourceItemMap::new();
        map.register(ORE_KIND, ORE_ITEM).unwrap();
        assert_eq!(
            map.register(ORE_KIND, WOOD_ITEM),
            Err(ResourceItemMapError::DuplicateKind(ORE_KIND))
        );
    }

    #[test]
    fn gathering_requires_a_character_world_position() {
        let mut chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &item_map()).unwrap();
        let position = TileCoord::new(12, 19);
        let mut character = Character::new(CharacterId::new(3), Inventory::new(4));

        assert_eq!(
            chunk.gather_at(
                &mut character,
                &catalog(),
                position,
                ORE_KIND,
                1,
                InteractionRange::new(1)
            ),
            Err(ResourceChunkError::CharacterNotPlaced)
        );
        assert_eq!(
            chunk
                .resource_at(position, ORE_KIND)
                .unwrap()
                .remaining_units(),
            3
        );
    }

    #[test]
    fn gathering_rejects_targets_outside_interaction_range_without_mutation() {
        let mut chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &item_map()).unwrap();
        let position = TileCoord::new(12, 19);
        let mut character = character();
        character.set_position(TileCoord::new(10, 19));

        assert_eq!(
            chunk.gather_at(
                &mut character,
                &catalog(),
                position,
                ORE_KIND,
                1,
                InteractionRange::new(1)
            ),
            Err(ResourceChunkError::OutOfRange {
                character: TileCoord::new(10, 19),
                target: position,
                range: 1,
            })
        );
        assert_eq!(
            chunk
                .resource_at(position, ORE_KIND)
                .unwrap()
                .remaining_units(),
            3
        );
        assert!(character.inventory().slots().is_empty());
    }

    #[test]
    fn failed_inventory_insert_does_not_deplete_world_resource() {
        let mut chunk =
            ResourceChunk::generate(&generator(), ChunkCoord::new(0, 0), &item_map()).unwrap();
        let position = TileCoord::new(0, 0);
        let mut character = Character::new(CharacterId::new(2), Inventory::new(0));
        character.set_position(position);
        let before = chunk
            .resource_at(position, ORE_KIND)
            .unwrap()
            .remaining_units();

        assert!(matches!(
            chunk.gather_at(
                &mut character,
                &catalog(),
                position,
                ORE_KIND,
                1,
                InteractionRange::new(0)
            ),
            Err(ResourceChunkError::Gather(GatherError::Inventory(_)))
        ));
        assert_eq!(
            chunk
                .resource_at(position, ORE_KIND)
                .unwrap()
                .remaining_units(),
            before
        );
    }
}
