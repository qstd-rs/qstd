use std::{fmt, mem::replace, thread::panicking};

use qstd_brand::brands::{Brand, Branded, DefaultBrand};

use crate::slots::Index;

pub const QUBIT: &str = "Qubit";
pub const Q: char = 'q';

#[must_use = "dropped qubits stay allocated (and possibly entangled)"]
pub struct Qubit<B: Brand = DefaultBrand> {
    index: Index,
    brand: B,
}

impl<B: Brand> fmt::Debug for Qubit<B> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple(QUBIT)
            .field(self.index_ref())
            .finish()
    }
}

impl<B: Brand> fmt::Display for Qubit<B> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{Q}{index}", index = self.index())
    }
}

impl<B: Brand> Drop for Qubit<B> {
    fn drop(&mut self) {
        assert!(
            panicking() || self.is_released(),
            "implicitly dropped qubit {self}"
        )
    }
}

impl<B: Brand> Branded for Qubit<B> {
    type Brand = B;

    fn brand(&self) -> B {
        self.brand
    }
}

impl<B: Brand> Qubit<B> {
    pub const unsafe fn new(index: Index, brand: B) -> Self {
        Self { index, brand }
    }

    pub const fn is_active(&self) -> bool {
        self.index().is_active()
    }

    pub const fn is_released(&self) -> bool {
        self.index().is_released()
    }

    pub const fn index_ref(&self) -> &Index {
        &self.index
    }

    pub const fn index(&self) -> Index {
        self.index
    }

    pub(crate) const fn index_mut(&mut self) -> &mut Index {
        &mut self.index
    }

    pub(crate) const fn set_released(&mut self) -> Index {
        replace(self.index_mut(), Index::Released)
    }
}
