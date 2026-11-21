use crate::{
    aliases::Size,
    machine::{Measurements, Register},
    measure::Measure,
    release::Release,
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::machine::{VecMeasurements, VecRegister};

pub trait Take: Measure + Release {
    fn take(&mut self, mut qubit: Self::Qubit) -> Self::Bit {
        let bit = self.measure(&mut qubit);

        self.release(qubit);

        bit
    }

    fn take_into(&mut self, bit: &mut Self::Bit, mut qubit: Self::Qubit) {
        self.measure_into(bit, &mut qubit);

        self.release(qubit);
    }

    fn take_all<const N: Size>(
        &mut self,
        mut register: Register<Self, N>,
    ) -> Measurements<Self, N> {
        let measurements = self.measure_all(&mut register);

        self.release_all(register);

        measurements
    }

    fn take_all_into<const N: Size>(
        &mut self,
        measurements: &mut Measurements<Self, N>,
        mut register: Register<Self, N>,
    ) {
        self.measure_all_into(measurements, &mut register);

        self.release_all(register);
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn take_vec(&mut self, mut register: VecRegister<Self>) -> VecMeasurements<Self> {
        let measurements = self.measure_dyn(&mut register);

        self.release_vec(register);

        measurements
    }
}
