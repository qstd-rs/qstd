use qstd_num::consts::frac_pi_4;

use crate::{
    clifford::Clifford,
    clifford_t::CliffordT,
    direction::Direction::{self, Forward, Inverse},
    rotations::{Angle, Rotations},
};

// CLIFFORD

#[doc(alias = "sqrt_x")]
pub fn sx<Q: Clifford + ?Sized>(q: &mut Q, qubit: &mut Q::Qubit) {
    q.h(qubit);
    q.s(qubit);
    q.h(qubit);
}

#[doc(alias = "sqrt_x_dagger")]
pub fn sx_dagger<Q: Clifford + ?Sized>(q: &mut Q, qubit: &mut Q::Qubit) {
    q.h(qubit);
    q.s_dagger(qubit);
    q.h(qubit);
}

pub fn cy<Q: Clifford + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.s_dagger(target);

    q.cx(control, target);

    q.s(target);
}

pub fn cz<Q: Clifford + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.h(target);

    q.cx(control, target);

    q.h(target);
}

/// ```ignore
/// fn swap(a: &mut bool, b: &mut bool) {
///     *a ^= *b;
///     *b ^= *a;
///     *a ^= *b;
/// }
/// ```
pub fn swap<Q: Clifford + ?Sized>(q: &mut Q, a: &mut Q::Qubit, b: &mut Q::Qubit) {
    q.cx(a, b);
    q.cx(b, a);
    q.cx(a, b);
}

pub fn iswap<Q: Clifford + ?Sized>(q: &mut Q, a: &mut Q::Qubit, b: &mut Q::Qubit) {
    q.s(a);
    q.s(b);
    q.cz(a, b);
    q.swap(a, b);
}

// CLIFFORD + T

pub fn ch<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.s(target);
    q.h(target);
    q.t(target);
    q.cx(control, target);
    q.t_dagger(target);
    q.h(target);
    q.s_dagger(target);
}

pub fn cs<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.t(control);
    q.t(target);
    q.cx(control, target);
    q.t_dagger(target);
    q.cx(control, target);
}

pub fn cs_dagger<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.t_dagger(control);
    q.t_dagger(target);
    q.cx(control, target);
    q.t(target);
    q.cx(control, target);
}

#[doc(alias = "fredkin")]
pub fn cswap<Q: CliffordT + ?Sized>(
    q: &mut Q,
    c: &mut Q::Qubit,
    a: &mut Q::Qubit,
    b: &mut Q::Qubit,
) {
    q.cx(b, a);
    q.ccx(c, a, b);
    q.cx(b, a);
}

#[doc(alias = "toffoli")]
pub fn ccx<Q: CliffordT + ?Sized>(q: &mut Q, c: &mut Q::Qubit, d: &mut Q::Qubit, t: &mut Q::Qubit) {
    q.h(t);
    q.cx(d, t);
    q.t_dagger(t);
    q.cx(c, t);
    q.t(t);
    q.cx(d, t);
    q.t_dagger(t);
    q.cx(c, t);
    q.t(d);
    q.t(t);
    q.h(t);
    q.cx(c, d);
    q.t(c);
    q.t_dagger(d);
    q.cx(c, d);
}

#[doc(alias = "slide")]
pub fn ciswap<Q: CliffordT + ?Sized>(
    q: &mut Q,
    c: &mut Q::Qubit,
    a: &mut Q::Qubit,
    b: &mut Q::Qubit,
) {
    q.cx(b, a);
    q.ccx(c, a, b);
    q.cs(c, a);
    q.cx(b, a);
}

#[doc(alias = "sqrt_iswap")]
pub fn siswap<Q: CliffordT + ?Sized>(q: &mut Q, a: &mut Q::Qubit, b: &mut Q::Qubit) {
    siswap_with(q, a, b, Forward);
}

#[doc(alias = "sqrt_iswap_dagger")]
pub fn siswap_dagger<Q: CliffordT + ?Sized>(q: &mut Q, a: &mut Q::Qubit, b: &mut Q::Qubit) {
    siswap_with(q, a, b, Inverse);
}

// ROTATIONS

pub fn u<Q: Rotations + ?Sized>(
    q: &mut Q,
    theta: Angle<Q>,
    phi: Angle<Q>,
    lambda: Angle<Q>,
    qubit: &mut Q::Qubit,
) {
    q.p(lambda, qubit);
    q.ry(theta, qubit);
    q.p(phi, qubit);
}

pub fn cp<Q: Rotations + ?Sized>(
    q: &mut Q,
    phi: Angle<Q>,
    control: &mut Q::Qubit,
    target: &mut Q::Qubit,
) {
    let half = phi.half();

    q.p(half, control);
    q.cx(control, target);
    q.p(-half, target);
    q.cx(control, target);
    q.p(half, target);
}

/// Not to be confused with what you do when a decomposition is only correct up to global phase.
pub fn cry<Q: Rotations + ?Sized>(
    q: &mut Q,
    theta: Angle<Q>,
    control: &mut Q::Qubit,
    target: &mut Q::Qubit,
) {
    let half = theta.half();

    q.ry(half, target);
    q.cx(control, target);
    q.ry(-half, target);
    q.cx(control, target);
}

pub fn ct<Q: Rotations + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.cp(frac_pi_4(), control, target);
}

pub fn ct_dagger<Q: Rotations + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    let angle: Angle<Q> = frac_pi_4();

    q.cp(-angle, control, target);
}

// HELPERS

fn siswap_with<Q: CliffordT + ?Sized>(
    q: &mut Q,
    a: &mut Q::Qubit,
    b: &mut Q::Qubit,
    direction: Direction,
) {
    q.sx(a);
    q.sx_dagger(b);

    q.cx(a, b);

    q.h(a);

    match direction {
        Forward => {
            q.t(a);
            q.h(a);
            q.t_dagger(b);
        }
        Inverse => {
            q.t_dagger(a);
            q.h(a);
            q.t(b);
        }
    }

    q.cx(a, b);

    q.sx_dagger(a);
    q.sx(b);
}
