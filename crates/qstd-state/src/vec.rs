use std::alloc::{Allocator, Global};

use qstd_brand::brands::{Brand, Branded, DefaultBrand};
use qstd_core::{
    aliases::Size,
    allocate::Allocate,
    clifford::Clifford,
    clifford_t::CliffordT,
    machine::{Machine, Register, VecRegister},
    measure::Measure,
    pauli::Pauli,
    release::Release,
    rotations::Angles,
    strictness::{DefaultStrictness, Strictness},
    take::Take,
};
use qstd_index::non_max::NonMaxIndex;
use qstd_num::{
    approximate::compare_approx_eq,
    complex::{Complex, complex_one, complex_zero},
    consts::frac_1_sqrt_2,
    float::{DefaultFloat, Float},
    probability::Probability,
    random::{Random, Sample},
    real::Real,
};

#[cfg(feature = "rand")]
use qstd_num::random::DefaultRandom;

use crate::{
    qubits::Qubit,
    slots::{Position, Slot},
};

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
pub const RELEASED: &str = "qubit was already released";
pub const UNKNOWN: &str = "qubit is not known to this state vector";
pub const NOT_FINITE: &str = "probability is not finite";
pub const SUPERPOSED: &str = "released qubit must be in a computational basis state";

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

    pub const fn strictness(&self) -> S {
        self.strictness
    }
}

// HELPERS

fn non_max(value: Size) -> NonMaxIndex {
    NonMaxIndex::new(value).expect(OVERFLOW)
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> StateVec<R, B, F, S, A> {
    /// Returns the slot of the given qubit within `positions`, checking its brand.
    fn id(&self, qubit: &Qubit<B>) -> Size {
        self.brand.assert(qubit.brand());

        qubit.index().get().expect(RELEASED).get()
    }

    /// Returns the bit position of the given qubit within amplitude indices.
    fn position(&self, qubit: &Qubit<B>) -> Size {
        let id = self.id(qubit);

        self.positions[id].get().expect(UNKNOWN).get()
    }

    /// Calls `function` on every amplitude pair `(i, i | 1 << position)` with the bit clear in `i`.
    fn pairs<P: FnMut(&mut Complex<F>, &mut Complex<F>)>(
        &mut self,
        position: Size,
        mut function: P,
    ) {
        let bit = 1 << position;

        for zero in 0..self.amplitudes.len() {
            if zero & bit == 0 {
                let one = zero | bit;

                let (low, high) = self.amplitudes.split_at_mut(one);

                function(&mut low[zero], &mut high[0]);
            }
        }
    }

    /// Same as [`pairs`], but only for indices where the `control` bit is set.
    ///
    /// [`pairs`]: Self::pairs
    fn controlled_pairs<P: FnMut(&mut Complex<F>, &mut Complex<F>)>(
        &mut self,
        control: Size,
        target: Size,
        mut function: P,
    ) {
        let control_bit = 1 << control;
        let target_bit = 1 << target;

        for zero in 0..self.amplitudes.len() {
            if zero & target_bit == 0 && zero & control_bit != 0 {
                let one = zero | target_bit;

                let (low, high) = self.amplitudes.split_at_mut(one);

                function(&mut low[zero], &mut high[0]);
            }
        }
    }

    /// Multiplies every amplitude with the given bit set by `factor`.
    fn phase(&mut self, position: Size, factor: Complex<F>) {
        self.pairs(position, |_, one| *one = *one * factor);
    }

    /// Returns the probability of measuring `1` on the given bit position.
    fn probability_one(&self, position: Size) -> F {
        let bit = 1 << position;

        self.amplitudes
            .iter()
            .enumerate()
            .filter(|(index, _)| index & bit != 0)
            .map(|(_, amplitude)| amplitude.norm_squared())
            .sum()
    }

    /// Collapses the state onto the given outcome, renormalizing the remaining amplitudes.
    fn collapse(&mut self, position: Size, outcome: bool, probability_one: F) {
        let bit = 1 << position;

        let kept = if outcome {
            probability_one
        } else {
            F::ONE - probability_one
        };

        let factor = F::ONE / kept.sqrt();

        for (index, amplitude) in self.amplitudes.iter_mut().enumerate() {
            if (index & bit != 0) == outcome {
                amplitude.scale(factor);
            } else {
                *amplitude = complex_zero();
            }
        }
    }

    /// Samples and applies a measurement of the given bit position.
    fn measure_position(&mut self, position: Size) -> bool {
        let probability_one = self.probability_one(position);

        let real = Real::new(probability_one).expect(NOT_FINITE);

        let outcome = self.random.sample(Probability::clamped(real));

        self.collapse(position, outcome, probability_one);

        outcome
    }

    /// Removes the given bit position from the state, keeping the half with `outcome`.
    ///
    /// The qubit must already be in the computational basis state `outcome`.
    fn compact(&mut self, position: Size, outcome: bool) {
        let low_mask = (1 << position) - 1;

        let half = self.amplitudes.len() >> 1;

        // `source >= index` always holds, so reading ahead of the write position is safe
        for index in 0..half {
            let low = index & low_mask;
            let high = (index & !low_mask) << 1;

            let source = high | ((outcome as Size) << position) | low;

            self.amplitudes[index] = self.amplitudes[source];
        }

        self.amplitudes.truncate(half);

        // every qubit above the removed one moves down by one position
        for slot in self.positions.iter_mut() {
            if let Slot::Active(other) = slot {
                let other_position = other.get();

                if other_position > position {
                    *other = non_max(other_position - 1);
                }
            }
        }
    }
}

// MACHINE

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

// LIFECYCLE

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Allocate
    for StateVec<R, B, F, S, A>
{
    fn qubit(&mut self) -> Self::Qubit {
        // the new qubit becomes the most significant bit, in the `|0>` state
        let position = self.qubits();

        let length = self.amplitudes.len();

        self.amplitudes.resize(length << 1, complex_zero());

        let slot = Slot::Active(non_max(position));

        // reuse released slots, so that repeated allocation does not grow `positions`
        let id = match self.positions.iter().position(Slot::is_released) {
            Some(id) => {
                self.positions[id] = slot;

                id
            }
            None => {
                self.positions.push(slot);

                self.positions.len() - 1
            }
        };

        let index = Slot::Active(non_max(id));

        // SAFETY: `id` is a fresh slot owned by this state vector, branded with its brand
        unsafe { Qubit::new(index, self.brand) }
    }
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Measure
    for StateVec<R, B, F, S, A>
{
    fn measure(&mut self, qubit: &mut Self::Qubit) -> Self::Bit {
        let position = self.position(qubit);

        self.measure_position(position)
    }
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Release
    for StateVec<R, B, F, S, A>
{
    fn release(&mut self, mut qubit: Self::Qubit) {
        let id = self.id(&qubit);
        let position = self.position(&qubit);

        let probability_one = self.probability_one(position);

        let outcome = if compare_approx_eq(probability_one, F::ZERO) {
            false
        } else if compare_approx_eq(probability_one, F::ONE) {
            true
        } else {
            assert!(!S::STRICT, "{SUPERPOSED}");

            // lenient: collapse the qubit first, then release it
            self.measure_position(position)
        };

        self.compact(position, outcome);

        self.positions[id] = Slot::Released;

        qubit.set_released();
    }

    fn release_all<const N: Size>(&mut self, register: Register<Self, N>) {
        for qubit in register {
            self.release(qubit);
        }
    }

    fn release_vec(&mut self, register: VecRegister<Self>) {
        for qubit in register {
            self.release(qubit);
        }
    }
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Take
    for StateVec<R, B, F, S, A>
{
}

// GATES

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Pauli
    for StateVec<R, B, F, S, A>
{
    fn x(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        self.pairs(position, core::mem::swap);
    }

    fn y(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        self.pairs(position, |zero, one| {
            let (a, b) = (*zero, *one);

            *zero = b.times_minus_i();
            *one = a.times_i();
        });
    }

    fn z(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        self.pairs(position, |_, one| *one = -*one);
    }
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> Clifford
    for StateVec<R, B, F, S, A>
{
    fn h(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        let factor = frac_1_sqrt_2::<F>();

        self.pairs(position, |zero, one| {
            let (a, b) = (*zero, *one);

            *zero = (a + b).scaled(factor);
            *one = (a - b).scaled(factor);
        });
    }

    fn s(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        self.pairs(position, |_, one| *one = one.times_i());
    }

    fn s_dagger(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        self.pairs(position, |_, one| *one = one.times_minus_i());
    }

    fn cx(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        let control = self.position(control);
        let target = self.position(target);

        self.controlled_pairs(control, target, core::mem::swap);
    }

    fn cz(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        let control = self.position(control);
        let target = self.position(target);

        self.controlled_pairs(control, target, |_, one| *one = -*one);
    }
}

impl<R: Random<F>, B: Brand, F: Float, S: Strictness, A: Allocator> CliffordT
    for StateVec<R, B, F, S, A>
{
    fn t(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        let half = frac_1_sqrt_2::<F>();

        self.phase(position, Complex::new(half, half));
    }

    fn t_dagger(&mut self, qubit: &mut Self::Qubit) {
        let position = self.position(qubit);

        let half = frac_1_sqrt_2::<F>();

        self.phase(position, Complex::new(half, -half));
    }
}
