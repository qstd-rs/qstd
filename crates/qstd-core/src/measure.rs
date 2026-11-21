use crate::{
    aliases::Size,
    arrays::ArrayMeasure,
    machine::{Machine, Measurements, Register},
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{
    machine::{DynRegister, VecMeasurements},
    vec::DynMeasure,
};

pub trait Measure: Machine {
    fn measure(&mut self, qubit: &mut Self::Qubit) -> Self::Bit;

    fn measure_into(&mut self, bit: &mut Self::Bit, qubit: &mut Self::Qubit) {
        *bit = self.measure(qubit);
    }

    fn measure_all<const N: Size>(
        &mut self,
        register: &mut Register<Self, N>,
    ) -> Measurements<Self, N> {
        register.measure_with(|qubit| self.measure(qubit))
    }

    fn measure_all_into<const N: Size>(
        &mut self,
        measurements: &mut Measurements<Self, N>,
        register: &mut Register<Self, N>,
    ) {
        *measurements = self.measure_all(register);
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn measure_dyn(&mut self, register: &mut DynRegister<Self>) -> VecMeasurements<Self> {
        register.measure_with(|qubit| self.measure(qubit))
    }
}
