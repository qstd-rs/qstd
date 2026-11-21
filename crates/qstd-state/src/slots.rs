use std::fmt;

use qstd_index::non_max::NonMaxIndex;

pub const RELEASED: char = '?';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot<T> {
    Active(T),
    Released,
}

impl<T: fmt::Display> fmt::Display for Slot<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active(value) => value.fmt(formatter),
            Self::Released => write!(formatter, "{RELEASED}"),
        }
    }
}

impl<T> Slot<T> {
    pub const fn is_active(&self) -> bool {
        matches!(self, Self::Active(_))
    }

    pub const fn is_released(&self) -> bool {
        matches!(self, Self::Released)
    }

    pub const fn option(&self) -> Option<&T> {
        match self {
            Self::Active(reference) => Some(reference),
            Self::Released => None,
        }
    }

    pub const fn option_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Active(mutable) => Some(mutable),
            Self::Released => None,
        }
    }

    pub fn get(self) -> Option<T> {
        match self {
            Self::Active(value) => Some(value),
            Self::Released => None,
        }
    }
}

pub type Position = Slot<NonMaxIndex>;
pub type Index = Slot<NonMaxIndex>;
