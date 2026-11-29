use std::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

pub trait Kind: sealed::Sealed {
    const DYNAMIC: bool;
}

pub struct Unitary {
    private: PhantomData<()>,
}

pub struct Dynamic {
    private: PhantomData<()>,
}

impl sealed::Sealed for Unitary {}
impl sealed::Sealed for Dynamic {}

impl Kind for Unitary {
    const DYNAMIC: bool = false;
}

impl Kind for Dynamic {
    const DYNAMIC: bool = true;
}
