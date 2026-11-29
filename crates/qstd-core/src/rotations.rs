use qstd_num::{float::Float, real::Real};

use crate::{clifford_t::CliffordT, decomposition, machine::Machine};

pub trait Angles: Machine {
    type Float: Float;
}

pub type Angle<A> = Real<<A as Angles>::Float>;

pub trait Rotations: CliffordT + Angles {
    #[doc(alias = "phase")]
    fn p(&mut self, phi: Angle<Self>, qubit: &mut Self::Qubit);

    #[doc(alias = "rotate_y")]
    fn r_y(&mut self, theta: Angle<Self>, qubit: &mut Self::Qubit);

    #[doc(alias = "rotate")]
    fn u(
        &mut self,
        theta: Angle<Self>,
        phi: Angle<Self>,
        lambda: Angle<Self>,
        qubit: &mut Self::Qubit,
    ) {
        decomposition::u(self, theta, phi, lambda, qubit);
    }

    #[doc(alias = "controlled_phase")]
    fn cp(&mut self, phi: Angle<Self>, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cp(self, phi, control, target);
    }

    #[doc(alias = "controlled_rotate_y")]
    fn cr_y(&mut self, theta: Angle<Self>, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cr_y(self, theta, control, target);
    }

    #[doc(alias = "controlled_t")]
    fn ct(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::ct(self, control, target);
    }

    #[doc(alias = "controlled_t_dagger")]
    fn ct_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::ct_dagger(self, control, target);
    }

    #[doc(alias = "controlled_sqrt_iswap")]
    fn csiswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::csiswap(self, c, a, b);
    }

    #[doc(alias = "controlled_sqrt_iswap_dagger")]
    fn csiswap_dagger(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::csiswap_dagger(self, c, a, b);
    }
}
