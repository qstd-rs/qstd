use trait_aliases::trait_aliases;

use crate::bits::Bit;

pub type Size = usize;

pub type Dyn<T> = [T];

pub type Array<T, const N: Size> = [T; N];

trait_aliases! {
    pub trait MeasureFn<Q, B: Bit> = FnMut(&mut Q) -> B;
}
