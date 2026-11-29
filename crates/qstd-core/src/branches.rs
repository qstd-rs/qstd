use crate::{
    aliases::Size,
    clifford::Clifford,
    clifford_t::CliffordT,
    conditional::{Conditional, IfBranch, WhileBranch},
    machine::{Machine, Measurements, Register},
    measure::Measure,
    pauli::Pauli,
    rotations::{Angle, Angles, Rotations},
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::machine::{DynRegister, VecMeasurements};

pub trait Branch: Machine {
    fn branch(&mut self) -> Branched<'_, Self> {
        Branched::new(self)
    }
}

impl<C: Machine + ?Sized> Branch for C {}

pub struct Branched<'b, C: Machine + ?Sized> {
    conditional: &'b mut C,
}

impl<'b, C: Machine + ?Sized> Branched<'b, C> {
    pub const fn new(conditional: &'b mut C) -> Self {
        Self { conditional }
    }

    pub const fn get(self) -> &'b mut C {
        self.conditional
    }
}

impl<C: Machine + ?Sized> Branched<'_, C> {
    pub const fn conditional(&self) -> &C {
        self.conditional
    }

    // XXX: do not expose to public!
    const fn conditional_mut(&mut self) -> &mut C {
        self.conditional
    }
}

impl<C: Machine + ?Sized> Machine for Branched<'_, C> {
    type Qubit = C::Qubit;

    type Bit = C::Bit;
}

// NOTE: inherent methods instead of `Conditional` reduces type depth
// therefore, do not implement the trait and use methods directly instead
impl<C: Conditional + ?Sized> Branched<'_, C> {
    pub fn condition_on<F: IfBranch<C>>(&mut self, bit: C::Bit, branch: F) {
        self.conditional_mut().condition_on(bit, branch);
    }

    pub fn repeat_while<F: WhileBranch<C::Bit, C>>(&mut self, bit: &mut C::Bit, branch: F) {
        self.conditional_mut().repeat_while(bit, branch);
    }
}

// NOTE: do not implement `Allocate`, `Release` or `Take` for `Branched`, ever!
// qubits must not be created of destroyed inside conditional branches,
// so that the set of live qubits is the same on every execution path,
// and `Measure` is fine and even needed for instance in `while` loops... :)
impl<C: Measure + ?Sized> Measure for Branched<'_, C> {
    fn measure(&mut self, qubit: &mut Self::Qubit) -> Self::Bit {
        self.conditional_mut().measure(qubit)
    }

    fn measure_into(&mut self, bit: &mut Self::Bit, qubit: &mut Self::Qubit) {
        self.conditional_mut().measure_into(bit, qubit);
    }

    fn measure_all<const N: Size>(
        &mut self,
        register: &mut Register<Self, N>,
    ) -> Measurements<Self, N> {
        self.conditional_mut().measure_all(register)
    }

    fn measure_all_into<const N: Size>(
        &mut self,
        measurements: &mut Measurements<Self, N>,
        register: &mut Register<Self, N>,
    ) {
        self.conditional_mut()
            .measure_all_into(measurements, register);
    }

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn measure_dyn(&mut self, register: &mut DynRegister<Self>) -> VecMeasurements<Self> {
        self.conditional_mut().measure_dyn(register)
    }
}

// delegate `Pauli`

impl<C: Pauli + ?Sized> Pauli for Branched<'_, C> {
    fn x(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().x(qubit);
    }

    fn y(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().y(qubit);
    }

    fn z(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().z(qubit);
    }
}

// delegate `Clifford`

impl<C: Clifford + ?Sized> Clifford for Branched<'_, C> {
    fn h(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().h(qubit);
    }

    fn s(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().s(qubit);
    }

    fn s_dagger(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().s_dagger(qubit);
    }

    fn cx(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cx(control, target);
    }

    fn sx(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().sx(qubit);
    }

    fn sx_dagger(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().sx_dagger(qubit);
    }

    fn cy(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cy(control, target);
    }

    fn cz(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cz(control, target);
    }

    fn swap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().swap(a, b);
    }

    fn iswap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().iswap(a, b);
    }
}

// delegate `CliffordT`

impl<C: CliffordT + ?Sized> CliffordT for Branched<'_, C> {
    fn t(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().t(qubit);
    }

    fn t_dagger(&mut self, qubit: &mut Self::Qubit) {
        self.conditional_mut().t_dagger(qubit);
    }

    fn ch(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().ch(control, target);
    }

    fn cs(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cs(control, target);
    }

    fn cs_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cs_dagger(control, target);
    }

    fn cswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().cswap(c, a, b);
    }

    fn ccx(&mut self, c: &mut Self::Qubit, d: &mut Self::Qubit, t: &mut Self::Qubit) {
        self.conditional_mut().ccx(c, d, t);
    }

    fn ciswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().ciswap(c, a, b);
    }

    fn siswap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().siswap(a, b);
    }

    fn siswap_dagger(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().siswap_dagger(a, b);
    }
}

// delegate `Angles`

impl<C: Angles + ?Sized> Angles for Branched<'_, C> {
    type Float = C::Float;
}

// delegate `Rotations`

impl<C: Rotations + ?Sized> Rotations for Branched<'_, C> {
    fn p(&mut self, phi: Angle<Self>, qubit: &mut Self::Qubit) {
        self.conditional_mut().p(phi, qubit);
    }

    fn r_y(&mut self, theta: Angle<Self>, qubit: &mut Self::Qubit) {
        self.conditional_mut().r_y(theta, qubit);
    }

    fn u(
        &mut self,
        theta: Angle<Self>,
        phi: Angle<Self>,
        lambda: Angle<Self>,
        qubit: &mut Self::Qubit,
    ) {
        self.conditional_mut().u(theta, phi, lambda, qubit);
    }

    fn cp(&mut self, phi: Angle<Self>, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cp(phi, control, target);
    }

    fn cr_y(&mut self, theta: Angle<Self>, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().cr_y(theta, control, target);
    }

    fn ct(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().ct(control, target);
    }

    fn ct_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        self.conditional_mut().ct_dagger(control, target);
    }

    fn csiswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().csiswap(c, a, b);
    }

    fn csiswap_dagger(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        self.conditional_mut().csiswap_dagger(c, a, b);
    }
}
