use std::alloc::{Allocator, Global};

use qstd_brand::brands::{Brand, DefaultBrand};
use qstd_core::{
    aliases::Size,
    machine::Machine,
    rotations::Angles,
    strictness::{DefaultStrictness, Strictness},
};
use qstd_num::{
    complex::{Complex, complex_one},
    float::{DefaultFloat, Float},
    random::{Random, Sample},
};

#[cfg(feature = "rand")]
use qstd_num::random::DefaultRandom;

use crate::{qubits::Qubit, slots::Position};

#[cfg(feature = "rand")]
pub type Seed = u64;

pub struct StateVec<
    #[cfg(not(feature = "rand"))] R: Sample<F>,
    #[cfg(feature = "rand")] R: Sample<F> = DefaultRandom,
    B: Brand = DefaultBrand,
    F: Float = DefaultFloat,
    S: Strictness = DefaultStrictness,
    A: Allocator = Global,
> {
    amplitudes: Vec<Complex<F>, A>,
    positions: Vec<Position>,
    random: R,
    brand: B,
    strictness: S,
}

pub const OVERFLOW: &str = "capacity overflow";

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> StateVec<R, B, F, S, A> {
    pub(crate) fn construct(
        random: R,
        brand: B,
        strictness: S,
        allocator: A,
        capacity: Size,
    ) -> Self {
        let mut amplitudes = Vec::with_capacity_in(1 << capacity, allocator);
        let positions = Vec::with_capacity(capacity);

        amplitudes.push(complex_one());

        Self {
            amplitudes,
            positions,
            random,
            brand,
            strictness,
        }
    }

    pub const fn qubits(&self) -> Size {
        self.amplitudes.len().trailing_zeros() as usize
    }
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Machine
    for StateVec<R, B, F, S, A>
{
    type Qubit = Qubit<B>;
    type Bit = bool;
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Angles
    for StateVec<R, B, F, S, A>
{
    type Float = F;
}
