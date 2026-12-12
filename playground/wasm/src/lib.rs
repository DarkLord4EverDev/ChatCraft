//! Thin WebAssembly adapter for the browser playground.
//!
//! World fields and content generators are retained per seed across worker jobs.

use engine::world::generator::Biome;
use engine::world::{
    BiomeRenderer, ChunkCoord, SiteCandidateGenerator, SiteCatalog, SiteGenerator,
    StructureCatalog, StructureGenerator, TileCoord, WorldContentOverview, WorldSeed,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WorldRenderer {
    renderer: BiomeRenderer,
    site_candidates: SiteCandidateGenerator,
    site_generator: SiteGenerator,
    structure_generator: StructureGenerator,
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
        let site_generator = SiteGenerator::new(seed, SiteCatalog::standard());
        let structure_generator = StructureGenerator::new(seed, StructureCatalog::standard());
        Ok(Self {
            renderer,
            site_candidates,
            site_generator,
            structure_generator,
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

    /// Return a versioned, deterministic overview of sites and structures in a chunk.
    pub fn inspect_chunk(&self, chunk_x: i64, chunk_y: i64) -> Result<String, JsValue> {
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
        let candidates = self
            .site_candidates
            .generate_chunk(coord)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let world = self
            .site_generator
            .generate_overview(coord, &candidates)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let structures = self
            .structure_generator
            .generate_chunk(coord, &candidates)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let overview = WorldContentOverview::new(world, structures)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;

        let mut output = format!(
            "{{\"schema_version\":1,\"chunk\":[{},{}],\"biomes\":{{",
            chunk_x, chunk_y
        );
        for (index, (biome, count)) in biome_counts.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&format!("\"{biome}\":{count}"));
        }
        output.push_str("},\"sites\":[");
        for (index, site) in overview.sites().iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&format!(
                "{{\"kind\":\"{:?}\",\"category\":\"{:?}\",\"x\":{},\"y\":{},\"activities\":[",
                site.kind(),
                site.category(),
                site.position().x,
                site.position().y
            ));
            for (activity_index, activity) in site.activities().iter().enumerate() {
                if activity_index > 0 {
                    output.push(',');
                }
                output.push_str(&format!("\"{:?}\"", activity));
            }
            output.push_str("]}");
        }
        output.push_str("],\"structures\":[");
        for (index, structure) in overview.structures().iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&format!(
                "{{\"kind\":\"{:?}\",\"category\":\"{:?}\",\"x\":{},\"y\":{},\"width\":{},\"height\":{},\"biome\":\"{:?}\",\"water\":\"{:?}\"}}",
                structure.kind(),
                structure.category(),
                structure.position().x,
                structure.position().y,
                structure.footprint().width(),
                structure.footprint().height(),
                structure.biome(),
                structure.water()
            ));
        }
        output.push_str("],\"activities\":[");
        for (index, activity) in overview.activities().iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&format!("\"{:?}\"", activity));
        }
        output.push_str("]}");
        Ok(output)
    }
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
    fn chunk_overview_is_stable_and_contains_generic_content_collections() {
        let renderer = WorldRenderer::new(42).unwrap();
        let first = renderer.inspect_chunk(-1, 2).unwrap();
        assert_eq!(first, renderer.inspect_chunk(-1, 2).unwrap());
        assert!(first.starts_with("{\"schema_version\":1,\"chunk\":[-1,2],\"biomes\":{"));
        assert!(first.contains("\"sites\":["));
        assert!(first.contains("\"structures\":["));
        assert!(first.contains("\"activities\":["));
    }
}
