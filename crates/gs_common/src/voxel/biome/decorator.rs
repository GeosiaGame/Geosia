//! World decorator registry & data

use std::fmt::Debug;
use std::hash::{Hash, Hasher};

use noise::NoiseFn;

use gs_schemas::coordinates::{AbsBlockPos, AbsChunkPos, RelBlockPos};
use gs_schemas::registry::{Registry, RegistryDataSet, RegistryName, RegistryObject};
use gs_schemas::voxel::chunk_storage::PaletteStorage;
use gs_schemas::voxel::voxeltypes::{BlockEntry, BlockRegistry};

use crate::voxel::biome::{BiomeDefinition, DIMS};

/// A placer function.
/// You can only mutate the current chunk in this!
pub type DecoratorPlacer = fn(
    definition: &DecoratorDefinition,
    chunk: &mut PaletteStorage<BlockEntry>,
    noise: &Box<dyn NoiseFn<i32, DIMS> + Send + Sync>,
    chunk_relative_pos: RelBlockPos,
    absolute_pos: AbsChunkPos,
    blocks: &BlockRegistry,
);
/// A count function.
/// return `true` if a decorator should be placed at this position.
pub type DecoratorPlacementCheck =
    fn(definition: &DecoratorDefinition, noise: &Box<dyn NoiseFn<i32, DIMS> + Send + Sync>, pos: AbsBlockPos, surface_height: i32, elevation: f64, temperature: f64, moisture: f64) -> bool;

/// A named registry of biome definitions.
pub type DecoratorRegistry = Registry<DecoratorDefinition>;

/// A definition of a decorator type, specifying properties such as registry name, shape, placement.
#[derive(Clone, Debug)]
pub struct DecoratorDefinition {
    /// The unique registry name
    pub name: RegistryName,
    /// The biomes this decorator can be placed in.
    pub biomes: RegistryDataSet<BiomeDefinition>,
    /// An offset added to the random placement function.
    pub salt: i32,
    /// The function that dictates if an object should be placed at a given block position
    /// The parameters are (this definition, weird noise, world position, terrain height, elevation, temperature, moisture).
    pub placement_check: DecoratorPlacementCheck,
    /// The placer for this definition.
    /// MAKE SURE YOU DO **NOT** GO OVER CHUNK BOUNDARIES.
    /// The parameters are (this definition, the chunk block storage, weird noise, chunk-relative block position, the chunk's position, the block registry).
    pub placer: DecoratorPlacer,
}

impl PartialEq for DecoratorDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Hash for DecoratorDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl RegistryObject for DecoratorDefinition {
    fn registry_name(&self) -> gs_schemas::registry::RegistryNameRef {
        self.name.as_ref()
    }
}
