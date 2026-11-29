pub type Value = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QubitId {
    value: Value,
}

impl QubitId {
    pub const fn new(value: Value) -> Self {
        Self { value }
    }

    pub const fn get(self) -> Value {
        self.value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BitId {
    value: Value,
}

impl BitId {
    pub const fn new(value: Value) -> Self {
        Self { value }
    }

    pub const fn get(self) -> Value {
        self.value
    }
}
