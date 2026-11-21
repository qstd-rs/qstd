mod import {
    pub use core::marker::PhantomData;
}

mod sealed {
    pub trait Sealed {}
}

pub trait CapabilitySet: sealed::Sealed {}
pub trait Includes<S: CapabilitySet>: CapabilitySet {}

capability_sets!(RotationsSet => CliffordTSet => CliffordSet => PauliSet);

macro_rules! capability_set {
    ($name: ident) => {
        pub struct $name {
            private: $crate::capabilities::import::PhantomData<()>,
        }

        impl $crate::capabilities::sealed::Sealed for $name {}

        impl $crate::capabilities::CapabilitySet for $name {}

        impl $crate::capabilities::Includes<$name> for $name {}
    };
}

use capability_set;

macro_rules! capability_sets {
    () => {};

    ($head: ident $(=> $tail: ident)*) => {
        $crate::capabilities::capability_set!($head);

        $(
            impl $crate::capabilities::Includes<$tail> for $head {}
        )*

        $crate::capabilities::capability_sets!($($tail)=>*);
    };
}

use capability_sets;
