use core::fmt;

use qstd_num::{float::Float, real::Real};

use crate::{
    arity::{Arity, Qubits},
    capabilities::{CapabilitySet, CliffordSet, CliffordTSet, PauliSet, RotationsSet},
};

pub(crate) mod sealed {
    pub trait Sealed {}
}

pub trait Gate: sealed::Sealed + fmt::Debug + Clone + Copy + PartialEq {
    type Capability: CapabilitySet;
    type Arity: Arity;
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
    /// Square root of iSWAP.
    SISwap in CliffordTSet where arity = 2,
}

/// `P` is in the [`RotationsSet`] (arity is `1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct P<F: Float> {
    phi: Real<F>,
}

impl<F: Float> P<F> {
    pub const fn new(phi: Real<F>) -> Self {
        Self { phi }
    }

    pub const fn phi(self) -> Real<F> {
        self.phi
    }

    pub const fn get(self) -> F {
        self.phi().get()
    }

    pub fn negated(self) -> Self {
        let phi = self.phi();

        Self::new(-phi)
    }
}

impl<F: Float> sealed::Sealed for P<F> {}

impl<F: Float> Gate for P<F> {
    type Capability = RotationsSet;
    type Arity = Qubits<1>;
}

/// `Ry` is in the [`RotationsSet`] (arity is `1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ry<F: Float> {
    theta: Real<F>,
}

impl<F: Float> sealed::Sealed for Ry<F> {}

impl<F: Float> Gate for Ry<F> {
    type Capability = RotationsSet;
    type Arity = Qubits<1>;
}

impl<F: Float> Ry<F> {
    pub const fn new(theta: Real<F>) -> Self {
        Self { theta }
    }

    pub const fn theta(self) -> Real<F> {
        self.theta
    }

    pub const fn get(self) -> F {
        self.theta().get()
    }

    pub fn negated(self) -> Self {
        let theta = self.theta();

        Self::new(-theta)
    }
}

/// `U` is in the [`RotationsSet`] (arity is `1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct U<F: Float> {
    theta: Real<F>,
    phi: Real<F>,
    lambda: Real<F>,
}

impl<F: Float> sealed::Sealed for U<F> {}

impl<F: Float> Gate for U<F> {
    type Capability = RotationsSet;
    type Arity = Qubits<1>;
}

impl<F: Float> U<F> {
    pub const fn new(theta: Real<F>, phi: Real<F>, lambda: Real<F>) -> Self {
        Self { theta, phi, lambda }
    }

    pub const fn theta(self) -> Real<F> {
        self.theta
    }

    pub const fn phi(self) -> Real<F> {
        self.phi
    }

    pub const fn lambda(self) -> Real<F> {
        self.lambda
    }

    pub const fn get_theta(self) -> F {
        self.theta().get()
    }

    pub const fn get_phi(self) -> F {
        self.phi().get()
    }

    pub const fn get_lambda(self) -> F {
        self.lambda().get()
    }

    pub const fn split(self) -> (Real<F>, Real<F>, Real<F>) {
        (self.theta(), self.phi(), self.lambda())
    }

    pub const fn get(self) -> (F, F, F) {
        let (theta, phi, lambda) = self.split();

        (theta.get(), phi.get(), lambda.get())
    }

    pub fn swapped_negated(self) -> Self {
        let (theta, phi, lambda) = self.split();

        Self::new(-theta, -lambda, -phi)
    }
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
                " is in the [`", stringify!($capability), "`]",
                " (arity is `", stringify!($arity), "`).",
            )]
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
