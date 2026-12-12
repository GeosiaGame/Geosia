//! Standard multi noise world generator.
//! Biomes are decided for every 2x2 block 'quart' instead of every block to save system resources.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::iter::zip;
use std::mem::MaybeUninit;
use std::ops::{Add, AddAssign, Deref, Div, Sub, SubAssign};
use std::rc::Rc;
use std::sync::Arc;

use bevy_math::{DVec2, IVec2, Vec3Swizzles};

use hashbrown::HashMap;
use noise::{NoiseFn, OpenSimplex, Value};
use serde::{Deserialize, Serialize};
use smallvec::*;
use spade::*;
use spade::handles::*;
use tracing::debug;

use gs_schemas::GsExtraData;
use gs_schemas::coordinates::*;
use gs_schemas::dependencies::itertools::{Itertools, iproduct};
use gs_schemas::registry::{RegistryId, RegistryNameRef};
use gs_schemas::voxel::{chunk::Chunk, chunk_storage::{ChunkStorage, PaletteStorage}};
use gs_schemas::voxel::voxeltypes::*;

use crate::prelude::*;
use crate::voxel::biome::decorator::DecoratorRegistry;
use crate::voxel::biome::*;
use crate::voxel::biomes::*;
use crate::voxel::generator::noises::*;
use crate::voxel::generator::{Context, VoxelGenerator};

/// Biome size in chunks
///
/// (untrue) Warning: decimal values break blending.
pub const BIOME_SIZE: f64 = 1.0;

const BIOME_BLEND_RADIUS: f64 = 32.0;
const BIOME_BLEND_RADIUS2: f64 = BIOME_BLEND_RADIUS * BIOME_BLEND_RADIUS;

const INTERPOLATION_FACTOR: f64 = QUART_DIMD;
const TRIANGULATION_INTERPOLATION_FLATNESS: f64 = 1.0;

const THREE_CHUNK_DIM_QUARTZ: usize = CHUNK_DIM_QUARTZ * 3;
/// offset for noise value lists so that they can contain values `-1..1` chunks around the current chunk.
const NOISE_TABLE_OFFSET: i32 = CHUNK_DIM_QUART * 2;
/// size of list 3x3 chunk area-sized list offset by [`NOISE_TABLE_OFFSET`] so that no values are negative.
const NOISE_TABLE_SIZE: usize = (CHUNK_DIM_QUART2 * 9 + NOISE_TABLE_OFFSET) as usize;
const DELAUNAY_MAP_EPSILON: f64 = 1.0e-5;

const fn table_index(x: i32, z: i32) -> usize {
    assert!(x < NOISE_TABLE_OFFSET && x >= -CHUNK_DIM_QUART);
    assert!(z < NOISE_TABLE_OFFSET && z >= -CHUNK_DIM_QUART);
    let x = (x + CHUNK_DIM_QUART) as usize;
    let z = (z + CHUNK_DIM_QUART) as usize;
    x + z * THREE_CHUNK_DIM_QUARTZ
}

// ts stupid btw
type NoiseInput = f64;
const CONVERTER_FN: fn(NoiseInput) -> NoiseInput = |pos: NoiseInput| pos as NoiseInput;
type Converter<Source> = Convert<NoiseInput, NoiseInput, Source, fn(NoiseInput) -> NoiseInput, DIMS>;
type Cached<Source> = Cache<NoiseInput, Converter<Source>, DIMS>;

type WeirdNoise = Cached<Fbm<Value>>;
type RealNoises = Noises<
    NoiseInput,
    Cached<Interpolate<NoiseInput, Fbm<OpenSimplex>, DIMS>>,
    Cached<Fbm<OpenSimplex>>,
    Cached<Fbm<OpenSimplex>>,
    Cached<Fbm<OpenSimplex>>,
    WeirdNoise
>;

type GsDelaunayTriangulation = DelaunayTriangulation<Center, _, _, _, HierarchyHintGenerator<NoiseInput>>;
type GsVertexHandle<'a> = VertexHandle<'a, Center>;

/// Standard world generator implementation
pub struct MultiNoiseGenerator {
    biome_registry: Arc<BiomeRegistry>,
    block_registry: Arc<BlockRegistry>,
    decorator_registry: Arc<DecoratorRegistry>,

    seed: u64,

    noises: RealNoises,
    point_offset_noise: OpenSimplex,

    default_biome_id: RegistryId,
    empty_biome_id: RegistryId,
}

impl<ED: GsExtraData> VoxelGenerator<ED> for MultiNoiseGenerator {
    fn generate_chunk(&self, chunk_pos: AbsChunkPos, extra_data: <ED as GsExtraData>::ChunkData) -> Chunk<ED> {
        let point: DVec2 = AbsBlockPos::from(chunk_pos).xz().as_dvec2();

        // Construct a new triangulation for this zone only.
        let mut triangulation = GsDelaunayTriangulation::new();
        for (x, z) in iproduct!(-2.0..=2.0, -2.0..=2.0) {
            let mut position: DVec2 = point + DVec2::new(x * CHUNK_DIMD, z * CHUNK_DIMD);
            position *= BIOME_SIZE * (GLOBAL_SCALE_MOD / CHUNK_DIMD);
            let shift = |position: DVec2| -> f64 {
                CHUNK_DIMD * 0.75 * <OpenSimplex as NoiseNDTo2D<f64, f64, DIMS>>::get_2d(&self.point_offset_noise, position.to_array())
            };
            let position = DVec2::new(position.x + shift(position), position.y + shift(position.perp()));

            let vertex = triangulation.insert(position.into())
                .unwrap_or_else(|err| panic!("failed to insert point {position:?} into delaunay triangulation. Cause: {err}"));
            self.assign_biome(triangulation.vertex_data_mut(vertex), position);
        }

        let vparams: [(SmallVec<[BiomeEntry; EXPECTED_BIOME_COUNT]>, (f64, f64, f64), i32); NOISE_TABLE_SIZE] = {
            let mut vparams: [MaybeUninit<(SmallVec<[BiomeEntry; EXPECTED_BIOME_COUNT]>, (f64, f64, f64), i32)>; NOISE_TABLE_SIZE] = unsafe { MaybeUninit::uninit().assume_init() };
            for (i, v) in vparams[..].iter_mut().enumerate() {
                let ix = (i % THREE_CHUNK_DIM_QUARTZ) as i32 - CHUNK_DIM_QUART;
                let iz = ((i / THREE_CHUNK_DIM_QUARTZ) % THREE_CHUNK_DIM_QUARTZ) as i32 - CHUNK_DIM_QUART;
                let ipos = IVec2::new(ix, iz);

                let (blended_biomes, noise) = self.find_biomes_at_point(
                    ipos.as_dvec2().add(point).into(),
                    &mut triangulation,
                );

                let h = self.elevation_noise(ipos, chunk_pos.xz(), &self.biome_registry, &blended_biomes, &self.noises);
                v.write((blended_biomes, noise, h));
            }
            unsafe { std::mem::transmute(vparams) }
        };

        let (air_block_id, _) = self.block_registry
            .lookup_name_to_object(EMPTY_BLOCK_NAME.as_ref()).unwrap();
        let (_void_biome_id, _) = self.biome_registry
            .lookup_name_to_object(VOID_BIOME_NAME.as_ref()).unwrap();
        let mut chunk = Chunk::new(BlockEntry::new(air_block_id, 0), extra_data);

        for (quart_x, quart_y, quart_z) in iproduct!(0..CHUNK_DIM_QUART, 0..CHUNK_DIM_QUART, 0..CHUNK_DIM_QUART) {
            let index = table_index(quart_x, quart_z);
            let (ref blended_biomes, _, height) = vparams[index];

            let mut biomes: SmallVec<[(&BiomeDefinition, f64); EXPECTED_BIOME_COUNT]> = SmallVec::new();
            for b in blended_biomes {
                let e = b.lookup(&self.biome_registry).unwrap();
                let w = b.weight * e.block_influence;
                biomes.push((e, w));
            }
            // sort by descending block influence (largest first)
            biomes.sort_by(|(_, w1), (_, w2)| w2.total_cmp(w1));

            for (ox, oy, oz) in iproduct!(0..QUART_DIM, 0..QUART_DIM, 0..QUART_DIM) {
                let b_pos = InChunkPos::try_new(quart_x * QUART_DIM + ox, quart_y * QUART_DIM + oy, quart_z * QUART_DIM + oz).unwrap();
                let g_pos = chunk_pos.block_pos(b_pos);

                let shift = RelBlockPos::new(
                    <OpenSimplex as NoiseNDTo2D<i32, f64, DIMS>>::get_2d(&self.point_offset_noise, [g_pos.x, g_pos.z]) as i32,
                    0,
                    <OpenSimplex as NoiseNDTo2D<i32, f64, DIMS>>::get_2d(&self.point_offset_noise, [g_pos.x, -g_pos.z]) as i32,
                );
                let g_pos = g_pos + shift;

                for (biome, _) in biomes.iter() {
                    let ctx = Context {
                        seed: self.seed,
                        chunk: &chunk.blocks,
                        ground_y: height,
                        sea_level: 0, /* hardcoded for now... */
                    };
                    let result = (biome.block_picker)(g_pos, &ctx, &self.block_registry);
                    if let Some(result) = result {
                        chunk.blocks.put(b_pos, result);
                    }
                }
            }
        }

        // FIXME this is way too slow, make biome noise & placement be precomputed.
        for (ix, iz) in iproduct!(
            -CHUNK_DIM_QUART..NOISE_TABLE_OFFSET,
            -CHUNK_DIM_QUART..NOISE_TABLE_OFFSET
        ) {
            let index = table_index(ix, iz);
            let (ref blend, (elevation, temperature, moisture), height) = vparams[index];

            for (ox, iy, oz) in iproduct!(0..QUART_DIM, -CHUNK_DIM..(CHUNK_DIM * 2), 0..QUART_DIM) {
                let b_pos = RelBlockPos::new(ix * QUART_DIM + ox, iy, iz * QUART_DIM + oz);
                let g_pos = AbsBlockPos::from(chunk_pos) + b_pos;

                let shift = RelBlockPos::new(
                    <OpenSimplex as NoiseNDTo2D<i32, f64, DIMS>>::get_2d(&self.point_offset_noise, [-g_pos.x, g_pos.z]) as i32,
                    0,
                    <OpenSimplex as NoiseNDTo2D<i32, f64, DIMS>>::get_2d(&self.point_offset_noise, [g_pos.x, -g_pos.z]) as i32,
                );
                let b_pos = b_pos + shift;

                Self::place_decorators(
                    &mut chunk.blocks,
                    blend,
                    chunk_pos,
                    b_pos,
                    &self.decorator_registry,
                    &self.block_registry,
                    &self.biome_registry,
                    height,
                    elevation,
                    temperature,
                    moisture,
                    &self.noises.weird_noise,
                );
            }
        }

        chunk
    }
}

impl MultiNoiseGenerator {
    /// create a new [`MultiNoiseGenerator`].
    pub fn new(
        seed: u64,
        biome_registry: Arc<BiomeRegistry>,
        block_registry: Arc<BlockRegistry>,
        decorator_registry: Arc<DecoratorRegistry>,
        default_biome: RegistryNameRef,
        empty_biome: RegistryNameRef,
    ) -> Self {
        let seed_int = seed as u32;

        Self {
            default_biome_id: biome_registry.lookup_name_to_object(default_biome)
                .expect(&format!("Default biome {default_biome} is invalid."))
                .0,
            empty_biome_id: biome_registry.lookup_name_to_object(empty_biome)
                .expect(&format!("Default biome {empty_biome} is invalid."))
                .0,

            biome_registry,
            block_registry,
            decorator_registry,

            seed,

            noises: RealNoises {
                base_terrain_noise: configure_noise_interpolation(Fbm::<OpenSimplex>::new(seed_int)
                    .set_octaves(&[-4.0, 1.0, 1.0, 0.0])),
                elevation_noise: convert_and_cache(Fbm::<OpenSimplex>::new(seed_int.wrapping_pow(1347))
                    .set_octaves(&[1.0, 2.0, 2.0, 1.0])),
                temperature_noise: convert_and_cache(Fbm::<OpenSimplex>::new(seed_int.wrapping_pow(2349))
                    .set_octaves(&[1.0, 2.0, 2.0, 1.0])),
                moisture_noise: convert_and_cache(Fbm::<OpenSimplex>::new(seed_int.wrapping_shl(3243))
                    .set_octaves(&[1.0, 2.0, 2.0, 1.0])),
                weird_noise: convert_and_cache(Fbm::<Value>::new(seed_int.wrapping_shr(9357))
                    .set_octaves(&[4.0, 2.0, 0.0, 4.0, -25.0])),
            },
            point_offset_noise: OpenSimplex::new(seed_int.wrapping_mul(5463)),
        }
    }

    fn place_decorators<'a>(
        chunk: &mut PaletteStorage<BlockEntry>,
        biomes: &SmallVec<[BiomeEntry; EXPECTED_BIOME_COUNT]>,

        chunk_pos: AbsChunkPos,
        in_chunk_pos: RelBlockPos,

        decorator_registry: &DecoratorRegistry,
        block_registry: &BlockRegistry,
        biome_registry: &BiomeRegistry,

        height: i32,
        elevation: f64, temperature: f64, moisture: f64,
        weird_noise: &'a WeirdNoise,
    ) {
        let weird_noise: Box<dyn NoiseFn<i32, DIMS> + Send + Sync> = Box::new(weird_noise.clone());
        for (_, _, decorator) in decorator_registry.iter() {
            if !biomes.iter().any(|b| decorator.biomes.contains_value(b.lookup(biome_registry).unwrap(), biome_registry)) {
                continue;
            }
            let g_pos = in_chunk_pos + AbsBlockPos::from(chunk_pos);
            if (decorator.placement_check)(decorator, &weird_noise, g_pos, height, elevation, temperature, moisture) {
                (decorator.placer)(decorator, chunk, &weird_noise, in_chunk_pos, chunk_pos, block_registry);
            }
        }
    }

    fn elevation_noise(
        self,
        in_chunk_quart_pos: IVec2,
        chunk_pos: IVec2,
        biome_registry: &BiomeRegistry,
        blend: &SmallVec<[BiomeEntry; EXPECTED_BIOME_COUNT]>,
        noises: &RealNoises,
    ) -> i32 {
        let base_terrain_noise = noises.base_terrain_noise.clone();
        let base_terrain_noise: Box<dyn NoiseFn<i32, DIMS> + Send + Sync> = Box::new(base_terrain_noise);
        let nf = |p: IVec2, b: &BiomeDefinition| ((b.surface_noise)(p, &base_terrain_noise) + 1.0) / 2.0;
        let pos = IVec2::new(
            ((in_chunk_quart_pos.x * QUART_DIM + (chunk_pos.x * CHUNK_DIM)) as f64 / GLOBAL_SCALE_MOD) as i32,
            ((in_chunk_quart_pos.y * QUART_DIM + (chunk_pos.y * CHUNK_DIM)) as f64 / GLOBAL_SCALE_MOD) as i32,
        );

        let mut heights = 0.0;
        let mut weights = 0.0;
        for entry in blend {
            if entry.id == self.empty_biome_id {
                continue;
            }
            let biome = entry.lookup(biome_registry).unwrap();
            let noise = nf(pos, biome);
            let strength = entry.weight * biome.blend_influence;
            heights += noise * strength;
            weights += strength;
        }
        (heights / weights) as i32
    }

    fn assign_biome(&self, center: &mut Center, pos: DVec2) {
        center.init_noise(pos, &self.noises);

        // go over all centers and assign biomes to them based on noise & other parameters.
        if center.biome.is_some() {
            return;
        }
        if center.ocean {
            center.biome = Some(
                self.biome_registry
                    .lookup_name_to_object(OCEAN_BIOME_NAME.as_ref())
                    .unwrap()
                    .0,
            );
        } else if center.water {
            center.biome = Some(
                self.biome_registry
                    .lookup_name_to_object(LAKE_BIOME_NAME.as_ref())
                    .unwrap()
                    .0,
            );
        } else if center.coast {
            center.biome = Some(
                self.biome_registry
                    .lookup_name_to_object(BEACH_BIOME_NAME.as_ref())
                    .unwrap()
                    .0,
            );
        } else {
            for (id, _, biome) in self.biome_registry.iter() {
                if biome.can_generate
                    && biome.elevation.contains(center.noise.elevation)
                    && biome.temperature.contains(center.noise.temperature)
                    && biome.moisture.contains(center.noise.moisture)
                {
                    center.biome = Some(id);
                    return;
                }
            }
        }

        if center.biome.is_none() {
            // could not find a biome
            debug!("found no biome for point {:?}, noise values: {:?}", pos, center.noise);
        }
    }

    fn find_biomes_at_point(
        self,
        point: Point2<f64>,
        triangulation: &mut GsDelaunayTriangulation,
    ) -> (SmallVec<[BiomeEntry; EXPECTED_BIOME_COUNT]>, (f64, f64, f64)) {
        let interpolator = triangulation.natural_neighbor();
        let gradients = interpolator.estimate_gradients(|v| v.data().weight);

        let point_elevation = interpolator.interpolate_gradient(|v| v.data().noise.elevation, &gradients, TRIANGULATION_INTERPOLATION_FLATNESS, point).unwrap_or(0.0);
        let point_temperature = interpolator.interpolate_gradient(|v| v.data().noise.temperature, &gradients, TRIANGULATION_INTERPOLATION_FLATNESS, point).unwrap_or(0.0);
        let point_moisture = interpolator.interpolate_gradient(|v| v.data().noise.moisture, &gradients, TRIANGULATION_INTERPOLATION_FLATNESS, point).unwrap_or(0.0);

        let mut to_blend = SmallVec::<[BiomeEntry; EXPECTED_BIOME_COUNT]>::new();
        let mut weights: Vec<(FixedVertexHandle, f64)> = Vec::new();
        interpolator.get_weights(point, &mut weights);

        if weights.is_empty() {
            return (to_blend, (0.0, 0.0, 0.0));
        }
        for (node, weight) in weights {
            let node = triangulation.vertex(node);
            if let Some(biome) = *node.data().biome {
                if biome == self.empty_biome_id {
                    continue;
                }

                if let Some(blend) = to_blend.iter_mut().find(|&e| e.id == biome) {
                    blend.weight += weight;
                } else {
                    to_blend.push(BiomeEntry {
                        id: biome,
                        weight,
                    });
                }
            }
        }
        to_blend.sort_by(|&e1, &e2| e2.weight.total_cmp(&e1.weight));

        (to_blend, (point_elevation, point_temperature, point_moisture))
    }
}

fn configure_noise_interpolation<Source>(source: Source) -> Cached<Interpolate<f64, Source, DIMS>>
where
    Source: NoiseFn<f64, DIMS> + Send + Sync
{
    convert_and_cache(
        Interpolate::new(
            source,
            [INTERPOLATION_FACTOR; DIMS]
        )
    )
}

fn convert_and_cache<Source>(source: Source) -> Cached<Source>
where
    Source: NoiseFn<f64, DIMS> + Send + Sync
{
    Cache::new(Converter::new(
        source,
        CONVERTER_FN
    ))
}

#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Debug)]
struct NoiseValues {
    elevation: f64,
    temperature: f64,
    moisture: f64,
}

/// Center of a voronoi cell, corner of a delaunay triangle
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Center {
    /// Center of the cell, e.g. the delaunay vertex position.
    pub point: DVec2,
    noise: NoiseValues,
    biome: Option<RegistryId>,
    weight: f64,

    water: bool,
    ocean: bool,
    coast: bool,
}

impl Default for Center {
    fn default() -> Center {
        Self {
            point,
            noise: NoiseValues::default(),
            biome: None,
            weight: 0.0,

            water: false,
            ocean: false,
            coast: false,
        }
    }
}

impl Center {
    fn init_noise(&mut self, pos: DVec2, noises: &RealNoises) {
        let pos = pos.div(GLOBAL_SCALE_MOD);
        let elevation = noises.elevation_noise.get_2d(pos);
        let temperature = noises.temperature_noise.get_2d(pos);
        let moisture = noises.moisture_noise.get_2d(pos);

        self.noise = NoiseValues {
            elevation,
            temperature,
            moisture,
        };
    }
}

impl HasPosition for Center {
    type Scalar = f64;
    fn position(&self) -> Point2<Self::Scalar> {
        Point2::new(self.point.x, self.point.y)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
struct PointEdge(DVec2, DVec2);

/// Edge of a voronoi cell & delaunay triangle
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Edge {
    /// Delaunay edge start (center)
    pub d0: usize,
    /// Delaunay edge end (center)
    pub d1: usize,
    /// Voronoi edge start (corner)
    pub v0: usize,
    /// Voronoi edge end (corner)
    pub v1: usize,
}

/// Corner of a voronoi cell, center of a delaunay triangle
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Corner {
    /// Location of the corner
    pub point: DVec2,

    /// Adjacent center indices
    touches: Vec<usize>,
    /// adjacent edge indices
    protrudes: Vec<usize>,
    /// adjacent corner indices
    adjacent: Vec<usize>,
}

impl Corner {
    fn new(position: DVec2) -> Corner {
        Self {
            point: position,

            touches: Vec::new(),
            protrudes: Vec::new(),
            adjacent: Vec::new(),
        }
    }
}
