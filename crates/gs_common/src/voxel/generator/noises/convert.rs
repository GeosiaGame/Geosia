use std::marker::PhantomData;
use noise::NoiseFn;

/// Noise function converts a f64-based noise function to a [`T`]-based one.
#[derive(Clone)]
pub struct Convert<T, U, Source, const DIM: usize>
where
    Source: NoiseFn<U, DIM>,
{
    /// Outputs a value.
    pub source: Source,
    converter: fn(T) -> U,

    phantom: PhantomData<T>,
}

impl<T, U, Source, const DIM: usize> Convert<T, U, Source, DIM>
where
    Source: NoiseFn<U, DIM>,
{
    pub fn new(source: Source, converter: fn(T) -> U) -> Self {
        Self {
            source,
            converter,
            phantom: PhantomData,
        }
    }
}

impl<T, U, Source, const DIM: usize> NoiseFn<T, DIM> for Convert<T, U, Source, DIM>
where
    T: Copy + Default,
    U: Copy + Default,
    Source: NoiseFn<U, DIM>,
{
    fn get(&self, point: [T; DIM]) -> f64 {
        let mut real_point = [U::default(); DIM];
        for i in 0..DIM {
            real_point[i] = (self.converter)(point[i]);
        }
        self.source.get(real_point)
    }
}
