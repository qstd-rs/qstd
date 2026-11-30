use core::error::Error;

#[cfg(all(feature = "rand", feature = "unsafe-assert"))]
use core::hint::assert_unchecked;

#[cfg(feature = "rand")]
use rand::{Rng, RngExt, SeedableRng, rngs::ChaCha8Rng};

#[cfg(all(feature = "rand", feature = "entropy"))]
use rand::rngs::{SysError, SysRng as EntropySource};

use trait_aliases::trait_aliases;

#[cfg(all(feature = "rand", feature = "unsafe-assert"))]
use crate::consts::{one, zero};

use crate::{
    float::{DefaultFloat, Float},
    probability::{Open, Probability},
};

#[cfg(all(feature = "rand", feature = "entropy"))]
pub type EntropyError = SysError;

pub type SimpleSeed = u64;

trait_aliases! {
    #[trait_alias(S)]
    pub trait Seed = Clone + Default + AsRef<[u8]> + AsMut<[u8]>;
}

pub type SeedOf<S> = <S as Seeded>::Seed;

pub trait Seeded: Sized {
    type Seed: Seed;

    fn seeded(seed: Self::Seed) -> Self;

    fn simple_seeded(simple: SimpleSeed) -> Self;
}

pub const ENTROPY: &str = "failed to initialize from entropy";

pub trait Entropy: Seeded {
    type Error: Error;

    fn try_new() -> Result<Self, Self::Error>;

    fn new() -> Self {
        Self::try_new().expect(ENTROPY)
    }
}

pub trait Sample<F: Float = DefaultFloat> {
    fn sample_open(&mut self, open: Open<F>) -> bool;

    fn sample(&mut self, probability: Probability<F>) -> bool {
        match probability.open() {
            Ok(open) => self.sample_open(open),
            Err(bound) => bound.sample(),
        }
    }
}

trait_aliases! {
    #[trait_alias(R)]
    pub trait Random<F: Float = DefaultFloat> = Seeded + Sample<F>;

    #[trait_alias(R)]
    pub trait EntropyRandom<F: Float = DefaultFloat> = Entropy + Random<F>;
}

#[cfg(feature = "rand")]
impl<R: SeedableRng> Seeded for R {
    type Seed = R::Seed;

    fn seeded(seed: Self::Seed) -> Self {
        Self::from_seed(seed)
    }

    fn simple_seeded(simple: SimpleSeed) -> Self {
        Self::seed_from_u64(simple)
    }
}

#[cfg(all(feature = "rand", feature = "entropy"))]
impl<R: SeedableRng> Entropy for R {
    type Error = EntropyError;

    fn try_new() -> Result<Self, Self::Error> {
        Self::try_from_rng(&mut EntropySource)
    }
}

#[cfg(feature = "rand")]
impl<R: Rng + ?Sized, F: Float> Sample<F> for R {
    fn sample_open(&mut self, open: Open<F>) -> bool {
        let p = open.get().extract();

        #[cfg(feature = "unsafe-assert")]
        unsafe {
            assert_unchecked(p > zero() && p < one());
        }

        self.random_bool(p)
    }
}

#[cfg(feature = "rand")]
pub type DefaultRandom = ChaCha8Rng;

#[cfg(feature = "rand")]
#[allow(unused)] // asserts
const fn assert_default() {
    const fn assert_random<R: Random>() {}

    assert_random::<DefaultRandom>();

    #[cfg(feature = "entropy")]
    const fn assert_entropy<E: Entropy>() {}

    #[cfg(feature = "entropy")]
    assert_entropy::<DefaultRandom>();
}
