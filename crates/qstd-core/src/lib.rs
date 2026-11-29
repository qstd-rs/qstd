#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod adjoints;
pub mod aliases;
pub mod allocate;
pub mod arity;
pub mod arrays;
pub mod bits;
pub mod branches;
pub mod capabilities;
pub mod clifford;
pub mod clifford_t;
pub mod conditional;
pub mod controls;
pub mod decomposed;
pub mod decomposition;
pub mod direction;
pub mod gates;
pub mod machine;
pub mod macros;
pub mod measure;
pub mod pauli;
pub mod prelude;
pub mod quantum;
pub mod release;
pub mod rotations;
pub mod strictness;
pub mod support;
pub mod take;

#[cfg(any(feature = "std", feature = "alloc"))]
pub mod vec;
