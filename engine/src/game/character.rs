//! Character identity, position, and owned gameplay state.

use super::inventory::Inventory;
use crate::world::{ChunkCoord, TileCoord, WorldSiteId};

/// Stable identifier for a character.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CharacterId(u64);

impl CharacterId {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// A character's discrete gameplay location.
///
/// Chunk coordinates identify broad world locations; a site identity selects
/// a specific destination within the world. Tile coordinates are retained only
/// for transitional spatial APIs and internal world calculations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterLocation {
    Chunk(ChunkCoord),
    Site(WorldSiteId),
}

/// Maximum tile distance allowed for a world interaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InteractionRange(u32);

impl InteractionRange {
    #[must_use]
    pub const fn new(radius_tiles: u32) -> Self {
        Self(radius_tiles)
    }

    #[must_use]
    pub const fn radius_tiles(self) -> u32 {
        self.0
    }
}

/// A player character and the inventory and world position owned by that character.
///
/// Position is absent until the application places the character in the world.
/// Identity is assigned by the application layer; this type deliberately does
/// not contain account, transport, persistence, or session information.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Character {
    id: CharacterId,
    inventory: Inventory,
    location: CharacterLocation,
    position: Option<TileCoord>,
}

impl Character {
    #[must_use]
    pub const fn new(id: CharacterId, inventory: Inventory) -> Self {
        Self {
            id,
            inventory,
            location: CharacterLocation::Chunk(ChunkCoord::new(0, 0)),
            position: None,
        }
    }

    #[must_use]
    pub const fn id(&self) -> CharacterId {
        self.id
    }

    #[must_use]
    pub const fn location(&self) -> CharacterLocation {
        self.location
    }

    /// Changes the character's discrete gameplay location.
    ///
    /// Travel eligibility and costs are application/gameplay rules; this setter
    /// only records the validated destination.
    pub fn set_location(&mut self, location: CharacterLocation) {
        self.location = location;
    }

    #[must_use]
    pub const fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    #[must_use]
    pub const fn position(&self) -> Option<TileCoord> {
        self.position
    }

    /// Places or moves the character to an absolute world tile coordinate.
    pub fn set_position(&mut self, position: TileCoord) {
        self.position = Some(position);
    }

    /// Removes the character from the world without changing its inventory.
    pub fn clear_position(&mut self) {
        self.position = None;
    }

    /// Returns whether the target lies within the inclusive Euclidean range.
    ///
    /// The comparison uses widened integer arithmetic and does not overflow
    /// for any pair of representable world coordinates.
    #[must_use]
    pub fn can_reach(&self, target: TileCoord, range: InteractionRange) -> bool {
        let Some(position) = self.position else {
            return false;
        };
        let dx = (i128::from(position.x) - i128::from(target.x)).unsigned_abs();
        let dy = (i128::from(position.y) - i128::from(target.y)).unsigned_abs();
        let radius = u128::from(range.0);
        if dx > radius || dy > radius {
            return false;
        }
        dx * dx + dy * dy <= radius * radius
    }

    pub(crate) fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.inventory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn character() -> Character {
        Character::new(CharacterId::new(42), Inventory::new(12))
    }

    #[test]
    fn character_keeps_its_identity_and_owned_inventory() {
        let character = character();
        assert_eq!(character.id(), CharacterId::new(42));
        assert_eq!(character.id().value(), 42);
        assert_eq!(character.inventory().slot_capacity(), 12);
        assert!(character.inventory().slots().is_empty());
        assert_eq!(character.position(), None);
        assert_eq!(
            character.location(),
            CharacterLocation::Chunk(ChunkCoord::new(0, 0))
        );
    }

    #[test]
    fn character_can_change_its_chunk_location() {
        let mut character = character();
        let destination = CharacterLocation::Chunk(ChunkCoord::new(-2, 5));
        character.set_location(destination);
        assert_eq!(character.location(), destination);
    }

    #[test]
    fn range_is_inclusive_and_uses_euclidean_distance() {
        let mut character = character();
        character.set_position(TileCoord::new(10, 10));
        let range = InteractionRange::new(5);
        assert!(character.can_reach(TileCoord::new(13, 14), range));
        assert!(character.can_reach(TileCoord::new(15, 10), range));
        assert!(!character.can_reach(TileCoord::new(14, 14), range));
    }

    #[test]
    fn range_handles_negative_and_extreme_coordinates_without_overflow() {
        let mut character = character();
        character.set_position(TileCoord::new(-1, -1));
        assert!(character.can_reach(TileCoord::new(0, 0), InteractionRange::new(2)));
        character.set_position(TileCoord::new(i64::MIN, i64::MIN));
        assert!(!character.can_reach(
            TileCoord::new(i64::MAX, i64::MAX),
            InteractionRange::new(u32::MAX)
        ));
    }

    #[test]
    fn character_without_world_position_cannot_reach_a_target() {
        assert!(!character().can_reach(TileCoord::new(0, 0), InteractionRange::new(1)));
    }

    #[test]
    fn clearing_position_does_not_change_inventory() {
        let mut character = character();
        character.set_position(TileCoord::new(3, 4));
        character.clear_position();
        assert_eq!(character.position(), None);
        assert_eq!(character.inventory().slot_capacity(), 12);
    }
}
