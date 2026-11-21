use trait_aliases::trait_aliases;

use crate::{allocate::Allocate, measure::Measure, release::Release, take::Take};

trait_aliases! {
    #[trait_alias(
        Q,
        doc = "Implemented for all types that implement lifecycle operations: ",
        doc = "[`Allocate`], [`Measure`], [`Release`] and [`Take`]."
    )]
    pub trait Quantum = Allocate + Measure + Release + Take;
}
