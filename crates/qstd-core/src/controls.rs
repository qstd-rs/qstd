use qstd_num::float::Float;

use crate::{
    adjoints::{ISwapDagger, SDagger, SISwapDagger, SXDagger, TDagger},
    aliases::Size,
    arity::{Qubits, Split},
    capabilities::{CliffordSet, CliffordTSet, Includes, RotationsSet},
    gates::{Gate, H, ISwap, P, Ry, S, SISwap, SX, Swap, T, X, Y, Z, sealed},
};

pub trait Control<const K: Size>: Gate {
    type Resulting: Includes<Self::Capability>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Controlled<G: Control<K>, const K: Size> {
    gate: G,
}

impl<G: Control<K>, const K: Size> Controlled<G, K> {
    pub const fn new(gate: G) -> Self {
        Self { gate }
    }

    pub const fn get(self) -> G {
        self.gate
    }
}

impl<G: Control<K>, const K: Size> sealed::Sealed for Controlled<G, K> {}

impl<G: Control<K>, const K: Size> Gate for Controlled<G, K> {
    type Capability = G::Resulting;

    type Arity = Split<Qubits<K>, G::Arity>;
}

controls! {
    // pauli => clifford
    X: 1 in CliffordSet;
    Y: 1 in CliffordSet;
    Z: 1 in CliffordSet;
    // special: toffoli => clifford + t
    X: 2 in CliffordTSet;
    // clifford => clifford + t
    H: 1 in CliffordTSet;
    S: 1 in CliffordTSet;
    SDagger: 1 in CliffordTSet;
    SX: 1 in CliffordTSet;
    SXDagger: 1 in CliffordTSet;
    Swap: 1 in CliffordTSet;
    ISwap: 1 in CliffordTSet;
    ISwapDagger: 1 in CliffordTSet;
    // clifford + t => rotations
    T: 1 in RotationsSet;
    TDagger: 1 in RotationsSet;
    SISwap: 1 in RotationsSet;
    SISwapDagger: 1 in RotationsSet;
}

pub type CX = Controlled<X, 1>;
pub type CY = Controlled<Y, 1>;
pub type CZ = Controlled<Z, 1>;

pub type CCX = Controlled<X, 2>;

pub type CH = Controlled<H, 1>;
pub type CS = Controlled<S, 1>;
pub type CSDagger = Controlled<SDagger, 1>;
pub type CSX = Controlled<SX, 1>;
pub type CSXDagger = Controlled<SXDagger, 1>;
pub type CSwap = Controlled<Swap, 1>;
pub type CISwap = Controlled<ISwap, 1>;
pub type CISwapDagger = Controlled<ISwapDagger, 1>;

pub type CT = Controlled<T, 1>;
pub type CTDagger = Controlled<TDagger, 1>;
pub type CSISwap = Controlled<SISwap, 1>;
pub type CSISwapDagger = Controlled<SISwapDagger, 1>;

impl<F: Float> Control<1> for P<F> {
    type Resulting = RotationsSet;
}

impl<F: Float> Control<1> for Ry<F> {
    type Resulting = RotationsSet;
}

pub type CP<F> = Controlled<P<F>, 1>;
pub type CRy<F> = Controlled<Ry<F>, 1>;

macro_rules! controls {
    ($($gate: ty: $count: literal in $resulting: ty);+ $(;)?) => {
        $(
            impl $crate::controls::Control<$count> for $gate {
                type Resulting = $resulting;
            }
        )+
    };
}

use controls;
