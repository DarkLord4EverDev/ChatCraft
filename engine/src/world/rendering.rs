//! Deterministic, presentation-only rendering of procedural biome maps.
//!
//! Rendering is a view over generated world data. It does not mutate world
//! state, assign gameplay tile IDs, or introduce a dependency on a UI platform.

use super::coordinates::TileCoord;
use super::generator::{
    Biome, ClimateConfig, ClimateConfigError, ClimateGenerator, HydrologyConfig, HydrologyGrid,
    TerrainGenerationError, TerrainGenerator, WaterFeature, classify_biome,
};
use super::seed::WorldSeed;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fmt;
use std::rc::Rc;
use web_time::Instant;

/// Errors returned while generating or encoding a map.
#[derive(Debug)]
pub enum MapRenderError {
    InvalidDimensions,
    AllocationFailed,
    CoordinateOverflow,
    Terrain(TerrainGenerationError),
    Climate(ClimateConfigError),
    Png(png::EncodingError),
}

impl fmt::Display for MapRenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions => {
                formatter.write_str("map width and height must be non-zero and fit PNG dimensions")
            }
            Self::AllocationFailed => {
                formatter.write_str("not enough memory to allocate the requested map")
            }
            Self::CoordinateOverflow => {
                formatter.write_str("map extent exceeds the representable world coordinates")
            }
            Self::Terrain(error) => error.fmt(formatter),
            Self::Climate(error) => error.fmt(formatter),
            Self::Png(error) => error.fmt(formatter),
        }
    }
}

impl Error for MapRenderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Terrain(error) => Some(error),
            Self::Climate(error) => Some(error),
            Self::Png(error) => Some(error),
            _ => None,
        }
    }
}

impl From<TerrainGenerationError> for MapRenderError {
    fn from(error: TerrainGenerationError) -> Self {
        Self::Terrain(error)
    }
}

impl From<ClimateConfigError> for MapRenderError {
    fn from(error: ClimateConfigError) -> Self {
        Self::Climate(error)
    }
}

impl From<png::EncodingError> for MapRenderError {
    fn from(error: png::EncodingError) -> Self {
        Self::Png(error)
    }
}

/// A rectangular, row-major view of generated biome classifications.
///
/// The first element is the north-west tile at origin. Increasing x moves
/// east; increasing y moves south. The map stores classifications, not
/// authoritative gameplay tiles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiomeMap {
    origin: TileCoord,
    width: u32,
    height: u32,
    biomes: Vec<Biome>,
}

impl BiomeMap {
    /// Generates a bounded map from deterministic terrain and climate fields.
    pub fn generate(
        seed: WorldSeed,
        origin: TileCoord,
        width: usize,
        height: usize,
    ) -> Result<Self, MapRenderError> {
        if width == 0 || height == 0 {
            return Err(MapRenderError::InvalidDimensions);
        }

        let width_u32 = u32::try_from(width).map_err(|_| MapRenderError::InvalidDimensions)?;
        let height_u32 = u32::try_from(height).map_err(|_| MapRenderError::InvalidDimensions)?;
        let pixel_count = width
            .checked_mul(height)
            .ok_or(MapRenderError::InvalidDimensions)?;

        let last_x = i64::try_from(width - 1).map_err(|_| MapRenderError::CoordinateOverflow)?;
        let last_y = i64::try_from(height - 1).map_err(|_| MapRenderError::CoordinateOverflow)?;
        origin
            .x
            .checked_add(last_x)
            .ok_or(MapRenderError::CoordinateOverflow)?;
        origin
            .y
            .checked_add(last_y)
            .ok_or(MapRenderError::CoordinateOverflow)?;

        let terrain = TerrainGenerator::new(seed)?;
        let climate = ClimateGenerator::new(seed, ClimateConfig::default())?;
        let mut biomes = Vec::new();
        biomes
            .try_reserve_exact(pixel_count)
            .map_err(|_| MapRenderError::AllocationFailed)?;

        for y in 0..height {
            let world_y = origin.y + y as i64;
            for x in 0..width {
                let coord = TileCoord::new(origin.x + x as i64, world_y);
                let terrain_sample = terrain.sample(coord);
                let climate_sample = climate.sample(coord, terrain_sample);
                biomes.push(classify_biome(terrain_sample, climate_sample));
            }
        }

        Ok(Self {
            origin,
            width: width_u32,
            height: height_u32,
            biomes,
        })
    }

    #[must_use]
    pub const fn origin(&self) -> TileCoord {
        self.origin
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[must_use]
    pub fn biomes(&self) -> &[Biome] {
        &self.biomes
    }

    /// Returns a biome by map-local coordinate, or None outside the map.
    #[must_use]
    pub fn get(&self, x: u32, y: u32) -> Option<Biome> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.biomes[(y * self.width + x) as usize])
    }

    /// Produces a compact character map. Each row is separated by a newline.
    #[must_use]
    pub fn to_ascii(&self) -> String {
        let mut output = String::with_capacity(self.biomes.len() + self.height as usize);
        for y in 0..self.height {
            if y > 0 {
                output.push('\n');
            }
            for x in 0..self.width {
                output.push(biome_glyph(self.get(x, y).expect("map bounds are valid")));
            }
        }
        output
    }

    /// Encodes a cropped region with subtle outlines wherever adjacent samples
    /// belong to different biomes. The surrounding samples provide a one-cell
    /// halo, so contours remain continuous across independently rendered chunks.
    pub fn encode_png_region_with_contours(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, MapRenderError> {
        let map_width = self.width as usize;
        let map_height = self.height as usize;
        if width == 0
            || height == 0
            || x == 0
            || y == 0
            || x.checked_add(width).is_none_or(|end| end >= map_width)
            || y.checked_add(height).is_none_or(|end| end >= map_height)
        {
            return Err(MapRenderError::InvalidDimensions);
        }
        let png_width = u32::try_from(width).map_err(|_| MapRenderError::InvalidDimensions)?;
        let png_height = u32::try_from(height).map_err(|_| MapRenderError::InvalidDimensions)?;
        let byte_count = width
            .checked_mul(height)
            .and_then(|count| count.checked_mul(3))
            .ok_or(MapRenderError::InvalidDimensions)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(byte_count)
            .map_err(|_| MapRenderError::AllocationFailed)?;

        for row in y..(y + height) {
            for column in x..(x + width) {
                let index = row * map_width + column;
                let biome = self.biomes[index];
                let boundary = self.biomes[index - 1] != biome
                    || self.biomes[index + 1] != biome
                    || self.biomes[index - map_width] != biome
                    || self.biomes[index + map_width] != biome;
                if boundary {
                    pixels.extend_from_slice(&biome_border_color(biome));
                } else {
                    pixels.extend_from_slice(&biome_color(biome));
                }
            }
        }

        let mut output = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut output, png_width, png_height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header()?;
            writer.write_image_data(&pixels)?;
        }
        Ok(output)
    }

    /// Encodes the biome map as an RGB PNG image.
    pub fn encode_png(&self) -> Result<Vec<u8>, MapRenderError> {
        let byte_count = self
            .biomes
            .len()
            .checked_mul(3)
            .ok_or(MapRenderError::InvalidDimensions)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(byte_count)
            .map_err(|_| MapRenderError::AllocationFailed)?;
        for biome in &self.biomes {
            pixels.extend_from_slice(&biome_color(*biome));
        }

        let mut output = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut output, self.width, self.height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header()?;
            writer.write_image_data(&pixels)?;
        }
        Ok(output)
    }
}

const HYDROLOGY_REGION_SAMPLES: usize = 256;
// Retain the 18-region benchmark working set without unbounded growth.
// A 256x256 bool mask is about 64 KiB; 32 entries cap this near 2 MiB.
const HYDROLOGY_CACHE_CAPACITY: usize = 32;

#[derive(Clone, Copy, Debug, Default)]
pub struct CartographicRenderDiagnostics {
    pub river_cache_hits: u32,
    pub river_cache_misses: u32,
    pub river_cache_evictions: u32,
    pub river_regions_built: u32,
    pub hydrology_sampling_ms: f64,
    pub drainage_solve_ms: f64,
    pub terrain_sampling_ms: f64,
    pub color_and_river_lookup_ms: f64,
    pub png_encoding_ms: f64,
}

/// Cached drainage for a globally aligned sample region. Every viewport chunk
/// inside the same region uses the same flow solution, so rivers do not change
/// when the renderer's requested rectangle changes.
struct RiverRegion {
    origin: TileCoord,
    scale: u32,
    mask: Rc<[WaterFeature]>,
}

/// Reusable renderer for bounded biome-map regions.
///
/// Construct once per world seed and reuse it for successive chunk requests.
/// The level-of-detail scale is the distance in world tiles between adjacent
/// output samples. Scale 1 preserves exact native tile classifications.
pub struct BiomeRenderer {
    terrain: TerrainGenerator,
    climate: ClimateGenerator,
    river_cache: RefCell<VecDeque<RiverRegion>>,
    last_render_diagnostics: RefCell<CartographicRenderDiagnostics>,
}

impl BiomeRenderer {
    pub fn new(seed: WorldSeed) -> Result<Self, MapRenderError> {
        Ok(Self {
            terrain: TerrainGenerator::new(seed)?,
            climate: ClimateGenerator::new(seed, ClimateConfig::default())?,
            river_cache: RefCell::new(VecDeque::new()),
            last_render_diagnostics: RefCell::new(CartographicRenderDiagnostics::default()),
        })
    }

    /// Generates a bounded map sampled at the requested world-space stride.
    pub fn generate(
        &self,
        origin: TileCoord,
        width: usize,
        height: usize,
        scale: u32,
    ) -> Result<BiomeMap, MapRenderError> {
        if width == 0 || height == 0 || scale == 0 {
            return Err(MapRenderError::InvalidDimensions);
        }
        let width_u32 = u32::try_from(width).map_err(|_| MapRenderError::InvalidDimensions)?;
        let height_u32 = u32::try_from(height).map_err(|_| MapRenderError::InvalidDimensions)?;
        let step = i64::from(scale);
        let last_x = i64::try_from(width - 1)
            .map_err(|_| MapRenderError::CoordinateOverflow)?
            .checked_mul(step)
            .ok_or(MapRenderError::CoordinateOverflow)?;
        let last_y = i64::try_from(height - 1)
            .map_err(|_| MapRenderError::CoordinateOverflow)?
            .checked_mul(step)
            .ok_or(MapRenderError::CoordinateOverflow)?;
        origin
            .x
            .checked_add(last_x)
            .ok_or(MapRenderError::CoordinateOverflow)?;
        origin
            .y
            .checked_add(last_y)
            .ok_or(MapRenderError::CoordinateOverflow)?;
        let count = width
            .checked_mul(height)
            .ok_or(MapRenderError::InvalidDimensions)?;
        let mut biomes = Vec::new();
        biomes
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;

        for row in 0..height {
            let world_y = origin
                .y
                .checked_add((row as i64) * step)
                .ok_or(MapRenderError::CoordinateOverflow)?;
            for column in 0..width {
                let world_x = origin
                    .x
                    .checked_add((column as i64) * step)
                    .ok_or(MapRenderError::CoordinateOverflow)?;
                let x = world_x as f64;
                let y = world_y as f64;
                let terrain = self.terrain.sample_at(x, y);
                let climate = self.climate.sample_at(x, y, terrain);
                biomes.push(classify_biome(terrain, climate));
            }
        }

        Ok(BiomeMap {
            origin,
            width: width_u32,
            height: height_u32,
            biomes,
        })
    }

    #[must_use]
    pub fn last_render_diagnostics(&self) -> CartographicRenderDiagnostics {
        *self.last_render_diagnostics.borrow()
    }

    fn river_mask_for_region(
        &self,
        origin: TileCoord,
        scale: u32,
    ) -> Result<Rc<[WaterFeature]>, MapRenderError> {
        {
            let mut cache = self.river_cache.borrow_mut();
            if let Some(index) = cache
                .iter()
                .position(|entry| entry.origin == origin && entry.scale == scale)
            {
                let entry = cache.remove(index).expect("cache index was found");
                let mask = Rc::clone(&entry.mask);
                cache.push_front(entry);
                self.last_render_diagnostics.borrow_mut().river_cache_hits += 1;
                return Ok(mask);
            }
        }

        self.last_render_diagnostics.borrow_mut().river_cache_misses += 1;
        let count = HYDROLOGY_REGION_SAMPLES * HYDROLOGY_REGION_SAMPLES;
        let sampling_started = Instant::now();
        let mut elevations = Vec::new();
        let mut humidity = Vec::new();
        let mut continentalness = Vec::new();
        elevations
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;
        humidity
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;
        continentalness
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;
        let step = i64::from(scale);
        for y in 0..HYDROLOGY_REGION_SAMPLES {
            let world_y = origin
                .y
                .checked_add(
                    i64::try_from(y)
                        .map_err(|_| MapRenderError::CoordinateOverflow)?
                        .checked_mul(step)
                        .ok_or(MapRenderError::CoordinateOverflow)?,
                )
                .ok_or(MapRenderError::CoordinateOverflow)?;
            for x in 0..HYDROLOGY_REGION_SAMPLES {
                let world_x = origin
                    .x
                    .checked_add(
                        i64::try_from(x)
                            .map_err(|_| MapRenderError::CoordinateOverflow)?
                            .checked_mul(step)
                            .ok_or(MapRenderError::CoordinateOverflow)?,
                    )
                    .ok_or(MapRenderError::CoordinateOverflow)?;
                let terrain = self.terrain.sample_at(world_x as f64, world_y as f64);
                let climate = self
                    .climate
                    .sample_at(world_x as f64, world_y as f64, terrain);
                elevations.push(terrain.elevation);
                humidity.push(climate.humidity);
                continentalness.push(terrain.continentalness);
            }
        }

        self.last_render_diagnostics
            .borrow_mut()
            .hydrology_sampling_ms += sampling_started.elapsed().as_secs_f64() * 1000.0;
        // Runoff depends on climate water availability, while depressions and
        // accumulated upstream flow distinguish rivers, lakes, wetlands and
        // dry basins. The regional outlet contract remains explicit.
        let solve_started = Instant::now();
        let mask = HydrologyGrid::new(
            HYDROLOGY_REGION_SAMPLES,
            HYDROLOGY_REGION_SAMPLES,
            &elevations,
            &humidity,
            &continentalness,
            HydrologyConfig::default(),
        )
        .map_err(|_| MapRenderError::InvalidDimensions)?
        .features()
        .to_vec();
        {
            let mut diagnostics = self.last_render_diagnostics.borrow_mut();
            diagnostics.drainage_solve_ms += solve_started.elapsed().as_secs_f64() * 1000.0;
            diagnostics.river_regions_built += 1;
        }
        let mask: Rc<[WaterFeature]> = mask.into();
        let mut cache = self.river_cache.borrow_mut();
        if cache.len() >= HYDROLOGY_CACHE_CAPACITY {
            self.last_render_diagnostics
                .borrow_mut()
                .river_cache_evictions += 1;
        }
        cache.push_front(RiverRegion {
            origin,
            scale,
            mask: Rc::clone(&mask),
        });
        cache.truncate(HYDROLOGY_CACHE_CAPACITY);
        Ok(mask)
    }

    /// Render a terrain-aware illustrated map using elevation, slope, biome,
    /// coastal depth and a local drainage solution. The one-sample halo keeps
    /// relief and feature edges consistent at adjacent chunk boundaries.
    pub fn render_cartographic_png(
        &self,
        origin: TileCoord,
        width: usize,
        height: usize,
        scale: u32,
        show_biome_edges: bool,
        show_rivers: bool,
    ) -> Result<Vec<u8>, MapRenderError> {
        *self.last_render_diagnostics.borrow_mut() = CartographicRenderDiagnostics::default();
        if width == 0 || height == 0 || scale == 0 {
            return Err(MapRenderError::InvalidDimensions);
        }
        let png_width = u32::try_from(width).map_err(|_| MapRenderError::InvalidDimensions)?;
        let png_height = u32::try_from(height).map_err(|_| MapRenderError::InvalidDimensions)?;
        let halo = i64::from(scale);
        let sample_origin = TileCoord::new(
            origin
                .x
                .checked_sub(halo)
                .ok_or(MapRenderError::CoordinateOverflow)?,
            origin
                .y
                .checked_sub(halo)
                .ok_or(MapRenderError::CoordinateOverflow)?,
        );
        let sample_width = width
            .checked_add(2)
            .ok_or(MapRenderError::InvalidDimensions)?;
        let sample_height = height
            .checked_add(2)
            .ok_or(MapRenderError::InvalidDimensions)?;
        let count = sample_width
            .checked_mul(sample_height)
            .ok_or(MapRenderError::InvalidDimensions)?;
        let mut elevations = Vec::new();
        let mut continentalness = Vec::new();
        let mut biomes = Vec::new();
        elevations
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;
        continentalness
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;
        biomes
            .try_reserve_exact(count)
            .map_err(|_| MapRenderError::AllocationFailed)?;

        let terrain_sampling_started = Instant::now();
        for row in 0..sample_height {
            let offset_y = i64::try_from(row)
                .map_err(|_| MapRenderError::CoordinateOverflow)?
                .checked_mul(halo)
                .ok_or(MapRenderError::CoordinateOverflow)?;
            let y = sample_origin
                .y
                .checked_add(offset_y)
                .ok_or(MapRenderError::CoordinateOverflow)?;
            for column in 0..sample_width {
                let offset_x = i64::try_from(column)
                    .map_err(|_| MapRenderError::CoordinateOverflow)?
                    .checked_mul(halo)
                    .ok_or(MapRenderError::CoordinateOverflow)?;
                let x = sample_origin
                    .x
                    .checked_add(offset_x)
                    .ok_or(MapRenderError::CoordinateOverflow)?;
                let terrain = self.terrain.sample_at(x as f64, y as f64);
                let climate = self.climate.sample_at(x as f64, y as f64, terrain);
                elevations.push(terrain.elevation);
                continentalness.push(terrain.continentalness);
                biomes.push(classify_biome(terrain, climate));
            }
        }

        self.last_render_diagnostics
            .borrow_mut()
            .terrain_sampling_ms = terrain_sampling_started.elapsed().as_secs_f64() * 1000.0;

        // Resolve rivers from fixed, world-aligned hydrology regions rather
        // than the current viewport. Adjacent chunks therefore share one
        // drainage solution and cannot invent different outlet boundaries.
        let color_started = Instant::now();
        let mut river_regions: HashMap<(i64, i64), Rc<[WaterFeature]>> = HashMap::new();
        let pixel_count = width
            .checked_mul(height)
            .and_then(|n| n.checked_mul(3))
            .ok_or(MapRenderError::InvalidDimensions)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(pixel_count)
            .map_err(|_| MapRenderError::AllocationFailed)?;

        for y in 1..(height + 1) {
            for x in 1..(width + 1) {
                let index = y * sample_width + x;
                let elevation = elevations[index];
                let land = continentalness[index] > -0.16;
                let dx = elevations[index + 1] - elevations[index - 1];
                let dy = elevations[index + sample_width] - elevations[index - sample_width];
                let slope = (dx * dx + dy * dy).sqrt();
                // Soft northwest lighting gives continuous, inexpensive hillshade.
                let illumination = (0.94 - dx * 1.9 - dy * 2.5).clamp(0.58, 1.28);
                let mut color = if !land {
                    let depth = ((-continentalness[index] - 0.16) / 0.84).clamp(0.0, 1.0);
                    blend_rgb(
                        scale_rgb([82.0, 164.0, 174.0], 1.0),
                        [24.0, 68.0, 111.0],
                        depth * 0.9,
                    )
                } else {
                    let base = cartographic_biome_color(biomes[index], elevation);
                    let relief = if elevation > 0.58 {
                        (1.0 + (elevation - 0.58) * 0.38).clamp(1.0, 1.15)
                    } else {
                        1.0
                    };
                    let mut shaded = scale_rgb(base, illumination * relief);
                    if elevation < -0.12 {
                        shaded = blend_rgb(
                            shaded,
                            [67.0, 137.0, 143.0],
                            ((-elevation - 0.12) * 1.7).clamp(0.0, 0.34),
                        );
                    }
                    if slope > 0.12 {
                        shaded = blend_rgb(
                            shaded,
                            [55.0, 62.0, 57.0],
                            ((slope - 0.12) * 0.65).clamp(0.0, 0.16),
                        );
                    }
                    shaded
                };

                // Pale shallows and sand-colored beaches soften the coastline.
                if land && elevation < -0.12 {
                    color = blend_rgb(
                        color,
                        [196.0, 184.0, 137.0],
                        ((-elevation - 0.12) * 1.6).clamp(0.0, 0.42),
                    );
                }
                if show_rivers && land {
                    let world_x = origin
                        .x
                        .checked_add(
                            i64::try_from(x - 1)
                                .map_err(|_| MapRenderError::CoordinateOverflow)?
                                .checked_mul(halo)
                                .ok_or(MapRenderError::CoordinateOverflow)?,
                        )
                        .ok_or(MapRenderError::CoordinateOverflow)?;
                    let world_y = origin
                        .y
                        .checked_add(
                            i64::try_from(y - 1)
                                .map_err(|_| MapRenderError::CoordinateOverflow)?
                                .checked_mul(halo)
                                .ok_or(MapRenderError::CoordinateOverflow)?,
                        )
                        .ok_or(MapRenderError::CoordinateOverflow)?;
                    let region_origin = river_region_origin(world_x, world_y, scale)?;
                    let key = (region_origin.x, region_origin.y);
                    if let std::collections::hash_map::Entry::Vacant(entry) =
                        river_regions.entry(key)
                    {
                        entry.insert(self.river_mask_for_region(region_origin, scale)?);
                    }
                    let local_x = usize::try_from((world_x - region_origin.x) / halo)
                        .map_err(|_| MapRenderError::CoordinateOverflow)?;
                    let local_y = usize::try_from((world_y - region_origin.y) / halo)
                        .map_err(|_| MapRenderError::CoordinateOverflow)?;
                    let river_index = local_y * HYDROLOGY_REGION_SAMPLES + local_x;
                    if let Some(features) = river_regions.get(&key) {
                        color = match features[river_index] {
                            WaterFeature::River => blend_rgb(color, [78.0, 166.0, 190.0], 0.84),
                            WaterFeature::Lake => blend_rgb(color, [45.0, 132.0, 174.0], 0.78),
                            WaterFeature::Wetland => blend_rgb(color, [68.0, 139.0, 124.0], 0.48),
                            WaterFeature::DryBasin => blend_rgb(color, [191.0, 158.0, 104.0], 0.24),
                            WaterFeature::None => color,
                        };
                    }
                }
                if show_biome_edges
                    && (biomes[index] != biomes[index - 1]
                        || biomes[index] != biomes[index - sample_width])
                {
                    let border = biome_border_color(biomes[index]);
                    color = blend_rgb(
                        color,
                        [
                            f64::from(border[0]),
                            f64::from(border[1]),
                            f64::from(border[2]),
                        ],
                        0.68,
                    );
                }
                pixels.extend_from_slice(&color);
            }
        }

        {
            let mut diagnostics = self.last_render_diagnostics.borrow_mut();
            diagnostics.color_and_river_lookup_ms = (color_started.elapsed().as_secs_f64()
                * 1000.0
                - diagnostics.hydrology_sampling_ms
                - diagnostics.drainage_solve_ms)
                .max(0.0);
        }
        let png_started = Instant::now();
        let mut output = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut output, png_width, png_height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header()?;
            writer.write_image_data(&pixels)?;
        }
        self.last_render_diagnostics.borrow_mut().png_encoding_ms =
            png_started.elapsed().as_secs_f64() * 1000.0;
        Ok(output)
    }
}

fn river_region_origin(
    world_x: i64,
    world_y: i64,
    scale: u32,
) -> Result<TileCoord, MapRenderError> {
    let step = i64::from(scale);
    let region_span = i64::try_from(HYDROLOGY_REGION_SAMPLES)
        .map_err(|_| MapRenderError::CoordinateOverflow)?
        .checked_mul(step)
        .ok_or(MapRenderError::CoordinateOverflow)?;
    let phase_x = world_x.rem_euclid(step);
    let phase_y = world_y.rem_euclid(step);
    let offset_x = (world_x.rem_euclid(region_span) - phase_x).rem_euclid(region_span);
    let offset_y = (world_y.rem_euclid(region_span) - phase_y).rem_euclid(region_span);
    Ok(TileCoord::new(
        world_x
            .checked_sub(offset_x)
            .ok_or(MapRenderError::CoordinateOverflow)?,
        world_y
            .checked_sub(offset_y)
            .ok_or(MapRenderError::CoordinateOverflow)?,
    ))
}

/// Derives a readable contour shade from the biome's own fill color.
/// Dark biomes are lightened; bright biomes are darkened. Blending toward
/// neutral white/black preserves the biome's hue while maintaining contrast.
fn biome_border_color(biome: Biome) -> [u8; 3] {
    let color = biome_color(biome);
    let luminance =
        f64::from(color[0]) * 0.2126 + f64::from(color[1]) * 0.7152 + f64::from(color[2]) * 0.0722;
    let target = if luminance < 145.0 { 255.0 } else { 0.0 };
    let amount = if luminance < 145.0 { 0.36 } else { 0.28 };
    [
        (f64::from(color[0]) + (target - f64::from(color[0])) * amount).round() as u8,
        (f64::from(color[1]) + (target - f64::from(color[1])) * amount).round() as u8,
        (f64::from(color[2]) + (target - f64::from(color[2])) * amount).round() as u8,
    ]
}

fn blend_rgb(a: [u8; 3], b: [f64; 3], amount: f64) -> [u8; 3] {
    let t = amount.clamp(0.0, 1.0);
    [
        (f64::from(a[0]) + (b[0] - f64::from(a[0])) * t).round() as u8,
        (f64::from(a[1]) + (b[1] - f64::from(a[1])) * t).round() as u8,
        (f64::from(a[2]) + (b[2] - f64::from(a[2])) * t).round() as u8,
    ]
}

fn scale_rgb(color: [f64; 3], amount: f64) -> [u8; 3] {
    [
        (color[0] * amount).clamp(0.0, 255.0).round() as u8,
        (color[1] * amount).clamp(0.0, 255.0).round() as u8,
        (color[2] * amount).clamp(0.0, 255.0).round() as u8,
    ]
}

fn cartographic_biome_color(biome: Biome, elevation: f64) -> [f64; 3] {
    let base = match biome {
        Biome::Ocean => [47.0, 111.0, 142.0],
        Biome::Beach => [218.0, 198.0, 145.0],
        Biome::Desert => [205.0, 158.0, 91.0],
        Biome::Grassland => [139.0, 174.0, 103.0],
        Biome::Forest => [62.0, 112.0, 76.0],
        Biome::Taiga => [91.0, 133.0, 119.0],
        Biome::Tundra => [174.0, 190.0, 177.0],
        Biome::Swamp => [88.0, 119.0, 83.0],
        Biome::Mountain => [139.0, 139.0, 130.0],
    };
    if elevation > 0.66 {
        let t = ((elevation - 0.66) * 0.9).clamp(0.0, 0.68);
        [
            base[0] + (221.0 - base[0]) * t,
            base[1] + (222.0 - base[1]) * t,
            base[2] + (207.0 - base[2]) * t,
        ]
    } else {
        base
    }
}

/// One-character legend for BiomeMap::to_ascii.
#[must_use]
pub const fn ascii_legend() -> &'static str {
    "Ocean ~  Beach .  Desert :  Grassland ,  Forest T  Taiga t  Tundra ^  Swamp s  Mountain M"
}

const fn biome_glyph(biome: Biome) -> char {
    match biome {
        Biome::Ocean => '~',
        Biome::Beach => '.',
        Biome::Desert => ':',
        Biome::Grassland => ',',
        Biome::Forest => 'T',
        Biome::Taiga => 't',
        Biome::Tundra => '^',
        Biome::Swamp => 's',
        Biome::Mountain => 'M',
    }
}

const fn biome_color(biome: Biome) -> [u8; 3] {
    match biome {
        Biome::Ocean => [35, 88, 150],
        Biome::Beach => [220, 198, 130],
        Biome::Desert => [205, 164, 86],
        Biome::Grassland => [132, 180, 91],
        Biome::Forest => [48, 112, 65],
        Biome::Taiga => [78, 126, 105],
        Biome::Tundra => [174, 190, 181],
        Biome::Swamp => [91, 119, 76],
        Biome::Mountain => [132, 132, 132],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reusable_renderer_matches_native_map_at_scale_one() {
        let seed = WorldSeed::new(41);
        let origin = TileCoord::new(-73, 19);
        let expected = BiomeMap::generate(seed, origin, 16, 12).unwrap();
        let renderer = BiomeRenderer::new(seed).unwrap();
        let actual = renderer.generate(origin, 16, 12, 1).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn scaled_sampling_is_deterministic_and_bounded() {
        let renderer = BiomeRenderer::new(WorldSeed::new(42)).unwrap();
        let origin = TileCoord::new(-128, 64);
        let first = renderer.generate(origin, 64, 64, 8).unwrap();
        let second = renderer.generate(origin, 64, 64, 8).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.width(), 64);
        assert_eq!(first.height(), 64);
    }

    #[test]
    fn scaled_sampling_rejects_zero_scale_and_overflow() {
        let renderer = BiomeRenderer::new(WorldSeed::new(42)).unwrap();
        assert!(matches!(
            renderer.generate(TileCoord::new(0, 0), 8, 8, 0),
            Err(MapRenderError::InvalidDimensions)
        ));
        assert!(matches!(
            renderer.generate(TileCoord::new(i64::MAX - 1, 0), 8, 1, 2),
            Err(MapRenderError::CoordinateOverflow)
        ));
    }

    #[test]
    fn same_seed_and_viewport_produce_identical_maps() {
        let origin = TileCoord::new(-128, 64);
        let first = BiomeMap::generate(WorldSeed::new(42), origin, 32, 24).unwrap();
        let second = BiomeMap::generate(WorldSeed::new(42), origin, 32, 24).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.origin(), origin);
        assert_eq!(first.width(), 32);
        assert_eq!(first.height(), 24);
    }

    #[test]
    fn adjacent_viewports_match_at_their_shared_edge() {
        let seed = WorldSeed::new(77);
        let left = BiomeMap::generate(seed, TileCoord::new(-16, 20), 17, 12).unwrap();
        let right = BiomeMap::generate(seed, TileCoord::new(0, 20), 16, 12).unwrap();
        for y in 0..12 {
            assert_eq!(left.get(16, y), right.get(0, y));
        }
    }

    #[test]
    fn ascii_output_has_expected_dimensions_and_glyphs() {
        let map = BiomeMap::generate(WorldSeed::new(1), TileCoord::new(0, 0), 8, 4).unwrap();
        let ascii = map.to_ascii();
        assert_eq!(ascii.lines().count(), 4);
        assert!(ascii.lines().all(|line| line.chars().count() == 8));
        assert!(
            ascii
                .chars()
                .all(|glyph| glyph == '\n' || "~.:,Tt^sM".contains(glyph))
        );
    }

    #[test]
    fn biome_border_colors_are_derived_from_their_fill_colors() {
        let forest = biome_border_color(Biome::Forest);
        let forest_fill = biome_color(Biome::Forest);
        assert!(
            forest
                .iter()
                .zip(forest_fill)
                .all(|(border, fill)| *border > fill)
        );

        let beach = biome_border_color(Biome::Beach);
        let beach_fill = biome_color(Biome::Beach);
        assert!(
            beach
                .iter()
                .zip(beach_fill)
                .all(|(border, fill)| *border < fill)
        );

        for biome in [
            Biome::Ocean,
            Biome::Beach,
            Biome::Desert,
            Biome::Grassland,
            Biome::Forest,
            Biome::Taiga,
            Biome::Tundra,
            Biome::Swamp,
            Biome::Mountain,
        ] {
            assert_ne!(biome_border_color(biome), biome_color(biome));
        }
    }

    #[test]
    fn biome_contours_are_cropped_from_a_halo_and_have_stable_dimensions() {
        let renderer = BiomeRenderer::new(WorldSeed::new(42)).unwrap();
        let map = renderer
            .generate(TileCoord::new(-1, -1), 66, 66, 1)
            .unwrap();
        let first = map.encode_png_region_with_contours(1, 1, 64, 64).unwrap();
        let second = map.encode_png_region_with_contours(1, 1, 64, 64).unwrap();
        assert_eq!(first, second);
        assert_eq!(&first[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(first[16..20].try_into().unwrap()), 64);
        assert_eq!(u32::from_be_bytes(first[20..24].try_into().unwrap()), 64);
    }

    #[test]
    fn river_regions_are_stable_across_adjacent_viewport_chunks_and_negative_coordinates() {
        let scale = 4;
        let left = river_region_origin(-512, -128, scale).unwrap();
        let right = river_region_origin(-256, -128, scale).unwrap();
        assert_eq!(left, right);

        let next = river_region_origin(512, -128, scale).unwrap();
        assert_ne!(left, next);
        assert_eq!(left.x.rem_euclid(i64::from(scale)), 0);
        assert_eq!(left.y.rem_euclid(i64::from(scale)), 0);
    }

    #[test]
    fn cached_river_regions_are_reused_and_deterministic() {
        let renderer = BiomeRenderer::new(WorldSeed::new(314)).unwrap();
        let origin = TileCoord::new(-256, 0);
        let first = renderer.river_mask_for_region(origin, 2).unwrap();
        let second = renderer.river_mask_for_region(origin, 2).unwrap();
        assert_eq!(first, second);
        assert_eq!(
            first.len(),
            HYDROLOGY_REGION_SAMPLES * HYDROLOGY_REGION_SAMPLES
        );
        let diagnostics = renderer.last_render_diagnostics();
        assert_eq!(diagnostics.river_cache_misses, 1);
        assert_eq!(diagnostics.river_cache_hits, 1);
        assert_eq!(HYDROLOGY_CACHE_CAPACITY, 32);
    }

    #[test]
    fn cartographic_render_is_deterministic_and_has_requested_dimensions() {
        let renderer = BiomeRenderer::new(WorldSeed::new(42)).unwrap();
        let origin = TileCoord::new(-64, 128);
        let first = renderer
            .render_cartographic_png(origin, 64, 64, 2, true, true)
            .unwrap();
        let second = renderer
            .render_cartographic_png(origin, 64, 64, 2, true, true)
            .unwrap();
        assert_eq!(first, second);
        assert_eq!(&first[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(first[16..20].try_into().unwrap()), 64);
        assert_eq!(u32::from_be_bytes(first[20..24].try_into().unwrap()), 64);
    }

    #[test]
    fn png_output_has_a_valid_signature() {
        let map = BiomeMap::generate(WorldSeed::new(2), TileCoord::new(0, 0), 8, 8).unwrap();
        let png = map.encode_png().unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn rejects_empty_maps() {
        assert!(matches!(
            BiomeMap::generate(WorldSeed::new(1), TileCoord::new(0, 0), 0, 4),
            Err(MapRenderError::InvalidDimensions)
        ));
    }

    #[test]
    fn rejects_viewports_that_overflow_world_coordinates() {
        assert!(matches!(
            BiomeMap::generate(WorldSeed::new(1), TileCoord::new(i64::MAX, 0), 2, 1),
            Err(MapRenderError::CoordinateOverflow)
        ));
    }

    #[test]
    fn map_lookup_returns_none_outside_bounds() {
        let map = BiomeMap::generate(WorldSeed::new(3), TileCoord::new(0, 0), 4, 4).unwrap();
        assert!(map.get(3, 3).is_some());
        assert!(map.get(4, 3).is_none());
        assert!(map.get(3, 4).is_none());
    }
}
