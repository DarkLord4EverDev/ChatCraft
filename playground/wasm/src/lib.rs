//! Thin WebAssembly adapter for the browser playground.
//!
//! All world generation and biome classification remain in the engine crate.
//! This crate only converts browser inputs into engine calls and exposes the
//! existing ASCII/PNG renderers to JavaScript.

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

/// Generate an RGB PNG using the engine's deterministic biome renderer.
#[wasm_bindgen]
pub fn render_png(
    seed: u64,
    origin_x: i64,
    origin_y: i64,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, JsValue> {
    generate(seed, origin_x, origin_y, width, height)?
        .encode_png()
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

/// Generate the engine's character-map representation.
#[wasm_bindgen]
pub fn render_ascii(
    seed: u64,
    origin_x: i64,
    origin_y: i64,
    width: u32,
    height: u32,
) -> Result<String, JsValue> {
    Ok(generate(seed, origin_x, origin_y, width, height)?.to_ascii())
}

/// Return the legend for the ASCII biome map.
#[wasm_bindgen]
pub fn ascii_legend() -> String {
    engine::world::ascii_legend().to_owned()
}
