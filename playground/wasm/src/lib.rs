//! Thin WebAssembly adapter for the browser playground.
//!
//! World fields and content generators are retained per seed across worker jobs.
//! Candidate chunks are cached in a small FIFO so location inspection can include
//! a complete one-chunk halo without repeatedly rebuilding nearby environments.

use engine::world::generator::Biome;
use engine::world::{
    BiomeRenderer, ChunkCoord, LocationCatalog, LocationGenerator, SiteCandidate,
    SiteCandidateGenerator, TileCoord, WorldSeed,
};
use std::collections::VecDeque;
use std::fmt::{Debug, Write as _};
use wasm_bindgen::prelude::*;

const CANDIDATE_CACHE_CAPACITY: usize = 32;

#[wasm_bindgen]
pub struct WorldRenderer {
    renderer: BiomeRenderer,
    site_candidates: SiteCandidateGenerator,
    location_generator: LocationGenerator,
    candidate_cache: VecDeque<(ChunkCoord, Vec<SiteCandidate>)>,
}

#[wasm_bindgen]
impl WorldRenderer {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64) -> Result<WorldRenderer, JsValue> {
        let seed = WorldSeed::new(seed);
        let renderer =
            BiomeRenderer::new(seed).map_err(|error| JsValue::from_str(&error.to_string()))?;
        let site_candidates = SiteCandidateGenerator::new(seed)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let location_generator = LocationGenerator::new(seed, LocationCatalog::standard());
        Ok(Self {
            renderer,
            site_candidates,
            location_generator,
            candidate_cache: VecDeque::new(),
        })
    }

    /// Render a fixed 64x64 sample block at a world-space stride.
    pub fn render_chunk(
        &self,
        origin_x: i64,
        origin_y: i64,
        scale: u32,
        contours: bool,
    ) -> Result<Vec<u8>, JsValue> {
        if contours {
            let halo = i64::from(scale);
            let origin = TileCoord::new(
                origin_x
                    .checked_sub(halo)
                    .ok_or_else(|| JsValue::from_str("contour halo exceeds world coordinates"))?,
                origin_y
                    .checked_sub(halo)
                    .ok_or_else(|| JsValue::from_str("contour halo exceeds world coordinates"))?,
            );
            let map = self
                .renderer
                .generate(origin, 66, 66, scale)
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            map.encode_png_region_with_contours(1, 1, 64, 64)
                .map_err(|error| JsValue::from_str(&error.to_string()))
        } else {
            let map = self
                .renderer
                .generate(TileCoord::new(origin_x, origin_y), 64, 64, scale)
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            map.encode_png()
                .map_err(|error| JsValue::from_str(&error.to_string()))
        }
    }

    /// Render the cartographic terrain style for one 64x64 viewport tile.
    pub fn render_cartographic_chunk(
        &self,
        origin_x: i64,
        origin_y: i64,
        scale: u32,
        contours: bool,
        rivers: bool,
    ) -> Result<Vec<u8>, JsValue> {
        self.renderer
            .render_cartographic_png(
                TileCoord::new(origin_x, origin_y),
                64,
                64,
                scale,
                contours,
                rivers,
            )
            .map_err(|error| JsValue::from_str(&error.to_string()))
    }

    /// Diagnostics from the most recent cartographic chunk render.
    pub fn last_render_diagnostics_json(&self) -> String {
        let stats = self.renderer.last_render_diagnostics();
        format!(
            "{{\"riverCacheHits\":{},\"riverCacheMisses\":{},\"riverCacheEvictions\":{},\"riverRegionsBuilt\":{},\"hydrologySamplingMs\":{:.4},\"drainageSolveMs\":{:.4},\"terrainSamplingMs\":{:.4},\"colorAndRiverLookupMs\":{:.4},\"pngEncodingMs\":{:.4}}}",
            stats.river_cache_hits,
            stats.river_cache_misses,
            stats.river_cache_evictions,
            stats.river_regions_built,
            stats.hydrology_sampling_ms,
            stats.drainage_solve_ms,
            stats.terrain_sampling_ms,
            stats.color_and_river_lookup_ms,
            stats.png_encoding_ms,
        )
    }

    /// Return a versioned, deterministic overview of canonical locations in a chunk.
    pub fn inspect_chunk(&mut self, chunk_x: i64, chunk_y: i64) -> Result<String, JsValue> {
        let coord = ChunkCoord::new(chunk_x, chunk_y);
        let origin = coord
            .origin()
            .ok_or_else(|| JsValue::from_str("chunk coordinate exceeds the world bounds"))?;
        let biome_map = self
            .renderer
            .generate(origin, 64, 64, 1)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let biome_types = [
            Biome::Ocean,
            Biome::Beach,
            Biome::Desert,
            Biome::Grassland,
            Biome::Forest,
            Biome::Taiga,
            Biome::Tundra,
            Biome::Swamp,
            Biome::Mountain,
        ];
        let mut biome_counts = Vec::new();
        for biome in biome_types {
            let count = biome_map
                .biomes()
                .iter()
                .filter(|value| **value == biome)
                .count();
            if count > 0 {
                biome_counts.push((format!("{biome:?}"), count));
            }
        }

        let candidates = self.candidate_halo(coord)?;
        let overview = self
            .location_generator
            .generate_overview(coord, &candidates)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;

        let mut output = format!(
            "{{\"schema_version\":2,\"chunk\":[{},{}],\"biomes\":{{",
            chunk_x, chunk_y
        );
        for (index, (biome, count)) in biome_counts.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            let _ = write!(output, "\"{biome}\":{count}");
        }
        output.push_str("},\"locations\":[");
        for (index, location) in overview.locations().iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            let id = location.id();
            let footprint = location.footprint();
            let environment = location.environment();
            let _ = write!(
                output,
                "{{\"id\":{{\"seed\":\"{}\",\"kind\":\"{:?}\",\"x\":{},\"y\":{}}},\"kind\":\"{:?}\",\"category\":\"{:?}\",\"x\":{},\"y\":{},\"width\":{},\"height\":{},\"biome\":\"{:?}\",\"water\":\"{:?}\",\"activities\":",
                id.seed().value(),
                id.kind(),
                id.position().x,
                id.position().y,
                location.kind(),
                location.category(),
                location.position().x,
                location.position().y,
                footprint.width(),
                footprint.height(),
                environment.biome(),
                environment.water(),
            );
            push_debug_array(&mut output, location.activities());
            output.push_str(",\"components\":");
            push_debug_array(&mut output, location.components());
            output.push('}');
        }
        output.push_str("],\"activities\":");
        let activities = overview.activities();
        push_debug_array(&mut output, &activities);
        output.push('}');
        Ok(output)
    }
}

impl WorldRenderer {
    fn candidates_for_chunk(
        &mut self,
        coord: ChunkCoord,
    ) -> Result<Vec<SiteCandidate>, JsValue> {
        if let Some(index) = self
            .candidate_cache
            .iter()
            .position(|(cached_coord, _)| *cached_coord == coord)
        {
            let (cached_coord, candidates) = self
                .candidate_cache
                .remove(index)
                .expect("candidate cache index was found");
            self.candidate_cache
                .push_back((cached_coord, candidates.clone()));
            return Ok(candidates);
        }

        let candidates = self
            .site_candidates
            .generate_chunk(coord)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.candidate_cache
            .push_back((coord, candidates.clone()));
        if self.candidate_cache.len() > CANDIDATE_CACHE_CAPACITY {
            self.candidate_cache.pop_front();
        }
        Ok(candidates)
    }

    /// Gather candidates generated by each owning chunk so halo environments
    /// match the values that those chunks produce when inspected independently.
    fn candidate_halo(&mut self, coord: ChunkCoord) -> Result<Vec<SiteCandidate>, JsValue> {
        let mut candidates = Vec::with_capacity(9 * 64);
        for offset_y in -1..=1 {
            for offset_x in -1..=1 {
                let neighbor = ChunkCoord::new(
                    coord.x.checked_add(offset_x).ok_or_else(|| {
                        JsValue::from_str("location candidate halo exceeds chunk coordinates")
                    })?,
                    coord.y.checked_add(offset_y).ok_or_else(|| {
                        JsValue::from_str("location candidate halo exceeds chunk coordinates")
                    })?,
                );
                candidates.extend(self.candidates_for_chunk(neighbor)?);
            }
        }
        Ok(candidates)
    }
}

fn push_debug_array<T: Debug>(output: &mut String, values: &[T]) {
    output.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let _ = write!(output, "\"{value:?}\"");
    }
    output.push(']');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renderer_reuses_fields_and_produces_valid_png() {
        let renderer = WorldRenderer::new(42).unwrap();
        let first = renderer
            .render_cartographic_chunk(-64, 128, 1, false, true)
            .unwrap();
        let second = renderer
            .render_cartographic_chunk(-64, 128, 1, false, true)
            .unwrap();
        assert_eq!(&first[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(first, second);
    }

    #[test]
    fn chunk_inspection_uses_canonical_locations_and_is_stable() {
        let mut renderer = WorldRenderer::new(42).unwrap();
        let first = renderer.inspect_chunk(-1, 2).unwrap();
        let second = renderer.inspect_chunk(-1, 2).unwrap();
        assert_eq!(first, second);
        assert!(first.starts_with("{\"schema_version\":2,\"chunk\":[-1,2],\"biomes\":{"));
        assert!(first.contains("\"locations\":["));
        assert!(first.contains("\"activities\":["));
        assert!(!first.contains("\"sites\":["));
        assert!(!first.contains("\"structures\":["));
        assert_eq!(renderer.candidate_cache.len(), 9);
    }
}
