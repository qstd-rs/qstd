use crate::{
    consts::{Half, One, Zero, half, one, zero},
    float::{DefaultFloat, Float},
    real::Real,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Bound {
    #[default]
    Zero = 0,
    One = 1,
}

impl Bound {
    pub const fn sample(self) -> bool {
        match self {
            Self::Zero => false,
            Self::One => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Probability<F: Float = DefaultFloat> {
    value: Real<F>,
}

pub type DefaultProbability = Probability<DefaultFloat>;

impl<F: Float> Probability<F> {
    pub fn new(value: Real<F>) -> Option<Self> {
        let float = value.get();

        (float >= F::ZERO && float <= F::ONE).then(|| unsafe { Self::new_unchecked(value) })
    }

    pub fn clamped(value: Real<F>) -> Self {
        let float = value.get();

        if float < F::ZERO {
            return Self::ZERO;
        }

        if float > F::ONE {
            return Self::ONE;
        }

        unsafe { Self::new_unchecked(value) }
    }

    pub const unsafe fn new_unchecked(value: Real<F>) -> Self {
        Self { value }
    }

    pub const fn value(self) -> Real<F> {
        self.value
    }

    pub const fn get(self) -> F {
        self.value().get()
    }

    pub fn is_zero(self) -> bool {
        self == Self::ZERO
    }

    pub fn is_one(self) -> bool {
        self == Self::ONE
    }

    pub fn open(self) -> Result<Open<F>, Bound> {
        Open::new(self)
    }
}

unsafe impl<F: Float> Zero for Probability<F> {
    const ZERO: Self = unsafe { Self::new_unchecked(zero()) };
}

unsafe impl<F: Float> One for Probability<F> {
    const ONE: Self = unsafe { Self::new_unchecked(one()) };
}

unsafe impl<F: Float> Half for Probability<F> {
    const HALF: Self = unsafe { Self::new_unchecked(half()) };
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Open<F: Float = DefaultFloat> {
    probability: Probability<F>,
}

pub type DefaultOpen = Open<DefaultFloat>;

impl<F: Float> Open<F> {
    pub fn new(probability: Probability<F>) -> Result<Self, Bound> {
        if probability.is_zero() {
            return Err(Bound::Zero);
        }

        if probability.is_one() {
            return Err(Bound::One);
        }

        let open = unsafe { Self::new_unchecked(probability) };

        Ok(open)
    }

    pub const unsafe fn new_unchecked(probability: Probability<F>) -> Self {
        Self { probability }
    }

    pub const fn probability(self) -> Probability<F> {
        self.probability
    }

    pub const fn value(self) -> Real<F> {
        self.probability().value()
    }

    pub const fn get(self) -> F {
        self.probability().get()
    }
}
