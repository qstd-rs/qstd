use core::fmt;

use crate::aliases::{Index, NonZeroIndex};

pub const MASK: Index = Index::MAX;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct NonMaxIndex {
    inner: NonZeroIndex,
}

fn debug<T: fmt::Debug>(value: T, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    value.fmt(formatter)
}

fn display<T: fmt::Display>(value: T, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    value.fmt(formatter)
}

impl fmt::Debug for NonMaxIndex {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        debug(self.get(), formatter)
    }
}

impl fmt::Display for NonMaxIndex {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        display(self.get(), formatter)
    }
}

pub const fn xor(index: Index) -> Index {
    index ^ MASK
}

impl NonMaxIndex {
    pub const fn new(index: Index) -> Option<Self> {
        let xored = xor(index);

        let Some(inner) = NonZeroIndex::new(xored) else {
            return None;
        };

        let non_max = Self::with(inner);

        Some(non_max)
    }

    pub const fn with(inner: NonZeroIndex) -> Self {
        Self { inner }
    }

    pub const fn inner(self) -> NonZeroIndex {
        self.inner
    }

    pub const fn xored(self) -> Index {
        self.inner().get()
    }

    pub const fn get(self) -> Index {
        xor(self.xored())
    }
}
