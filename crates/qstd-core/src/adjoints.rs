use qstd_num::float::Float;
use trait_aliases::trait_aliases;

use crate::gates::{Gate, H, ISwap, P, Ry, S, SISwap, SX, Swap, T, U, X, Y, Z, sealed};

pub trait Adjoin: Gate {
    type Adjoint: Gate<Capability = Self::Capability, Arity = Self::Arity>;

    fn adjoint(self) -> Self::Adjoint;
}

trait_aliases! {
    pub trait WrapAdjoin = Sized + Adjoin<Adjoint = Adjoint<Self>>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Adjoint<G: WrapAdjoin> {
    gate: G,
}

impl<G: WrapAdjoin> Adjoint<G> {
    pub const fn new(gate: G) -> Self {
        Self { gate }
    }

    pub const fn gate(&self) -> &G {
        &self.gate
    }

    pub const fn gate_mut(&mut self) -> &mut G {
        &mut self.gate
    }

    pub fn get(self) -> G {
        self.gate
    }
}

impl<G: WrapAdjoin> sealed::Sealed for Adjoint<G> {}

impl<G: WrapAdjoin> Gate for Adjoint<G> {
    type Capability = G::Capability;
    type Arity = G::Arity;
}

// INVOLUTION

impl<G: WrapAdjoin> Adjoin for Adjoint<G> {
    type Adjoint = G;

    fn adjoint(self) -> Self::Adjoint {
        self.get()
    }
}

// SELF-ADJOINT

impl Adjoin for X {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self
    }
}

impl Adjoin for Y {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self
    }
}

impl Adjoin for Z {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self
    }
}

impl Adjoin for H {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self
    }
}

impl Adjoin for Swap {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self
    }
}

// ADJOINTS

impl Adjoin for S {
    type Adjoint = Adjoint<Self>;

    fn adjoint(self) -> Self::Adjoint {
        Adjoint::new(self)
    }
}

pub type SDagger = Adjoint<S>;

impl Adjoin for SX {
    type Adjoint = Adjoint<Self>;

    fn adjoint(self) -> Self::Adjoint {
        Adjoint::new(self)
    }
}

pub type SXDagger = Adjoint<SX>;

impl Adjoin for T {
    type Adjoint = Adjoint<Self>;

    fn adjoint(self) -> Self::Adjoint {
        Adjoint::new(self)
    }
}

pub type TDagger = Adjoint<T>;

impl Adjoin for ISwap {
    type Adjoint = Adjoint<Self>;

    fn adjoint(self) -> Self::Adjoint {
        Adjoint::new(self)
    }
}

pub type ISwapDagger = Adjoint<ISwap>;

impl Adjoin for SISwap {
    type Adjoint = Adjoint<Self>;

    fn adjoint(self) -> Self::Adjoint {
        Adjoint::new(self)
    }
}

pub type SISwapDagger = Adjoint<SISwap>;

// NEGATE-ADJOINTS

impl<F: Float> Adjoin for P<F> {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self.negated()
    }
}

impl<F: Float> Adjoin for Ry<F> {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self.negated()
    }
}

impl<F: Float> Adjoin for U<F> {
    type Adjoint = Self;

    fn adjoint(self) -> Self::Adjoint {
        self.swapped_negated()
    }
}
