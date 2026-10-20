use core::marker::PhantomData;
use std::ops::{Add, Mul, Sub};
use noise::NoiseFn;
use gs_schemas::math::interpolate;

/// Noise function that blends the output value from the source function with cubic interpolation.
#[derive(Clone)]
pub struct Interpolate<T, Source, const DIM: usize>
where
    Source: NoiseFn<T, DIM>,
{
    /// Outputs a value.
    pub source: Source,
    /// Interpolation cell sizes per dimension axis. Same order as the `point` argument in `NoiseFn.get`
    cell_sizes: [f64; DIM],

    phantom: PhantomData<T>,
}

impl<T, Source, const DIM: usize> Interpolate<T, Source, DIM>
where
    Source: NoiseFn<T, DIM>,
{

    pub fn new(source: Source, cell_sizes: [f64; DIM]) -> Self {
        Self {
            source,
            cell_sizes,
            phantom: PhantomData,
        }
    }
}

impl<T, Source> NoiseFn<T, 1> for Interpolate<T, Source, 1>
where
    T: From<f64> + Into<f64> + Add<Output = T> + Mul<Output = T> + Sub<Output = T> + Copy,
    Source: NoiseFn<T, 1>,
{
    fn get(&self, point: [T; 1]) -> f64 {
        let mut n1 = [0.0_f64; 4];
        for x in 0..4 {
            let x_o = T::from((x as f64 - 2.0) * self.cell_sizes[0]);
            n1[x] = self.source.get([point[0] + x_o]);
        }

        // Now perform the cubic interpolation and return.
        interpolate::cubic(n1, point[0].into())
    }
}

impl<T, Source> NoiseFn<T, 2> for Interpolate<T, Source, 2>
where
    T: From<f64> + Into<f64> + Add<Output = T> + Mul<Output = T> + Sub<Output = T> + Copy,
    Source: NoiseFn<T, 2>,
{
    fn get(&self, point: [T; 2]) -> f64 {
        let mut n1 = [0.0_f64; 4];
        for x in 0..4 {
            let x_o = T::from((x as f64 - 2.0) * self.cell_sizes[0]);

            let mut n2 = [0.0_f64; 4];
            for y in 0..4 {
                let y_o = T::from((y as f64 - 2.0) * self.cell_sizes[1]);
                n2[y] = self.source.get([point[0] + x_o, point[1] + y_o]);
            }
            n1[x] = interpolate::cubic(n2, point[0].into());
        }

        // Now perform the cubic interpolation and return.
        interpolate::cubic(n1, point[1].into())
    }
}

impl<T, Source> NoiseFn<T, 3> for Interpolate<T, Source, 3>
where
    T: From<f64> + Into<f64> + Add<Output = T> + Mul<Output = T> + Sub<Output = T> + Copy,
    Source: NoiseFn<T, 3>,
{
    fn get(&self, point: [T; 3]) -> f64 {
        let mut n1 = [0.0_f64; 4];
        for x in 0..4 {
            let x_o = T::from((x as f64 - 2.0) * self.cell_sizes[0]);

            let mut n2 = [0.0_f64; 4];
            for y in 0..4 {
                let y_o = T::from((y as f64 - 2.0) * self.cell_sizes[1]);

                let mut n3 = [0.0_f64; 4];
                for z in 0..4 {
                    let z_o = T::from((z as f64 - 2.0) * self.cell_sizes[2]);
                    n3[z] = self.source.get([point[0] + x_o, point[1] + y_o, point[2] + z_o]);
                }
                n2[y] = interpolate::cubic(n3, point[0].into());
            }
            n1[x] = interpolate::cubic(n2, point[1].into());
        }

        // Now perform the cubic interpolation and return.
        interpolate::cubic(n1, point[2].into())
    }
}

impl<T, Source> NoiseFn<T, 4> for Interpolate<T, Source, 4>
where
    T: From<f64> + Into<f64> + Add<Output = T> + Mul<Output = T> + Sub<Output = T> + Copy,
    Source: NoiseFn<T, 4>,
{
    fn get(&self, point: [T; 4]) -> f64 {
        let mut n1 = [0.0_f64; 4];
        for x in 0..4 {
            let x_o = T::from((x as f64 - 2.0) * self.cell_sizes[0]);

            let mut n2 = [0.0_f64; 4];
            for y in 0..4 {
                let y_o = T::from((y as f64 - 2.0) * self.cell_sizes[1]);

                let mut n3 = [0.0_f64; 4];
                for z in 0..4 {
                    let z_o = T::from((z as f64 - 2.0) * self.cell_sizes[2]);

                    let mut n4 = [0.0_f64; 4];
                    for w in 0..4 {
                        let w_o = T::from((w as f64 - 2.0) * self.cell_sizes[3]);
                        n4[w] = self.source.get([point[0] + x_o, point[1] + y_o, point[2] + z_o, point[3] + w_o]);
                    }
                    n3[z] = interpolate::cubic(n4, point[0].into());
                }
                n2[y] = interpolate::cubic(n3, point[1].into());
            }
            n1[x] = interpolate::cubic(n2, point[2].into());
        }

        // Now perform the cubic interpolation and return.
        interpolate::cubic(n1, point[3].into())
    }
}
