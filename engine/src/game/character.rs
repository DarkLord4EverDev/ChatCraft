//! Character identity and owned gameplay state.

use super::inventory::Inventory;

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

/// A player character and the inventory owned by that character.
///
/// Identity is assigned by the application layer. This type deliberately does
/// not contain account, transport, persistence, or session information.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Character {
    id: CharacterId,
    inventory: Inventory,
}

impl Character {
    #[must_use]
    pub const fn new(id: CharacterId, inventory: Inventory) -> Self {
        Self { id, inventory }
    }

    #[must_use]
    pub const fn id(&self) -> CharacterId {
        self.id
    }

    #[must_use]
    pub const fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub(crate) fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.inventory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_keeps_its_identity_and_owned_inventory() {
        let character = Character::new(CharacterId::new(42), Inventory::new(12));

        assert_eq!(character.id(), CharacterId::new(42));
        assert_eq!(character.id().value(), 42);
        assert_eq!(character.inventory().slot_capacity(), 12);
        assert!(character.inventory().slots().is_empty());
    }
}
