//! Small reproducible workload for comparing chunk-cache changes.
//!
//! Run with: cargo run --release -p engine --example cache_workload

use engine::world::{CacheConfig, Chunk, ChunkCache, ChunkCoord, TileId};
use std::hint::black_box;
use std::time::Instant;

const INITIAL_CHUNKS: i64 = 1_024;
const HOT_READS: usize = 100_000;
const CHURN_CHUNKS: i64 = 512;

fn make_chunk(x: i64) -> Chunk {
    let tile = TileId::new((x.rem_euclid(8)) as u16);
    let tiles = vec![tile; 64 * 64];
    Chunk::from_tiles(ChunkCoord::new(x, 0), &tiles).expect("valid chunk dimensions")
}

fn report(label: &str, operations: usize, elapsed: std::time::Duration) {
    let seconds = elapsed.as_secs_f64();
    let rate = operations as f64 / seconds;
    println!("{label}: {operations} operations in {seconds:.3}s ({rate:.0}/s)");
}

fn main() {
    let sample = make_chunk(0);
    let chunk_bytes = sample.estimated_memory_bytes();
    let budget = chunk_bytes * INITIAL_CHUNKS as usize;
    let mut cache = ChunkCache::new(CacheConfig::new(budget));

    let started = Instant::now();
    for x in 0..INITIAL_CHUNKS {
        let report = cache
            .insert(make_chunk(x))
            .expect("unique chunk coordinate");
        assert!(!report.over_budget);
    }
    report("initial fill", INITIAL_CHUNKS as usize, started.elapsed());

    let started = Instant::now();
    for index in 0..HOT_READS {
        let coord = ChunkCoord::new((index as i64) % INITIAL_CHUNKS, 0);
        drop(black_box(cache.get(coord)));
    }
    report("cache reads", HOT_READS, started.elapsed());

    let started = Instant::now();
    for x in INITIAL_CHUNKS..(INITIAL_CHUNKS + CHURN_CHUNKS) {
        let report = cache
            .insert(make_chunk(x))
            .expect("unique chunk coordinate");
        assert!(!report.over_budget);
        black_box(report.evicted);
    }
    report(
        "insert with LRU eviction",
        CHURN_CHUNKS as usize,
        started.elapsed(),
    );

    println!(
        "retained {} chunks; estimated chunk bytes: {} / {}",
        cache.len(),
        cache.estimated_memory_bytes(),
        cache.memory_budget_bytes()
    );
}
