use core::marker::PhantomData;

use crate::aliases::{MutRefArray, Size};

mod sealed {
    pub trait Sealed {}
}

pub struct Qubits<const N: Size> {
    private: PhantomData<()>,
}

pub trait Arity: sealed::Sealed {
    type Inputs<'q, Q: 'q>;
}

impl<const N: Size> sealed::Sealed for Qubits<N> {}

impl<const N: Size> Arity for Qubits<N> {
    type Inputs<'q, Q: 'q> = MutRefArray<'q, Q, N>;
}

pub struct Split<C: Arity, T: Arity> {
    control: PhantomData<C>,
    target: PhantomData<T>,
}

impl<C: Arity, T: Arity> sealed::Sealed for Split<C, T> {}

impl<C: Arity, T: Arity> Arity for Split<C, T> {
    type Inputs<'q, Q: 'q> = (C::Inputs<'q, Q>, T::Inputs<'q, Q>);
}
