//! Extracts biome and hydrology-aware site anchors from generated world data.

use crate::world::generator::{
    Biome, ClimateConfig, ClimateConfigError, ClimateGenerator, DrainageError, DrainageGrid,
    TerrainGenerationError, TerrainGenerator, classify_biome,
};
use crate::world::sites::{SiteCandidate, SiteEnvironment, WaterFeature};
use crate::world::{CHUNK_SIZE, ChunkCoord, TileCoord, WorldSeed};
use std::error::Error;
use std::fmt;

const HYDROLOGY_HALO: i64 = CHUNK_SIZE;
const GRID_SIZE: usize = (CHUNK_SIZE as usize) * 3;
const CANDIDATE_SPACING: usize = 8;
const CANDIDATE_OFFSET: usize = CANDIDATE_SPACING / 2;
const RIVER_MINIMUM_FLOW: u64 = 24;
const DEEP_OCEAN_ELEVATION: f64 = -0.45;
const FEATURE_SEARCH_RADIUS: usize = 4;

/// Errors while extracting environment candidates for site placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SiteCandidateError {
    Terrain(TerrainGenerationError),
    Climate(ClimateConfigError),
    Drainage(DrainageError),
    CoordinateOverflow(ChunkCoord),
}

impl fmt::Display for SiteCandidateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Terrain(error) => fmt::Display::fmt(error, formatter),
            Self::Climate(error) => fmt::Display::fmt(error, formatter),
            Self::Drainage(error) => fmt::Display::fmt(error, formatter),
            Self::CoordinateOverflow(coord) => write!(
                formatter,
                "cannot build site-candidate halo around chunk ({}, {})",
                coord.x, coord.y
            ),
        }
    }
}

impl Error for SiteCandidateError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Terrain(error) => Some(error),
            Self::Climate(error) => Some(error),
            Self::Drainage(error) => Some(error),
            Self::CoordinateOverflow(_) => None,
        }
    }
}

impl From<TerrainGenerationError> for SiteCandidateError {
    fn from(error: TerrainGenerationError) -> Self {
        Self::Terrain(error)
    }
}

impl From<ClimateConfigError> for SiteCandidateError {
    fn from(error: ClimateConfigError) -> Self {
        Self::Climate(error)
    }
}

impl From<DrainageError> for SiteCandidateError {
    fn from(error: DrainageError) -> Self {
        Self::Drainage(error)
    }
}

/// Samples terrain, climate, and local drainage to create site-placement anchors.
///
/// The generator uses a one-chunk hydrology halo around the requested chunk.
/// It emits one candidate per 8x8 tile block, keeping site density independent
/// of the number of individual tiles in a chunk.
pub struct SiteCandidateGenerator {
    terrain: TerrainGenerator,
    climate: ClimateGenerator,
}

impl SiteCandidateGenerator {
    pub fn new(seed: WorldSeed) -> Result<Self, SiteCandidateError> {
        Ok(Self {
            terrain: TerrainGenerator::new(seed)?,
            climate: ClimateGenerator::new(seed, ClimateConfig::default())?,
        })
    }

    /// Builds deterministic candidates for one chunk using real generated data.
    ///
    /// Ocean depth is estimated from the current terrain elevation field.
    /// River context comes from a D8 drainage solution over a 3x3-chunk window.
    /// Coastal candidates require a nearby ocean sample. Lakes are not inferred
    /// from drainage sinks; explicit lake generation is a future hydrology task.
    pub fn generate_chunk(
        &self,
        coord: ChunkCoord,
    ) -> Result<Vec<SiteCandidate>, SiteCandidateError> {
        let origin = coord
            .origin()
            .ok_or(SiteCandidateError::CoordinateOverflow(coord))?;
        let halo_origin = TileCoord::new(
            origin
                .x
                .checked_sub(HYDROLOGY_HALO)
                .ok_or(SiteCandidateError::CoordinateOverflow(coord))?,
            origin
                .y
                .checked_sub(HYDROLOGY_HALO)
                .ok_or(SiteCandidateError::CoordinateOverflow(coord))?,
        );

        let mut terrain_samples = Vec::with_capacity(GRID_SIZE * GRID_SIZE);
        let mut biomes = Vec::with_capacity(GRID_SIZE * GRID_SIZE);
        let mut elevations = Vec::with_capacity(GRID_SIZE * GRID_SIZE);

        for y in 0..GRID_SIZE {
            let world_y = halo_origin
                .y
                .checked_add(y as i64)
                .ok_or(SiteCandidateError::CoordinateOverflow(coord))?;
            for x in 0..GRID_SIZE {
                let world_x = halo_origin
                    .x
                    .checked_add(x as i64)
                    .ok_or(SiteCandidateError::CoordinateOverflow(coord))?;
                let position = TileCoord::new(world_x, world_y);
                let terrain = self.terrain.sample(position);
                let climate = self.climate.sample(position, terrain);

                elevations.push(terrain.elevation);
                biomes.push(classify_biome(terrain, climate));
                terrain_samples.push(terrain);
            }
        }

        let drainage = DrainageGrid::new(GRID_SIZE, GRID_SIZE, &elevations)?;
        let rivers = drainage.river_mask(RIVER_MINIMUM_FLOW);
        let mut candidates = Vec::with_capacity(
            (CHUNK_SIZE as usize / CANDIDATE_SPACING).pow(2),
        );

        for local_y in (CANDIDATE_OFFSET..CHUNK_SIZE as usize).step_by(CANDIDATE_SPACING) {
            for local_x in (CANDIDATE_OFFSET..CHUNK_SIZE as usize).step_by(CANDIDATE_SPACING) {
                let grid_x = local_x + CHUNK_SIZE as usize;
                let grid_y = local_y + CHUNK_SIZE as usize;
                let index = grid_y * GRID_SIZE + grid_x;
                let biome = biomes[index];
                let elevation = terrain_samples[index].elevation;
                let water = self.water_context(biome, elevation, grid_x, grid_y, &biomes, &rivers);
                let position = TileCoord::new(
                    origin
                        .x
                        .checked_add(local_x as i64)
                        .ok_or(SiteCandidateError::CoordinateOverflow(coord))?,
                    origin
                        .y
                        .checked_add(local_y as i64)
                        .ok_or(SiteCandidateError::CoordinateOverflow(coord))?,
                );

                candidates.push(SiteCandidate::new(
                    position,
                    SiteEnvironment::new(biome, water),
                ));
            }
        }

        Ok(candidates)
    }

    fn water_context(
        &self,
        biome: Biome,
        elevation: f64,
        x: usize,
        y: usize,
        biomes: &[Biome],
        rivers: &[bool],
    ) -> WaterFeature {
        match biome {
            Biome::Ocean if elevation <= DEEP_OCEAN_ELEVATION => WaterFeature::DeepOcean,
            Biome::Ocean => WaterFeature::ShallowOcean,
            Biome::Beach if nearby_biome(biomes, x, y, Biome::Ocean) => {
                WaterFeature::ShallowOcean
            }
            _ if nearby_river(rivers, x, y) => WaterFeature::River,
            _ => WaterFeature::None,
        }
    }
}

fn nearby_biome(biomes: &[Biome], x: usize, y: usize, target: Biome) -> bool {
    let min_x = x.saturating_sub(FEATURE_SEARCH_RADIUS);
    let max_x = (x + FEATURE_SEARCH_RADIUS).min(GRID_SIZE - 1);
    let min_y = y.saturating_sub(FEATURE_SEARCH_RADIUS);
    let max_y = (y + FEATURE_SEARCH_RADIUS).min(GRID_SIZE - 1);

    (min_y..=max_y).any(|row| {
        (min_x..=max_x).any(|column| biomes[row * GRID_SIZE + column] == target)
    })
}

fn nearby_river(rivers: &[bool], x: usize, y: usize) -> bool {
    let min_x = x.saturating_sub(FEATURE_SEARCH_RADIUS);
    let max_x = (x + FEATURE_SEARCH_RADIUS).min(GRID_SIZE - 1);
    let min_y = y.saturating_sub(FEATURE_SEARCH_RADIUS);
    let max_y = (y + FEATURE_SEARCH_RADIUS).min(GRID_SIZE - 1);

    (min_y..=max_y).any(|row| {
        rivers[row * GRID_SIZE + min_x..=row * GRID_SIZE + max_x]
            .iter()
            .any(|&is_river| is_river)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_are_deterministic_and_chunk_local() {
        let generator = SiteCandidateGenerator::new(WorldSeed::new(0xC0FFEE)).unwrap();
        let chunk = ChunkCoord::new(-2, 3);
        let first = generator.generate_chunk(chunk).unwrap();
        let second = generator.generate_chunk(chunk).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
        assert!(first.iter().all(|candidate| candidate.position().to_chunk().0 == chunk));
    }

    #[test]
    fn water_context_is_consistent_with_the_sampled_environment() {
        let generator = SiteCandidateGenerator::new(WorldSeed::new(42)).unwrap();
        let candidates = generator.generate_chunk(ChunkCoord::new(0, 0)).unwrap();

        for candidate in candidates {
            let environment = candidate.environment();
            match environment.biome() {
                Biome::Ocean => assert!(matches!(
                    environment.water(),
                    WaterFeature::ShallowOcean | WaterFeature::DeepOcean
                )),
                Biome::Beach => assert!(matches!(
                    environment.water(),
                    WaterFeature::None | WaterFeature::ShallowOcean
                )),
                _ => assert!(matches!(
                    environment.water(),
                    WaterFeature::None | WaterFeature::River
                )),
            }
        }
    }

    #[test]
    fn rejects_chunks_without_a_representable_hydrology_halo() {
        let generator = SiteCandidateGenerator::new(WorldSeed::new(7)).unwrap();
        let chunk = ChunkCoord::new(i64::MIN / CHUNK_SIZE, 0);
        assert_eq!(
            generator.generate_chunk(chunk),
            Err(SiteCandidateError::CoordinateOverflow(chunk))
        );
    }
}
