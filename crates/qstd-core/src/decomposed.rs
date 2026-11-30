use core::ptr;

use crate::{
    aliases::Size,
    allocate::Allocate,
    clifford::Clifford,
    clifford_t::CliffordT,
    machine::{Machine, Measurements, Register},
    measure::Measure,
    pauli::Pauli,
    release::Release,
    rotations::{Angle, Angles, Rotations},
    take::Take,
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::machine::{DynRegister, VecMeasurements, VecRegister};

#[derive(Debug)]
#[repr(transparent)]
pub struct Decomposed<Q: ?Sized> {
    machine: Q,
}

impl<Q: ?Sized> Decomposed<Q> {
    pub const fn from_ref(machine: &Q) -> &Self {
        let pointer = ptr::from_ref(machine) as *const Self;

        unsafe { pointer.as_ref_unchecked() }
    }

    pub const fn from_mut(machine: &mut Q) -> &mut Self {
        let pointer = ptr::from_mut(machine) as *mut Self;

        unsafe { pointer.as_mut_unchecked() }
    }

    pub const fn machine(&self) -> &Q {
        &self.machine
    }

    // XXX: do not expose to public!
    const fn machine_mut(&mut self) -> &mut Q {
        &mut self.machine
    }
}

impl<Q: Machine + ?Sized> Machine for Decomposed<Q> {
    type Qubit = Q::Qubit;

    type Bit = Q::Bit;
}

impl<Q: Allocate + ?Sized> Allocate for Decomposed<Q> {
    fn qubit(&mut self) -> Self::Qubit {
        self.machine_mut().qubit()
    }

    fn register<const N: Size>(&mut self) -> Register<Self, N> {
        self.machine_mut().register()
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn vec_register(&mut self, size: Size) -> VecRegister<Self> {
        self.machine_mut().vec_register(size)
    }
}

impl<Q: Measure + ?Sized> Measure for Decomposed<Q> {
    fn measure(&mut self, qubit: &mut Self::Qubit) -> Self::Bit {
        self.machine_mut().measure(qubit)
    }

    fn measure_into(&mut self, bit: &mut Self::Bit, qubit: &mut Self::Qubit) {
        self.machine_mut().measure_into(bit, qubit);
    }

    fn measure_all<const N: Size>(
        &mut self,
        register: &mut Register<Self, N>,
    ) -> Measurements<Self, N> {
        self.machine_mut().measure_all(register)
    }

    fn measure_all_into<const N: Size>(
        &mut self,
        measurements: &mut Measurements<Self, N>,
        register: &mut Register<Self, N>,
    ) {
        self.machine_mut().measure_all_into(measurements, register);
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn measure_dyn(&mut self, register: &mut DynRegister<Self>) -> VecMeasurements<Self> {
        self.machine_mut().measure_dyn(register)
    }
}

impl<Q: Release + ?Sized> Release for Decomposed<Q> {
    fn release(&mut self, qubit: Self::Qubit) {
        self.machine_mut().release(qubit);
    }

    fn release_all<const N: Size>(&mut self, register: Register<Self, N>) {
        self.machine_mut().release_all(register);
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn release_vec(&mut self, register: VecRegister<Self>) {
        self.machine_mut().release_vec(register);
    }
}

impl<Q: Take + ?Sized> Take for Decomposed<Q> {
    fn take(&mut self, qubit: Self::Qubit) -> Self::Bit {
        self.machine_mut().take(qubit)
    }

    fn take_into(&mut self, bit: &mut Self::Bit, qubit: Self::Qubit) {
        self.machine_mut().take_into(bit, qubit);
    }

    fn take_all<const N: Size>(&mut self, register: Register<Self, N>) -> Measurements<Self, N> {
        self.machine_mut().take_all(register)
    }

    fn take_all_into<const N: Size>(
        &mut self,
        measurements: &mut Measurements<Self, N>,
        register: Register<Self, N>,
    ) {
        self.machine_mut().take_all_into(measurements, register);
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn take_vec(&mut self, register: VecRegister<Self>) -> VecMeasurements<Self> {
        self.machine_mut().take_vec(register)
    }
}

impl<Q: Pauli + ?Sized> Pauli for Decomposed<Q> {
    fn x(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().x(qubit);
    }

    fn y(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().y(qubit);
    }

    fn z(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().z(qubit);
    }
}

impl<Q: Clifford + ?Sized> Clifford for Decomposed<Q> {
    fn h(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().h(qubit);
    }

    fn s(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().s(qubit);
    }

    fn s_dagger(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().s_dagger(qubit);
    }

    fn cx(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.machine_mut().cx(control, target);
    }
}

impl<Q: CliffordT + ?Sized> CliffordT for Decomposed<Q> {
    fn t(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().t(qubit);
    }

    fn t_dagger(&mut self, qubit: &mut Self::Qubit) {
        self.machine_mut().t_dagger(qubit);
    }
}

impl<Q: Angles + ?Sized> Angles for Decomposed<Q> {
    type Float = Q::Float;
}

impl<Q: Rotations + ?Sized> Rotations for Decomposed<Q> {
    fn p(&mut self, phi: Angle<Self>, qubit: &mut Self::Qubit) {
        self.machine_mut().p(phi, qubit);
    }

    fn r_y(&mut self, theta: Angle<Self>, qubit: &mut Self::Qubit) {
        self.machine_mut().r_y(theta, qubit);
    }
}

impl<Q: Default> Default for Decomposed<Q> {
    fn default() -> Self {
        Self::new(Q::default())
    }
}

impl<Q> Decomposed<Q> {
    pub const fn new(machine: Q) -> Self {
        Self { machine }
    }

    pub fn get(self) -> Q {
        self.machine
    }
}
