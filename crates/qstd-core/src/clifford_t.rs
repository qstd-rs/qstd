use crate::{clifford::Clifford, decomposition};

pub trait CliffordT: Clifford {
    fn t(&mut self, qubit: &mut Self::Qubit);
    fn t_dagger(&mut self, qubit: &mut Self::Qubit);

    fn ch(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::ch(self, control, target);
    }

    fn cs(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cs(self, control, target);
    }

    fn cs_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cs_dagger(self, control, target);
    }

    #[doc(alias = "fredkin")]
    fn cswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::cswap(self, c, a, b);
    }

    #[doc(alias = "toffoli")]
    fn ccx(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit, t: &mut Self::Qubit) {
        decomposition::ccx(self, a, b, t);
    }
}
