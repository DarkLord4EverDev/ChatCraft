use chatcraft_core::{ChunkCoord, WorldSeed};
use chatcraft_worldgen::{
    FastNoiseField, Noise2D, NoiseAlgorithm, NoiseConfig, TerrainGenerator,
};
use std::hint::black_box;
use std::time::{Duration, Instant};

const CHUNK_EDGE: usize = 64;
const LARGE_EDGE: usize = 256;
const WARM_UP: Duration = Duration::from_millis(250);
const MEASURE: Duration = Duration::from_secs(2);

fn measure_noise(algorithm: NoiseAlgorithm, edge: usize) -> (Duration, u64, f64) {
    let field = FastNoiseField::new(NoiseConfig::new(42, 0.006, algorithm))
        .expect("benchmark configuration is valid");
    let mut checksum = 0.0_f64;
    let start = Instant::now();

    while start.elapsed() < WARM_UP {
        checksum += sample_grid(&field, edge);
    }

    let start = Instant::now();
    let mut samples = 0_u64;
    while start.elapsed() < MEASURE {
        checksum += sample_grid(&field, edge);
        samples += (edge * edge) as u64;
    }

    (
        start.elapsed(),
        samples,
        black_box(checksum / samples.max(1) as f64),
    )
}

fn sample_grid(field: &impl Noise2D, edge: usize) -> f64 {
    let mut checksum = 0.0;
    for y in 0..edge {
        for x in 0..edge {
            checksum += field.sample(x as f64 * 0.73, y as f64 * 0.73);
        }
    }
    black_box(checksum)
}

fn measure_terrain_chunk() -> (Duration, u64, f64) {
    let generator =
        TerrainGenerator::new(WorldSeed::new(42)).expect("benchmark seed is valid");
    let mut checksum = 0.0;
    let mut chunks = 0_u64;
    let start = Instant::now();

    while start.elapsed() < WARM_UP {
        checksum += generator
            .generate_chunk(ChunkCoord::new(chunks as i64, 0))
            .expect("benchmark coordinates are valid")
            .samples()
            .iter()
            .map(|sample| sample.elevation)
            .sum::<f64>();
        chunks += 1;
    }

    let start = Instant::now();
    let mut measured_chunks = 0_u64;
    while start.elapsed() < MEASURE {
        checksum += generator
            .generate_chunk(ChunkCoord::new(chunks as i64, 0))
            .expect("benchmark coordinates are valid")
            .samples()
            .iter()
            .map(|sample| sample.elevation)
            .sum::<f64>();
        chunks += 1;
        measured_chunks += 1;
    }

    (
        start.elapsed(),
        measured_chunks,
        black_box(checksum / chunks.max(1) as f64),
    )
}

fn main() {
    println!("ChatCraft world-generation microbenchmarks");
    println!("Warm-up: {WARM_UP:?}; measurement window: {MEASURE:?}");
    println!("These are local measurements, not portable performance claims.");

    for edge in [CHUNK_EDGE, LARGE_EDGE] {
        for algorithm in [
            NoiseAlgorithm::Perlin,
            NoiseAlgorithm::OpenSimplex2,
            NoiseAlgorithm::OpenSimplex2S,
            NoiseAlgorithm::Value,
            NoiseAlgorithm::Cellular,
        ] {
            let (elapsed, samples, checksum) = measure_noise(algorithm, edge);
            let rate = samples as f64 / elapsed.as_secs_f64();
            println!(
                "{algorithm:?} {edge}x{edge}: {rate:.0} samples/s (checksum {checksum:.6})"
            );
        }
    }

    let (elapsed, chunks, checksum) = measure_terrain_chunk();
    println!(
        "two-layer 64x64 chunk: {:.2} chunks/s (checksum {checksum:.6})",
        chunks as f64 / elapsed.as_secs_f64()
    );
}
