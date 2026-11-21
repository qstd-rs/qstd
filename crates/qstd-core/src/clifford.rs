use crate::{decomposition, pauli::Pauli};

pub trait Clifford: Pauli {
    fn h(&mut self, qubit: &mut Self::Qubit);

    fn s(&mut self, qubit: &mut Self::Qubit);
    fn s_dagger(&mut self, qubit: &mut Self::Qubit);

    #[doc(alias = "cnot")]
    fn cx(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit);

    fn sx(&mut self, qubit: &mut Self::Qubit) {
        decomposition::sx(self, qubit);
    }

    fn sx_dagger(&mut self, qubit: &mut Self::Qubit) {
        decomposition::sx_dagger(self, qubit);
    }

    fn cy(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cy(self, control, target);
    }

    fn cz(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cz(self, control, target);
    }

    fn swap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::swap(self, a, b);
    }
}
