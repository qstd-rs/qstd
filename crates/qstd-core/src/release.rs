use crate::{
    aliases::Size,
    machine::{Machine, Register},
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::machine::VecRegister;

pub trait Release: Machine {
    fn release(&mut self, qubit: Self::Qubit);

    fn release_all<const N: Size>(&mut self, register: Register<Self, N>);

    #[cfg(any(feature = "std", feature = "alloc"))]
    fn release_vec(&mut self, register: VecRegister<Self>);
}
