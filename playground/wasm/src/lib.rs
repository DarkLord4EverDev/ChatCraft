//! Thin WebAssembly adapter for the browser playground.
//!
//! World generation remains in the engine crate. The adapter only converts
//! browser inputs into engine calls and exposes a combined render result.

use engine::world::{BiomeMap, TileCoord, WorldSeed};
use wasm_bindgen::prelude::*;

fn generate(
    seed: u64,
    origin_x: i64,
    origin_y: i64,
    width: u32,
    height: u32,
) -> Result<BiomeMap, JsValue> {
    BiomeMap::generate(
        WorldSeed::new(seed),
        TileCoord::new(origin_x, origin_y),
        width as usize,
        height as usize,
    )
    .map_err(|error| JsValue::from_str(&error.to_string()))
}

/// One generated map with multiple presentation formats.
#[wasm_bindgen]
pub struct RenderedMap {
    png: Vec<u8>,
    ascii: String,
}

#[wasm_bindgen]
impl RenderedMap {
    /// Return encoded PNG bytes.
    pub fn png(&self) -> Vec<u8> {
        self.png.clone()
    }

    /// Return the ASCII view.
    pub fn ascii(&self) -> String {
        self.ascii.clone()
    }
}

/// Generate the map once and expose both PNG and ASCII presentations.
#[wasm_bindgen]
pub fn render_map(
    seed: u64,
    origin_x: i64,
    origin_y: i64,
    width: u32,
    height: u32,
) -> Result<RenderedMap, JsValue> {
    let map = generate(seed, origin_x, origin_y, width, height)?;
    let png = map
        .encode_png()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let ascii = map.to_ascii();
    Ok(RenderedMap { png, ascii })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combined_render_contains_png_and_ascii_from_same_map() {
        let result = render_map(42, -64, 128, 16, 12).unwrap();
        assert_eq!(&result.png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(result.ascii.lines().count(), 12);
        assert!(result.ascii.lines().all(|line| line.chars().count() == 16));
    }

    #[test]
    fn combined_render_preserves_engine_dimension_errors() {
        assert!(render_map(42, 0, 0, 0, 12).is_err());
    }
}
