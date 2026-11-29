use std::marker::PhantomData;

use qstd_core::capabilities::CapabilitySet;
use qstd_num::float::{DefaultFloat, Float};

use crate::{id::Value, instructions::Block, kinds::Kind};

pub struct Circuit<C: CapabilitySet, K: Kind, F: Float = DefaultFloat> {
    body: Block<F>,
    qubits: Value,
    bits: Value,
    capability: PhantomData<C>,
    kind: PhantomData<K>,
}

pub type DefaultCircuit<C, K> = Circuit<C, K, DefaultFloat>;

impl<C: CapabilitySet, K: Kind, F: Float> Circuit<C, K, F> {
    pub const fn qubits(&self) -> Value {
        self.qubits
    }

    pub const fn bits(&self) -> Value {
        self.bits
    }
}
