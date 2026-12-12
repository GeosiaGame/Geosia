//! Standard world generator.

use gs_schemas::GsExtraData;
use gs_schemas::coordinates::AbsChunkPos;
use gs_schemas::voxel::{chunk::Chunk, chunk_storage::PaletteStorage, voxeltypes::BlockEntry};

pub mod flat;
pub mod multi_noise;
pub mod noises;

/// Context data for world generation.
pub struct Context<'a> {
    /// The world seed.
    pub seed: u64,
    /// The chunk. Unmodifiable through here.
    pub chunk: &'a PaletteStorage<BlockEntry>,
    /// The ground Y level in this block position.
    pub ground_y: i32,
    /// The sea level for this planet.
    pub sea_level: i32,
}

/// A chunk generator
pub trait VoxelGenerator<ExtraData: GsExtraData>: Send + Sync {
    /// Generates a single chunk at the given coordinates, with the given pre-filled extra data.
    fn generate_chunk(&self, position: AbsChunkPos, extra_data: ExtraData::ChunkData) -> Chunk<ExtraData>;
}