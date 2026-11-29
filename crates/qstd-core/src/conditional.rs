use trait_aliases::trait_aliases;

use crate::{
    bits::Immediate,
    branches::{Branch, Branched},
    machine::{ImmediateMachine, Machine},
};

trait_aliases! {
    #[trait_alias(F)]
    pub trait IfBranch<C: Machine + ?Sized> = FnMut(&mut Branched<'_, C>);

    #[trait_alias(F)]
    pub trait WhileBranch<T: ?Sized, C: Machine + ?Sized> = FnMut(&mut T, &mut Branched<'_, C>);
}

pub trait Conditional: Machine {
    fn condition_on<F: IfBranch<Self>>(&mut self, bit: Self::Bit, branch: F);

    fn repeat_while<F: WhileBranch<Self::Bit, Self>>(&mut self, bit: &mut Self::Bit, branch: F);
}

impl<M: ImmediateMachine + ?Sized> Conditional for M {
    fn condition_on<F: IfBranch<Self>>(&mut self, bit: Self::Bit, mut branch: F) {
        let mut branched = self.branch();

        if bit.get() {
            branch(&mut branched);
        }
    }

    fn repeat_while<F: WhileBranch<Self::Bit, Self>>(
        &mut self,
        bit: &mut Self::Bit,
        mut branch: F,
    ) {
        let mut branched = self.branch();

        while bit.get() {
            branch(bit, &mut branched);
        }
    }
}
