use qstd_num::float::Float;

#[non_exhaustive]
pub enum GateKind<F: Float> {
    X,
    Y,
    Z,
    H,
    S,
    SDagger,
    SX,
    SXDagger,
    Swap,
    ISwap,
    ISwapDagger,
    T,
    TDagger,
    SISwap,
    SISwapDagger,
    P(F),
    Ry(F),
    U(F, F, F),
}
