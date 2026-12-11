//! Bounded in-memory chunk cache with LRU eviction and explicit dirty tracking.

use super::chunk::Chunk;
use super::coordinates::ChunkCoord;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// A shared handle pins a chunk while it is held.
pub type ChunkHandle = Arc<RwLock<Chunk>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CacheConfig {
    pub memory_budget_bytes: usize,
}

impl CacheConfig {
    #[must_use]
    pub const fn new(memory_budget_bytes: usize) -> Self {
        Self {
            memory_budget_bytes,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InsertReport {
    pub evicted: Vec<ChunkCoord>,
    pub estimated_bytes: usize,
    pub over_budget: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemoveError {
    NotFound,
    Dirty,
    Pinned,
}

#[derive(Debug)]
struct Entry {
    handle: ChunkHandle,
    estimated_bytes: usize,
    last_used: u64,
    dirty: bool,
}

/// Single-owner cache metadata with independently locked chunk contents.
/// Wrap the cache in a lock when sharing cache operations across threads.
#[derive(Debug)]
pub struct ChunkCache {
    config: CacheConfig,
    entries: HashMap<ChunkCoord, Entry>,
    estimated_bytes: usize,
    clock: u64,
}

impl ChunkCache {
    #[must_use]
    pub fn new(config: CacheConfig) -> Self {
        Self {
            config,
            entries: HashMap::new(),
            estimated_bytes: 0,
            clock: 0,
        }
    }

    #[must_use]
    pub const fn memory_budget_bytes(&self) -> usize {
        self.config.memory_budget_bytes
    }

    /// Estimate includes Chunk and owned Vec capacities, not allocator or cache overhead.
    #[must_use]
    pub const fn estimated_memory_bytes(&self) -> usize {
        self.estimated_bytes
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&mut self, coord: ChunkCoord) -> Option<ChunkHandle> {
        self.tick();
        let entry = self.entries.get_mut(&coord)?;
        entry.last_used = self.clock;
        Some(Arc::clone(&entry.handle))
    }

    /// Refresh after a caller changes chunk data through a handle.
    /// Returns the resulting over-budget state, or None if the chunk is absent/locked.
    pub fn refresh_size(&mut self, coord: ChunkCoord) -> Option<bool> {
        let entry = self.entries.get_mut(&coord)?;
        let actual = entry.handle.read().ok()?.estimated_memory_bytes();
        self.estimated_bytes = self
            .estimated_bytes
            .saturating_sub(entry.estimated_bytes)
            .saturating_add(actual);
        entry.estimated_bytes = actual;
        self.evict_to_budget(None);
        Some(self.estimated_bytes > self.config.memory_budget_bytes)
    }

    /// Duplicate coordinates are rejected; existing handles are never replaced.
    pub fn insert(&mut self, chunk: Chunk) -> Result<InsertReport, Chunk> {
        let coord = chunk.coord();
        if self.entries.contains_key(&coord) {
            return Err(chunk);
        }
        self.tick();
        let estimated_bytes = chunk.estimated_memory_bytes();
        self.entries.insert(
            coord,
            Entry {
                handle: Arc::new(RwLock::new(chunk)),
                estimated_bytes,
                last_used: self.clock,
                dirty: false,
            },
        );
        self.estimated_bytes = self.estimated_bytes.saturating_add(estimated_bytes);
        let evicted = self.evict_to_budget(Some(coord));
        Ok(InsertReport {
            evicted,
            estimated_bytes: self.estimated_bytes,
            over_budget: self.estimated_bytes > self.config.memory_budget_bytes,
        })
    }

    pub fn mark_dirty(&mut self, coord: ChunkCoord) -> bool {
        self.entries.get_mut(&coord).is_some_and(|entry| {
            entry.dirty = true;
            true
        })
    }

    /// Call only after the application has successfully persisted this chunk.
    pub fn mark_clean(&mut self, coord: ChunkCoord) -> bool {
        self.entries.get_mut(&coord).is_some_and(|entry| {
            entry.dirty = false;
            true
        })
    }

    #[must_use]
    pub fn is_dirty(&self, coord: ChunkCoord) -> Option<bool> {
        self.entries.get(&coord).map(|entry| entry.dirty)
    }

    pub fn remove(&mut self, coord: ChunkCoord) -> Result<Chunk, RemoveError> {
        let entry = self.entries.get(&coord).ok_or(RemoveError::NotFound)?;
        if entry.dirty {
            return Err(RemoveError::Dirty);
        }
        if Arc::strong_count(&entry.handle) != 1 {
            return Err(RemoveError::Pinned);
        }
        let entry = self.entries.remove(&coord).expect("entry was checked");
        self.estimated_bytes = self.estimated_bytes.saturating_sub(entry.estimated_bytes);
        Arc::try_unwrap(entry.handle)
            .map_err(|_| RemoveError::Pinned)?
            .into_inner()
            .map_err(|_| RemoveError::Pinned)
    }

    fn evict_to_budget(&mut self, protected: Option<ChunkCoord>) -> Vec<ChunkCoord> {
        let mut evicted = Vec::new();
        while self.estimated_bytes > self.config.memory_budget_bytes {
            let candidate = self
                .entries
                .iter()
                .filter(|(coord, entry)| {
                    Some(**coord) != protected
                        && !entry.dirty
                        && Arc::strong_count(&entry.handle) == 1
                })
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(coord, _)| *coord);
            let Some(candidate) = candidate else {
                break;
            };
            if let Some(entry) = self.entries.remove(&candidate) {
                self.estimated_bytes = self.estimated_bytes.saturating_sub(entry.estimated_bytes);
                evicted.push(candidate);
            }
        }
        evicted
    }

    fn tick(&mut self) {
        if self.clock == u64::MAX {
            let mut ordered: Vec<_> = self
                .entries
                .iter()
                .map(|(coord, entry)| (*coord, entry.last_used))
                .collect();
            ordered.sort_unstable_by_key(|(_, used)| *used);
            for (rank, (coord, _)) in ordered.into_iter().enumerate() {
                if let Some(entry) = self.entries.get_mut(&coord) {
                    entry.last_used = rank as u64;
                }
            }
            self.clock = self.entries.len() as u64;
        } else {
            self.clock += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::chunk::TileId;
    use crate::world::coordinates::LocalTileCoord;

    fn chunk(x: i64, tile: u16) -> Chunk {
        Chunk::from_tiles(ChunkCoord::new(x, 0), &vec![TileId::new(tile); 4096]).unwrap()
    }

    fn one_chunk_budget() -> usize {
        chunk(0, 1).estimated_memory_bytes()
    }

    fn two_chunk_budget() -> usize {
        one_chunk_budget() * 2
    }

    #[test]
    fn evicts_least_recently_used_unpinned_chunk() {
        let mut cache = ChunkCache::new(CacheConfig::new(two_chunk_budget()));
        cache.insert(chunk(0, 1)).unwrap();
        cache.insert(chunk(1, 2)).unwrap();
        drop(cache.get(ChunkCoord::new(0, 0)));
        let report = cache.insert(chunk(2, 3)).unwrap();
        assert_eq!(report.evicted, vec![ChunkCoord::new(1, 0)]);
        assert!(cache.get(ChunkCoord::new(0, 0)).is_some());
    }

    #[test]
    fn outstanding_handles_pin_entries_and_can_force_over_budget() {
        let mut cache = ChunkCache::new(CacheConfig::new(one_chunk_budget()));
        cache.insert(chunk(0, 1)).unwrap();
        let handle = cache.get(ChunkCoord::new(0, 0)).unwrap();
        assert!(cache.insert(chunk(1, 2)).unwrap().over_budget);
        drop(handle);
        assert!(!cache.insert(chunk(2, 3)).unwrap().over_budget);
        assert!(!cache.entries.contains_key(&ChunkCoord::new(0, 0)));
    }

    #[test]
    fn dirty_entries_are_protected_until_marked_clean() {
        let mut cache = ChunkCache::new(CacheConfig::new(one_chunk_budget()));
        cache.insert(chunk(0, 1)).unwrap();
        assert!(cache.mark_dirty(ChunkCoord::new(0, 0)));
        assert!(cache.insert(chunk(1, 2)).unwrap().over_budget);
        assert!(cache.mark_clean(ChunkCoord::new(0, 0)));
        assert!(!cache.insert(chunk(2, 3)).unwrap().over_budget);
    }

    #[test]
    fn explicit_removal_checks_dirty_and_pinned_state() {
        let mut cache = ChunkCache::new(CacheConfig::new(usize::MAX));
        cache.insert(chunk(0, 1)).unwrap();
        cache.mark_dirty(ChunkCoord::new(0, 0));
        assert_eq!(
            cache.remove(ChunkCoord::new(0, 0)).unwrap_err(),
            RemoveError::Dirty
        );
        cache.mark_clean(ChunkCoord::new(0, 0));
        let handle = cache.get(ChunkCoord::new(0, 0)).unwrap();
        assert_eq!(
            cache.remove(ChunkCoord::new(0, 0)).unwrap_err(),
            RemoveError::Pinned
        );
        drop(handle);
        assert_eq!(
            cache.remove(ChunkCoord::new(0, 0)).unwrap().coord(),
            ChunkCoord::new(0, 0)
        );
    }

    #[test]
    fn duplicate_insert_does_not_replace_existing_entry() {
        let mut cache = ChunkCache::new(CacheConfig::new(usize::MAX));
        cache.insert(chunk(0, 1)).unwrap();
        let rejected = cache.insert(chunk(0, 2)).unwrap_err();
        assert_eq!(rejected.tile_at(LocalTileCoord::new(0, 0)), TileId::new(2));
        assert_eq!(
            cache
                .get(ChunkCoord::new(0, 0))
                .unwrap()
                .read()
                .unwrap()
                .tile_at(LocalTileCoord::new(0, 0)),
            TileId::new(1)
        );
    }

    #[test]
    fn zero_budget_retains_new_chunk_and_reports_over_budget() {
        let mut cache = ChunkCache::new(CacheConfig::new(0));
        assert!(cache.insert(chunk(0, 1)).unwrap().over_budget);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn refresh_size_tracks_override_allocation_growth() {
        let mut cache = ChunkCache::new(CacheConfig::new(usize::MAX));
        cache.insert(chunk(0, 1)).unwrap();
        let handle = cache.get(ChunkCoord::new(0, 0)).unwrap();
        let before = cache.estimated_memory_bytes();
        {
            let mut value = handle.write().unwrap();
            for index in 0..100 {
                let x = (index % 64) as u8;
                let y = (index / 64) as u8;
                value.set_tile(LocalTileCoord::new(x, y), TileId::new(2));
            }
        }
        assert_eq!(cache.refresh_size(ChunkCoord::new(0, 0)), Some(false));
        assert!(cache.estimated_memory_bytes() > before);
    }
}
