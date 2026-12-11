//! Thin WebAssembly adapter for the browser playground.
//!
//! World generation remains in the engine crate. The adapter only converts
//! browser inputs into engine calls and returns a PNG presentation.

use engine::world::{BiomeMap, TileCoord, WorldSeed};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn render_map(
    seed: u64,
    origin_x: i64,
    origin_y: i64,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, JsValue> {
    let map = BiomeMap::generate(
        WorldSeed::new(seed),
        TileCoord::new(origin_x, origin_y),
        width as usize,
        height as usize,
    )
    .map_err(|error| JsValue::from_str(&error.to_string()))?;

    map.encode_png()
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_returns_valid_png() {
        let result = render_map(42, -64, 128, 16, 12).unwrap();
        assert_eq!(&result[..8], b"\x89PNG\r\n\x1a\n");
    }
}
