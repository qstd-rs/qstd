use crate::{
    arity::Arity,
    capabilities::{CapabilitySet, CliffordSet, CliffordTSet, PauliSet},
};

mod sealed {
    pub trait Sealed {}
}

pub trait Gate: sealed::Sealed {
    type Capability: CapabilitySet;
    type Arity: Arity;
}

pub trait Control<const K: usize>: Gate {
    type Resulting: CapabilitySet;
}

gates! {
    /// Pauli X (NOT) gate.
    X in PauliSet where arity = 1,
    /// Pauli Y gate.
    Y in PauliSet where arity = 1,
    /// Pauli Z gate.
    Z in PauliSet where arity = 1,
    /// Hadamard gate H.
    H in CliffordSet where arity = 1,
    /// Phase gate S.
    S in CliffordSet where arity = 1,
    /// Square root of X.
    SX in CliffordSet where arity = 1,
    /// SWAP gate.
    Swap in CliffordSet where arity = 2,
    /// iSWAP gate.
    ISwap in CliffordSet where arity = 2,
    /// T gate.
    T in CliffordTSet where arity = 1,
}

pub trait Adjoin: Gate {
    type Adjoint: Gate<Capability = Self::Capability, Arity = Self::Arity>;

    fn adjoint(self) -> Self::Adjoint;
}

macro_rules! gates {
    (
        $(
            $(#[$meta: meta])*
            $name: ident in $capability: ident
            where arity = $arity: literal
        ),+
        $(,)?
    ) => {
        $(
            $(#[$meta])*
            #[doc = ""] // insert new line
            #[doc = concat!(
                "`", stringify!($name), "`",
                " is in [`", stringify!($capability), "`]",
                " (arity is `", stringify!($arity), "`).",
            )]
            #[doc = ""] // same here
            #[doc = "[`Capability`]: Gate::Capability"]
            #[doc = ""] // and here
            #[doc = "[`Arity`]: Gate::Arity"]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
            pub struct $name;

            impl $crate::gates::sealed::Sealed for $name {}

            impl $crate::gates::Gate for $name {
                type Capability = $capability;
                type Arity = $crate::arity::Qubits<$arity>;
            }
        )*
    };
}

use gates;
