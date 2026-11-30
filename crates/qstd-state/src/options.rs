use std::{
    alloc::{Allocator, Global},
    marker::PhantomData,
};

use qstd_brand::{
    brands::Brand,
    generative::{Guard, Id, with_guard},
    runtime::{RuntimeId, runtime_id},
};
use qstd_core::{
    aliases::Size,
    strictness::{DefaultStrictness, Lenient, Strict, Strictness},
};
use qstd_num::{
    float::{DefaultFloat, Float},
    random::{ENTROPY, EntropyRandom, Random, SimpleSeed},
};

#[cfg(feature = "rand")]
use qstd_num::random::{DefaultRandom, SeedOf};

use crate::vec::StateVec;

pub struct UnsetRandom;

pub struct StateOptions<
    R = UnsetRandom,
    F: Float = DefaultFloat,
    S: Strictness = DefaultStrictness,
    A: Allocator = Global,
> {
    random: R,
    strictness: S,
    allocator: A,
    capacity: Size,
    float: PhantomData<F>,
}

pub type InitialOptions = StateOptions<UnsetRandom, DefaultFloat, DefaultStrictness, Global>;

pub const INITIAL_CAPACITY: Size = 0;

impl InitialOptions {
    pub const fn initial() -> Self {
        Self {
            random: UnsetRandom,
            strictness: DefaultStrictness::new(),
            allocator: Global,
            capacity: INITIAL_CAPACITY,
            float: PhantomData,
        }
    }
}

#[cfg(feature = "rand")]
impl<R, F: Float, S: Strictness, A: Allocator> StateOptions<R, F, S, A> {
    #[cfg(feature = "entropy")]
    pub fn default_entropy(self) -> StateOptions<DefaultRandom, F, S, A> {
        self.entropy()
    }

    pub fn default_seeded(
        self,
        seed: SeedOf<DefaultRandom>,
    ) -> StateOptions<DefaultRandom, F, S, A> {
        self.seeded(seed)
    }

    pub fn default_simple_seeded(self, simple: SimpleSeed) -> StateOptions<DefaultRandom, F, S, A> {
        self.simple_seeded(simple)
    }
}

impl<R, F: Float, S: Strictness, A: Allocator> StateOptions<R, F, S, A> {
    pub fn random<T>(self, random: T) -> StateOptions<T, F, S, A> {
        StateOptions {
            random,
            strictness: self.strictness,
            allocator: self.allocator,
            capacity: self.capacity,
            float: PhantomData,
        }
    }

    pub fn float<G: Float>(self) -> StateOptions<R, G, S, A> {
        StateOptions {
            random: self.random,
            strictness: self.strictness,
            allocator: self.allocator,
            capacity: self.capacity,
            float: PhantomData,
        }
    }

    pub fn try_entropy<T: EntropyRandom<F>>(self) -> Result<StateOptions<T, F, S, A>, T::Error> {
        let random = T::try_new()?;

        let options = self.random(random);

        Ok(options)
    }

    pub fn entropy<T: EntropyRandom<F>>(self) -> StateOptions<T, F, S, A> {
        self.try_entropy().expect(ENTROPY)
    }

    pub fn seeded<T: Random<F>>(self, seed: T::Seed) -> StateOptions<T, F, S, A> {
        let random = T::seeded(seed);

        self.random(random)
    }

    pub fn simple_seeded<T: Random<F>>(self, simple: SimpleSeed) -> StateOptions<T, F, S, A> {
        let random = T::simple_seeded(simple);

        self.random(random)
    }

    pub fn strict(self) -> StateOptions<R, F, Strict, A> {
        StateOptions {
            random: self.random,
            strictness: Strict::new(),
            allocator: self.allocator,
            capacity: self.capacity,
            float: PhantomData,
        }
    }

    pub fn lenient(self) -> StateOptions<R, F, Lenient, A> {
        StateOptions {
            random: self.random,
            strictness: Lenient::new(),
            allocator: self.allocator,
            capacity: self.capacity,
            float: PhantomData,
        }
    }

    pub fn allocator<B: Allocator>(self, allocator: B) -> StateOptions<R, F, S, B> {
        StateOptions {
            random: self.random,
            strictness: self.strictness,
            allocator,
            capacity: self.capacity,
            float: PhantomData,
        }
    }

    pub fn global(self) -> StateOptions<R, F, S, Global> {
        StateOptions {
            random: self.random,
            strictness: self.strictness,
            allocator: Global,
            capacity: self.capacity,
            float: PhantomData,
        }
    }

    pub fn capacity(mut self, qubits: Size) -> Self {
        self.capacity = qubits;

        self
    }
}

impl<R: Random<F>, F: Float, S: Strictness, A: Allocator> StateOptions<R, F, S, A> {
    pub(crate) fn branded<B: Brand>(self, brand: B) -> StateVec<R, B, F, S, A> {
        StateVec::construct(
            self.random,
            brand,
            self.strictness,
            self.allocator,
            self.capacity,
        )
    }
    pub fn runtime(self) -> StateVec<R, RuntimeId, F, S, A> {
        let brand = runtime_id();

        self.branded(brand)
    }

    pub fn generative(self, guard: Guard<'_>) -> StateVec<R, Id<'_>, F, S, A> {
        let brand = guard.id();

        self.branded(brand)
    }

    pub fn guarded<G, H>(self, function: G) -> H
    where
        G: for<'id> FnOnce(StateVec<R, Id<'id>, F, S, A>) -> H,
    {
        with_guard(|guard| {
            let state = self.generative(guard);

            function(state)
        })
    }
}
