//! Deterministic, chunk-local placement of regenerable resource descriptors.
//!
//! This module describes where deposits exist. Mutable depletion state belongs
//! to the gameplay/application layer and must not be written back into generated
//! terrain data.

use super::random::mix64;
use crate::world::{CHUNK_SIZE, ChunkCoord, TileCoord, WorldSeed};
use std::error::Error;
use std::fmt;

/// Stable stream domain reserved for resource placement.
const RESOURCE_PLACEMENT_STREAM: u64 = 0x5245_534F_5552_4345;
/// Changes when the placement algorithm or its hash layout changes.
pub const RESOURCE_PLACEMENT_VERSION: u32 = 1;
const DENSITY_SCALE: u32 = 1_000_000;

/// A stable content identifier for a resource kind.
///
/// The application maps this identifier to a gameplay `ItemId`; world
/// generation intentionally does not depend on the item catalog.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ResourceKindId(u16);

impl ResourceKindId {
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }
}

/// Rules for placing one kind of resource deposit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceRule {
    kind: ResourceKindId,
    density_per_million: u32,
    min_units: u32,
    max_units: u32,
    yield_per_unit: u32,
}

impl ResourceRule {
    pub fn new(
        kind: ResourceKindId,
        density_per_million: u32,
        min_units: u32,
        max_units: u32,
        yield_per_unit: u32,
    ) -> Result<Self, ResourcePlacementError> {
        if density_per_million > DENSITY_SCALE
            || min_units == 0
            || min_units > max_units
            || yield_per_unit == 0
        {
            return Err(ResourcePlacementError::InvalidRule);
        }

        Ok(Self {
            kind,
            density_per_million,
            min_units,
            max_units,
            yield_per_unit,
        })
    }

    #[must_use]
    pub const fn kind(self) -> ResourceKindId {
        self.kind
    }

    #[must_use]
    pub const fn density_per_million(self) -> u32 {
        self.density_per_million
    }

    #[must_use]
    pub const fn min_units(self) -> u32 {
        self.min_units
    }

    #[must_use]
    pub const fn max_units(self) -> u32 {
        self.max_units
    }

    #[must_use]
    pub const fn yield_per_unit(self) -> u32 {
        self.yield_per_unit
    }
}

/// Configuration errors for deterministic resource placement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourcePlacementError {
    InvalidRule,
    DuplicateResourceKind(ResourceKindId),
    CoordinateOverflow(ChunkCoord),
}

impl fmt::Display for ResourcePlacementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule => formatter.write_str(
                "resource density, unit range, or yield is outside its valid range",
            ),
            Self::DuplicateResourceKind(kind) => {
                write!(formatter, "resource kind {} is configured more than once", kind.value())
            }
            Self::CoordinateOverflow(coord) => write!(
                formatter,
                "chunk coordinate ({}, {}) exceeds the representable tile grid",
                coord.x, coord.y
            ),
        }
    }
}

impl Error for ResourcePlacementError {}

/// Immutable description of a deposit generated at an absolute tile position.
///
/// `id` is stable for a fixed world seed, placement version, resource kind,
/// and position. The application can use it to key separately persisted
/// depletion state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceSpawn {
    id: u64,
    kind: ResourceKindId,
    position: TileCoord,
    units: u32,
    yield_per_unit: u32,
}

impl ResourceSpawn {
    #[must_use]
    pub const fn id(self) -> u64 {
        self.id
    }

    #[must_use]
    pub const fn kind(self) -> ResourceKindId {
        self.kind
    }

    #[must_use]
    pub const fn position(self) -> TileCoord {
        self.position
    }

    #[must_use]
    pub const fn units(self) -> u32 {
        self.units
    }

    #[must_use]
    pub const fn yield_per_unit(self) -> u32 {
        self.yield_per_unit
    }
}

/// Generates deterministic resource descriptors without mutating world data.
#[derive(Clone, Debug)]
pub struct ResourcePlacementGenerator {
    seed: WorldSeed,
    rules: Vec<ResourceRule>,
}

impl ResourcePlacementGenerator {
    /// Creates a generator with unique resource kinds and canonical rule order.
    pub fn new(
        seed: WorldSeed,
        mut rules: Vec<ResourceRule>,
    ) -> Result<Self, ResourcePlacementError> {
        rules.sort_unstable_by_key(|rule| rule.kind);
        for pair in rules.windows(2) {
            if pair[0].kind == pair[1].kind {
                return Err(ResourcePlacementError::DuplicateResourceKind(
                    pair[0].kind,
                ));
            }
        }

        Ok(Self { seed, rules })
    }

    /// Generates all configured deposits in one chunk in row-major order.
    ///
    /// Each tile/resource pair is hashed independently. Results therefore do
    /// not depend on chunk request order, iteration history, or draws made by
    /// other procedural systems.
    pub fn generate_chunk(
        &self,
        coord: ChunkCoord,
    ) -> Result<Vec<ResourceSpawn>, ResourcePlacementError> {
        let origin = coord
            .origin()
            .ok_or(ResourcePlacementError::CoordinateOverflow(coord))?;
        let mut spawns = Vec::new();

        for y in 0..CHUNK_SIZE {
            let world_y = origin
                .y
                .checked_add(y)
                .ok_or(ResourcePlacementError::CoordinateOverflow(coord))?;
            for x in 0..CHUNK_SIZE {
                let world_x = origin
                    .x
                    .checked_add(x)
                    .ok_or(ResourcePlacementError::CoordinateOverflow(coord))?;
                let position = TileCoord::new(world_x, world_y);

                for rule in &self.rules {
                    let placement = tile_hash(
                        self.seed,
                        position,
                        rule.kind,
                        RESOURCE_PLACEMENT_STREAM,
                    );
                    if !passes_density(placement, rule.density_per_million) {
                        continue;
                    }

                    let quantity_hash = tile_hash(
                        self.seed,
                        position,
                        rule.kind,
                        RESOURCE_PLACEMENT_STREAM ^ 0x5155_414E_5449_5459,
                    );
                    let id_hash = tile_hash(
                        self.seed,
                        position,
                        rule.kind,
                        RESOURCE_PLACEMENT_STREAM ^ u64::from(RESOURCE_PLACEMENT_VERSION),
                    );
                    let span = u64::from(rule.max_units) - u64::from(rule.min_units) + 1;
                    let offset = ((u128::from(quantity_hash) * u128::from(span)) >> 64) as u64;
                    let units = rule.min_units + offset as u32;

                    spawns.push(ResourceSpawn {
                        id: id_hash,
                        kind: rule.kind,
                        position,
                        units,
                        yield_per_unit: rule.yield_per_unit,
                    });
                }
            }
        }

        Ok(spawns)
    }
}

fn tile_hash(seed: WorldSeed, position: TileCoord, kind: ResourceKindId, domain: u64) -> u64 {
    let mut value = mix64(seed.value() ^ mix64(RESOURCE_PLACEMENT_STREAM));
    value = mix64(value ^ (position.x as u64));
    value = mix64(value ^ (position.y as u64).rotate_left(23));
    value = mix64(value ^ u64::from(kind.value()).rotate_left(41));
    mix64(value ^ domain)
}

fn passes_density(hash: u64, density_per_million: u32) -> bool {
    u128::from(hash) * u128::from(DENSITY_SCALE)
        < u128::from(density_per_million) * (u128::from(u64::MAX) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORE: ResourceKindId = ResourceKindId::new(7);
    const WOOD: ResourceKindId = ResourceKindId::new(2);

    fn rule(kind: ResourceKindId, density: u32) -> ResourceRule {
        ResourceRule::new(kind, density, 2, 9, 3).unwrap()
    }

    fn generator(seed: u64) -> ResourcePlacementGenerator {
        ResourcePlacementGenerator::new(
            WorldSeed::new(seed),
            vec![rule(ORE, 100_000), rule(WOOD, 250_000)],
        )
        .unwrap()
    }

    #[test]
    fn same_seed_and_chunk_reproduce_identical_spawns() {
        let first = generator(42);
        let second = generator(42);
        let coord = ChunkCoord::new(-3, 8);

        assert_eq!(
            first.generate_chunk(coord).unwrap(),
            second.generate_chunk(coord).unwrap()
        );
    }

    #[test]
    fn chunk_request_order_does_not_change_placement() {
        let generator = generator(42);
        let first = generator.generate_chunk(ChunkCoord::new(1, -2)).unwrap();
        let _ = generator.generate_chunk(ChunkCoord::new(-20, 17)).unwrap();
        let last = generator.generate_chunk(ChunkCoord::new(1, -2)).unwrap();

        assert_eq!(first, last);
    }

    #[test]
    fn placement_is_stable_across_negative_chunk_boundaries() {
        let generator = ResourcePlacementGenerator::new(
            WorldSeed::new(9),
            vec![rule(ORE, DENSITY_SCALE)],
        )
        .unwrap();
        let left = generator.generate_chunk(ChunkCoord::new(-1, 0)).unwrap();
        let right = generator.generate_chunk(ChunkCoord::new(0, 0)).unwrap();

        assert_eq!(left.len(), (CHUNK_SIZE * CHUNK_SIZE) as usize);
        assert_eq!(right.len(), (CHUNK_SIZE * CHUNK_SIZE) as usize);
        assert_eq!(left.last().unwrap().position(), TileCoord::new(-1, 63));
        assert_eq!(right.first().unwrap().position(), TileCoord::new(0, 0));
    }

    #[test]
    fn zero_and_full_density_have_exact_expected_behavior() {
        let empty = ResourcePlacementGenerator::new(
            WorldSeed::new(1),
            vec![rule(ORE, 0)],
        )
        .unwrap();
        let full = ResourcePlacementGenerator::new(
            WorldSeed::new(1),
            vec![rule(ORE, DENSITY_SCALE)],
        )
        .unwrap();

        assert!(empty.generate_chunk(ChunkCoord::new(0, 0)).unwrap().is_empty());
        assert_eq!(
            full.generate_chunk(ChunkCoord::new(0, 0)).unwrap().len(),
            (CHUNK_SIZE * CHUNK_SIZE) as usize
        );
    }

    #[test]
    fn spawns_are_row_major_and_quantities_respect_the_rule() {
        let generator = generator(7);
        let spawns = generator.generate_chunk(ChunkCoord::new(0, 0)).unwrap();

        assert!(spawns.windows(2).all(|pair| {
            (pair[0].position().y, pair[0].position().x, pair[0].kind())
                <= (pair[1].position().y, pair[1].position().x, pair[1].kind())
        }));
        assert!(spawns.iter().all(|spawn| (2..=9).contains(&spawn.units())));
        assert!(spawns.iter().all(|spawn| spawn.yield_per_unit() == 3));
    }

    #[test]
    fn resource_kind_and_position_produce_stable_distinct_ids() {
        let generator = ResourcePlacementGenerator::new(
            WorldSeed::new(12),
            vec![rule(ORE, DENSITY_SCALE), rule(WOOD, DENSITY_SCALE)],
        )
        .unwrap();
        let spawns = generator.generate_chunk(ChunkCoord::new(0, 0)).unwrap();

        assert_ne!(spawns[0].id(), spawns[1].id());
        assert_ne!(spawns[0].id(), spawns[2].id());
    }

    #[test]
    fn rejects_invalid_rules_and_duplicate_kinds() {
        assert_eq!(
            ResourceRule::new(ORE, DENSITY_SCALE + 1, 1, 2, 1),
            Err(ResourcePlacementError::InvalidRule)
        );
        assert_eq!(
            ResourceRule::new(ORE, 1, 0, 2, 1),
            Err(ResourcePlacementError::InvalidRule)
        );
        assert_eq!(
            ResourceRule::new(ORE, 1, 2, 1, 1),
            Err(ResourcePlacementError::InvalidRule)
        );
        assert_eq!(
            ResourceRule::new(ORE, 1, 1, 2, 0),
            Err(ResourcePlacementError::InvalidRule)
        );

        assert_eq!(
            ResourcePlacementGenerator::new(
                WorldSeed::new(1),
                vec![rule(ORE, 1), rule(ORE, 2)]
            )
            .err(),
            Some(ResourcePlacementError::DuplicateResourceKind(ORE))
        );
    }

    #[test]
    fn rejects_chunk_coordinate_overflow() {
        let generator = generator(1);
        let coord = ChunkCoord::new(i64::MAX / CHUNK_SIZE + 1, 0);

        assert_eq!(
            generator.generate_chunk(coord).unwrap_err(),
            ResourcePlacementError::CoordinateOverflow(coord)
        );
    }
}
