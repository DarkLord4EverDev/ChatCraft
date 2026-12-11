//! Thin WebAssembly adapter for the browser playground.
//!
//! World fields and site generators are retained per seed across worker jobs.

use engine::world::{
    BiomeRenderer, ChunkCoord, SiteCandidateGenerator, SiteCatalog, SiteGenerator, TileCoord,
    WorldSeed,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WorldRenderer {
    renderer: BiomeRenderer,
    site_candidates: SiteCandidateGenerator,
    site_generator: SiteGenerator,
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
        Ok(Self {
            renderer,
            site_candidates,
            site_generator,
        })
    }

    /// Render a fixed 64x64 sample block at a world-space stride.
    pub fn render_chunk(
        &self,
        origin_x: i64,
        origin_y: i64,
        scale: u32,
    ) -> Result<Vec<u8>, JsValue> {
        let map = self
            .renderer
            .generate(TileCoord::new(origin_x, origin_y), 64, 64, scale)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        map.encode_png()
            .map_err(|error| JsValue::from_str(&error.to_string()))
    }

    /// Return the deterministic site list for one native world chunk.
    pub fn inspect_chunk(&self, chunk_x: i64, chunk_y: i64) -> Result<String, JsValue> {
        let coord = ChunkCoord::new(chunk_x, chunk_y);
        let candidates = self
            .site_candidates
            .generate_chunk(coord)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let sites = self
            .site_generator
            .generate_chunk(coord, &candidates)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let mut output = format!("{{\"chunk\":[{},{}],\"sites\":[", chunk_x, chunk_y);
        for (index, site) in sites.iter().enumerate() {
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
        let first = renderer.render_chunk(-64, 128, 1).unwrap();
        let second = renderer.render_chunk(-64, 128, 1).unwrap();
        assert_eq!(&first[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(first, second);
    }

    #[test]
    fn site_overview_is_valid_and_stable_json() {
        let renderer = WorldRenderer::new(42).unwrap();
        let first = renderer.inspect_chunk(0, 0).unwrap();
        assert_eq!(first, renderer.inspect_chunk(0, 0).unwrap());
        assert!(first.starts_with("{\"chunk\":[0,0],\"sites\":["));
    }
}
