//! All Biome-related types

pub mod decorator;

use gs_schemas::coordinates::AbsBlockPos;
use gs_schemas::registry::{Registry, RegistryObject};
use gs_schemas::voxel::voxeltypes::{BlockEntry, BlockRegistry};
use noise::NoiseFn;
use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Display};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use crate::prelude::*;
use crate::range::Range;
use crate::voxel::generator::Context;

/// Amount of dimensions used for world generation. 2 -> no looping; 3 -> looping in 1 horizontal direction; 4 -> looping in both horizontal directions
pub const DIMS: usize = 2; //4;

/// Global scale modification, every other value is multiplied with this.
pub const GLOBAL_SCALE_MOD: f64 = 64.0;
/// Expected amount of biomes per chunk
pub const EXPECTED_BIOME_COUNT: usize = 4;

/// A biome entry stored in the per-planet biome map.
#[derive(Clone, Copy, Debug, PartialOrd, PartialEq, Serialize, Deserialize)]
#[repr(C)]
pub struct BiomeEntry {
    /// The biome ID in registry.
    pub id: RegistryId,
    /// Weight map
    pub weight: f64,
}

impl BiomeEntry {
    /// Helper to construct a new biome entry.
    pub const fn new(id: RegistryId) -> Self {
        Self::new_with_weight(id, 0.0)
    }

    /// Helper to construct a new biome entry.
    pub const fn new_with_weight(id: RegistryId, weight: f64) -> Self {
        Self { id, weight }
    }

    /// Helper to look up the biome definition corresponding to this ID
    pub fn lookup<'r>(&self, registry: &'r BiomeRegistry) -> Option<&'r BiomeDefinition> {
        registry.lookup_id_to_object(self.id)
    }
}

/// A block placement function.
pub type BlockPicker = fn(pos: AbsBlockPos, ctx: &Context, registry: &BlockRegistry) -> Option<BlockEntry>;
/// A surface noise function.
/// Return
pub type SurfaceNoise = fn(pos: IVec2, noise: &(dyn NoiseFn<i32, DIMS> + Send + Sync)) -> f64;

/// A definition of a biome type, specifying properties such as registry name, shape, textures.
#[derive(Clone)]
pub struct BiomeDefinition {
    /// The unique registry name
    pub name: RegistryName,
    /// A color that can represent the biome on maps, debug views, etc.
    pub representative_color: Srgba,
    /// Can this biome generate in the world?
    pub can_generate: bool,
    /// Elevation of this biome.
    pub elevation: Range<f64>,
    /// Temperature of this biome.
    pub temperature: Range<f64>,
    /// Moisture of this biome.
    pub moisture: Range<f64>,
    /// The block placement rule source for this biome.
    pub block_picker: BlockPicker,
    /// The noise function for this biome.
    pub surface_noise: SurfaceNoise,
    /// The strength of this biome in the blending step.
    pub blend_influence: f64,
    /// The strength of this biome in the block placement step.
    pub block_influence: f64,
}

impl Debug for BiomeDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BiomeDefinition").field("id", &self.name).finish()
    }
}

impl Display for BiomeDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.name, f)
    }
}

impl PartialEq for BiomeDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Hash for BiomeDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl RegistryObject for BiomeDefinition {
    fn registry_name(&self) -> RegistryNameRef {
        self.name.as_ref()
    }
}

/// A named registry of biome definitions.
pub type BiomeRegistry = Registry<BiomeDefinition>;

/// Different noise layers for biome generation.
pub struct Noises<T, Base, Elevation, Temperature, Moisture, Weird>
    where
        Base: NoiseFn<T, DIMS> + Send + Sync,
        Elevation: NoiseFn<T, DIMS> + Send + Sync,
        Temperature: NoiseFn<T, DIMS> + Send + Sync,
        Moisture: NoiseFn<T, DIMS> + Send + Sync,
        Weird: NoiseFn<T, DIMS> + Send + Sync,
{
    /// Base noise from which all other noises are derived from
    pub base_terrain_noise: Base,
    /// Height noise (0~5)
    pub elevation_noise: Elevation,
    /// Temperature noise (0~5)
    pub temperature_noise: Temperature,
    /// Moisture noise (0~5)
    pub moisture_noise: Moisture,
    /// Weird noise (-4~4)
    /// use for seemingly random values that need to be deterministic, e.g. decorators
    pub weird_noise: Weird,

    pub(crate) _marker: PhantomData<T>
}

/// The registry name of [`VOID_BIOME`]
pub const VOID_BIOME_NAME: RegistryName = RegistryName::gs_const("void");

/// The void biome definition, used when no biomes have been generated
pub static VOID_BIOME: BiomeDefinition = BiomeDefinition {
    name: VOID_BIOME_NAME,
    representative_color: Srgba::NONE,
    elevation: Range::None,
    temperature: Range::None,
    moisture: Range::None,
    block_picker: |_pos, _ctx, _block_reg| None,
    surface_noise: |_point, _noise| 0.0,
    blend_influence: 0.0,
    block_influence: 0.0,
    can_generate: false,
};
