use crate::{
    aliases::{Array, MeasureFn, Size},
    bits::Bit,
};

pub trait ArrayMeasure<Q, const N: Size> {
    fn measure_with<B: Bit, M: MeasureFn<Q, B>>(&mut self, measure: M) -> Array<B, N>;
}

impl<Q, const N: Size> ArrayMeasure<Q, N> for Array<Q, N> {
    fn measure_with<B: Bit, M: MeasureFn<Q, B>>(&mut self, measure: M) -> Array<B, N> {
        self.each_mut().map(measure)
    }
}
