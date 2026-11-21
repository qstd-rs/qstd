use crate::{
    capabilities::{CapabilitySet, CliffordSet, CliffordTSet, PauliSet, RotationsSet},
    clifford::Clifford,
    clifford_t::CliffordT,
    machine::Machine,
    pauli::Pauli,
    rotations::Rotations,
};

mod sealed {
    pub trait Sealed {}
}

pub trait Supports<C: CapabilitySet>: sealed::Sealed {}

impl<Q: Machine> sealed::Sealed for Q {}

impl<Q: Pauli> Supports<PauliSet> for Q {}
impl<Q: Clifford> Supports<CliffordSet> for Q {}
impl<Q: CliffordT> Supports<CliffordTSet> for Q {}
impl<Q: Rotations> Supports<RotationsSet> for Q {}
