use qstd_num::{float::Float, real::Real};

use crate::{clifford_t::CliffordT, decomposition};

pub trait Angles {
    type Float: Float;
}

pub type Angle<A> = Real<<A as Angles>::Float>;

pub trait Rotations: CliffordT + Angles {
    fn p(&mut self, phi: Angle<Self>, qubit: &mut Self::Qubit);

    fn ry(&mut self, theta: Angle<Self>, qubit: &mut Self::Qubit);

    fn u(
        &mut self,
        theta: Angle<Self>,
        phi: Angle<Self>,
        lambda: Angle<Self>,
        qubit: &mut Self::Qubit,
    ) {
        decomposition::u(self, theta, phi, lambda, qubit);
    }

    fn cp(&mut self, phi: Angle<Self>, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cp(self, phi, control, target);
    }

    fn cry(&mut self, theta: Angle<Self>, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cry(self, theta, control, target);
    }

    fn ct(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::ct(self, control, target);
    }

    fn ct_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::ct_dagger(self, control, target);
    }
}
