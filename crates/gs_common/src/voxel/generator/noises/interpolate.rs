use core::marker::PhantomData;
use std::fmt::Debug;
use noise::NoiseFn;
use num_traits::{ConstOne, Num};
use gs_schemas::math::interpolate;

/// Noise function that blends the output value from the source function with cubic interpolation.
#[derive(Clone)]
pub struct Interpolate<T, Source, const DIM: usize>
where
    T: Num,
    Source: NoiseFn<T, DIM>,
{
    /// Outputs a value.
    pub source: Source,
    /// Interpolation cell sizes per dimension axis. Same order as the `point` argument in `NoiseFn.get`
    cell_sizes: [T; DIM],

    phantom: PhantomData<T>,
}

impl<T, Source, const DIM: usize> Interpolate<T, Source, DIM>
where
    T: Num + ConstOne,
    Source: NoiseFn<T, DIM>,
{
    pub fn new(source: Source, cell_sizes: [T; DIM]) -> Self {
        Self {
            source,
            cell_sizes,
            phantom: PhantomData,
        }
    }
    
    fn two() -> T {
        T::one() + T::one()
    }
}

impl<T, Source> NoiseFn<T, 1> for Interpolate<T, Source, 1>
where
    T: Num + ConstOne + TryFrom<usize> + Into<f64> + Copy + Debug,
    Source: NoiseFn<T, 1>,
{
    fn get(&self, point: [T; 1]) -> f64 {
        let source_values = {
            let mut source_values = [0.0; 4];
            for x in 0..4 {
                let x_o = (convert_to_t::<T>(x) - Self::two()) * self.cell_sizes[0];
                source_values[x] = self.source.get([point[0] + x_o]);
            }
            source_values
        };

        // Now perform the cubic interpolation and return.
        interpolate::cubic(source_values, convert_to_f64(point)[0])
    }
}

impl<T, Source> NoiseFn<T, 2> for Interpolate<T, Source, 2>
where
    T: Num + ConstOne + TryFrom<usize> + Into<f64> + Copy + Debug,
    Source: NoiseFn<T, 2>,
{
    fn get(&self, point: [T; 2]) -> f64 {
        let source_values = {
            let mut source_values = [[0.0; 4]; 4];
            for x in 0..4 {
                let x_o = (convert_to_t::<T>(x) - Self::two()) * self.cell_sizes[0];
                for y in 0..4 {
                    let y_o = (convert_to_t::<T>(y) - Self::two()) * self.cell_sizes[1];
                    source_values[x][y] = self.source.get([point[0] + x_o, point[1] + y_o]);
                }
            }
            source_values
        };

        // Now perform the cubic interpolation and return.
        interpolate::bicubic(source_values, convert_to_f64(point))
    }
}

impl<T, Source> NoiseFn<T, 3> for Interpolate<T, Source, 3>
where
    T: Num + ConstOne + TryFrom<usize> + Into<f64> + Copy + Debug,
    Source: NoiseFn<T, 3>,
{
    fn get(&self, point: [T; 3]) -> f64 {
        let source_values = {
            let mut source_values = [[[0.0; 4]; 4]; 4];
            for x in 0..4 {
                let x_o = (convert_to_t::<T>(x) - Self::two()) * self.cell_sizes[0];
                for y in 0..4 {
                    let y_o = (convert_to_t::<T>(y) - Self::two()) * self.cell_sizes[1];
                    for z in 0..4 {
                        let z_o = (convert_to_t::<T>(z) - Self::two()) * self.cell_sizes[2];
                        source_values[x][y][z] = self.source.get([point[0] + x_o, point[1] + y_o, point[2] + z_o]);
                    }
                }
            }
            source_values
        };

        // Now perform the cubic interpolation and return.
        interpolate::tricubic(source_values, convert_to_f64(point))
    }
}

impl<T, Source> NoiseFn<T, 4> for Interpolate<T, Source, 4>
where
    T: Num + ConstOne + TryFrom<usize> + Into<f64> + Copy + Debug,
    Source: NoiseFn<T, 4>,
{
    fn get(&self, point: [T; 4]) -> f64 {
        let source_values = {
            let mut source_values = [[[[0.0; 4]; 4]; 4]; 4];
            for x in 0..4 {
                let x_o = (convert_to_t::<T>(x) - Self::two()) * self.cell_sizes[0];
                for y in 0..4 {
                    let y_o = (convert_to_t::<T>(y) - Self::two()) * self.cell_sizes[1];
                    for z in 0..4 {
                        let z_o = (convert_to_t::<T>(z) - Self::two()) * self.cell_sizes[2];
                        for w in 0..4 {
                            let w_o = (convert_to_t::<T>(w) - Self::two()) * self.cell_sizes[3];
                            source_values[x][y][z][w] = self.source.get([point[0] + x_o, point[1] + y_o, point[2] + z_o, point[3] + w_o]);
                        }
                    }
                }
            }
            source_values
        };

        // Now perform the cubic interpolation and return.
        interpolate::pentacubic(source_values, convert_to_f64(point))
    }
}

fn convert_to_t<T>(index: usize) -> T
where
    T: Num
{
    match index {
        0 => T::zero(),
        1 => T::one(),
        2 => T::one() + T::one(),
        3 => T::one() + T::one() + T::one(),
        _ => panic!("invalid value {}!", index)
    }
}

fn convert_to_f64<T, const N: usize>(array: [T; N]) -> [f64; N]
where
    T: Into<f64> + Copy,
{
    let mut result = [0.0; N];
    for i in 0..N {
        result[i] = T::into(array[i]);
    }
    result
}
