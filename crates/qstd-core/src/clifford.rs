use crate::{decomposition, pauli::Pauli};

pub trait Clifford: Pauli {
    fn h(&mut self, qubit: &mut Self::Qubit);

    fn s(&mut self, qubit: &mut Self::Qubit);
    fn s_dagger(&mut self, qubit: &mut Self::Qubit);

    #[doc(alias = "cnot")]
    fn cx(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit);

    #[doc(alias = "sqrt_x")]
    fn sx(&mut self, qubit: &mut Self::Qubit) {
        decomposition::sx(self, qubit);
    }

    #[doc(alias = "sqrt_x_dagger")]
    fn sx_dagger(&mut self, qubit: &mut Self::Qubit) {
        decomposition::sx_dagger(self, qubit);
    }

    #[doc(alias = "controlled_y")]
    fn cy(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cy(self, control, target);
    }

    #[doc(alias = "controlled_z")]
    fn cz(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cz(self, control, target);
    }

    fn swap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::swap(self, a, b);
    }

    fn iswap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::iswap(self, a, b);
    }
}
