use qstd_num::float::Float;

use crate::{
    gates::GateKind,
    id::{BitId, QubitId},
};

pub struct Apply<F: Float> {
    gate: GateKind<F>,
    controls: Vec<QubitId>,
    targets: Vec<QubitId>,
}

impl<F: Float> Apply<F> {
    pub const fn new(gate: GateKind<F>, controls: Vec<QubitId>, targets: Vec<QubitId>) -> Self {
        Self {
            gate,
            controls,
            targets,
        }
    }
}

pub struct Allocate {
    qubit: QubitId,
}

impl Allocate {
    pub const fn new(qubit: QubitId) -> Self {
        Self { qubit }
    }

    pub const fn qubit(self) -> QubitId {
        self.qubit
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Measure {
    qubit: QubitId,
    bit: BitId,
}

impl Measure {
    pub const fn new(qubit: QubitId, bit: BitId) -> Self {
        Self { qubit, bit }
    }

    pub const fn qubit(self) -> QubitId {
        self.qubit
    }

    pub const fn bit(self) -> BitId {
        self.bit
    }

    pub const fn get(self) -> (QubitId, BitId) {
        (self.qubit(), self.bit())
    }
}

pub struct Release {
    qubit: QubitId,
}

impl Release {
    pub const fn new(qubit: QubitId) -> Self {
        Self { qubit }
    }

    pub const fn qubit(self) -> QubitId {
        self.qubit
    }
}

pub struct Bit {
    id: BitId,
}

impl Bit {
    pub const fn new(id: BitId) -> Self {
        Self { id }
    }

    pub const fn id(self) -> BitId {
        self.id
    }
}

pub type Indirect = Box<Condition>;

pub enum Condition {
    Bit(Bit),
    Not(Indirect),
    And(Indirect, Indirect),
    Or(Indirect, Indirect),
}

pub struct If<F: Float> {
    condition: Condition,
    block: Block<F>,
}

impl<F: Float> If<F> {
    pub const fn new(condition: Condition, block: Block<F>) -> Self {
        Self { condition, block }
    }
}

pub struct While<F: Float> {
    condition: Condition,
    block: Block<F>,
}

impl<F: Float> While<F> {
    pub const fn new(condition: Condition, block: Block<F>) -> Self {
        Self { condition, block }
    }
}

#[non_exhaustive]
pub enum Instruction<F: Float> {
    Apply(Apply<F>),
    Allocate(Allocate),
    Measure(Measure),
    Release(Release),
    If(If<F>),
    While(While<F>),
}

pub struct Block<F: Float> {
    instructions: Vec<Instruction<F>>,
}
