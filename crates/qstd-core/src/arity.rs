use core::marker::PhantomData;

use crate::aliases::{Array, Size};

mod sealed {
    pub trait Sealed {}
}

pub struct Qubits<const N: Size> {
    private: PhantomData<()>,
}

pub trait Arity: sealed::Sealed {
    type Array<Q>;
}

impl<const N: Size> sealed::Sealed for Qubits<N> {}

impl<const N: Size> Arity for Qubits<N> {
    type Array<Q> = Array<Q, N>;
}

pub struct Split<C: Arity, T: Arity> {
    control: PhantomData<C>,
    target: PhantomData<T>,
}

impl<C: Arity, T: Arity> sealed::Sealed for Split<C, T> {}

impl<C: Arity, T: Arity> Arity for Split<C, T> {
    type Array<Q> = (C::Array<Q>, T::Array<Q>);
}

pub type Inputs<'q, A, Q> = <A as Arity>::Array<&'q mut Q>;
