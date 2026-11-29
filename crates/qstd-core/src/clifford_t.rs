use crate::{clifford::Clifford, decomposition};

pub trait CliffordT: Clifford {
    fn t(&mut self, qubit: &mut Self::Qubit);
    fn t_dagger(&mut self, qubit: &mut Self::Qubit);

    #[doc(alias = "controlled_h")]
    fn ch(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::ch(self, control, target);
    }

    #[doc(alias = "controlled_s")]
    fn cs(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cs(self, control, target);
    }

    #[doc(alias = "controlled_s_dagger")]
    fn cs_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::cs_dagger(self, control, target);
    }

    #[doc(alias = "controlled_sqrt_x")]
    fn csx(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::csx(self, control, target);
    }

    #[doc(alias = "controlled_sqrt_x_dagger")]
    fn csx_dagger(&mut self, control: &mut Self::Qubit, target: &mut Self::Qubit) {
        decomposition::csx_dagger(self, control, target);
    }

    #[doc(alias = "fredkin", alias = "controlled_swap")]
    fn cswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::cswap(self, c, a, b);
    }

    #[doc(alias = "toffoli")]
    fn ccx(&mut self, c: &mut Self::Qubit, d: &mut Self::Qubit, t: &mut Self::Qubit) {
        decomposition::ccx(self, c, d, t);
    }

    #[doc(alias = "controlled_iswap")]
    fn ciswap(&mut self, c: &mut Self::Qubit, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::ciswap(self, c, a, b);
    }

    #[doc(alias = "sqrt_iswap")]
    fn siswap(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::siswap(self, a, b);
    }

    #[doc(alias = "sqrt_iswap_dagger")]
    fn siswap_dagger(&mut self, a: &mut Self::Qubit, b: &mut Self::Qubit) {
        decomposition::siswap_dagger(self, a, b);
    }
}
