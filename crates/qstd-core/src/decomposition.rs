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

#[doc(alias = "controlled_y")]
pub fn cy<Q: Clifford + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.s_dagger(target);

    q.cx(control, target);

    q.s(target);
}

#[doc(alias = "controlled_z")]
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

pub fn iswap_dagger<Q: Clifford + ?Sized>(q: &mut Q, a: &mut Q::Qubit, b: &mut Q::Qubit) {
    q.s_dagger(a);
    q.s_dagger(b);
    q.cz(a, b);
    q.swap(a, b);
}

// CLIFFORD + T

#[doc(alias = "controlled_h")]
pub fn ch<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.s(target);
    q.h(target);
    q.t(target);
    q.cx(control, target);
    q.t_dagger(target);
    q.h(target);
    q.s_dagger(target);
}

#[doc(alias = "controlled_s")]
pub fn cs<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.t(control);
    q.t(target);
    q.cx(control, target);
    q.t_dagger(target);
    q.cx(control, target);
}

#[doc(alias = "controlled_s_dagger")]
pub fn cs_dagger<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.t_dagger(control);
    q.t_dagger(target);
    q.cx(control, target);
    q.t(target);
    q.cx(control, target);
}

#[doc(alias = "controlled_sqrt_x")]
pub fn csx<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.h(target);
    q.cs(control, target);
    q.h(target);
}

#[doc(alias = "controlled_sqrt_x_dagger")]
pub fn csx_dagger<Q: CliffordT + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.h(target);
    q.cs_dagger(control, target);
    q.h(target);
}

#[doc(alias = "fredkin", alias = "controlled_swap")]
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

#[doc(alias = "controlled_iswap")]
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
    q.r_y(theta, qubit);
    q.p(phi, qubit);
}

#[doc(alias = "controlled_p")]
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
#[doc(alias = "controlled_ry")]
pub fn cr_y<Q: Rotations + ?Sized>(
    q: &mut Q,
    theta: Angle<Q>,
    control: &mut Q::Qubit,
    target: &mut Q::Qubit,
) {
    let half = theta.half();

    q.r_y(half, target);
    q.cx(control, target);
    q.r_y(-half, target);
    q.cx(control, target);
}

#[doc(alias = "controlled_t")]
pub fn ct<Q: Rotations + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    q.cp(frac_pi_4(), control, target);
}

#[doc(alias = "controlled_t_dagger")]
pub fn ct_dagger<Q: Rotations + ?Sized>(q: &mut Q, control: &mut Q::Qubit, target: &mut Q::Qubit) {
    let angle: Angle<Q> = frac_pi_4();

    q.cp(-angle, control, target);
}

#[doc(alias = "controlled_sqrt_iswap")]
pub fn csiswap<Q: Rotations + ?Sized>(
    q: &mut Q,
    c: &mut Q::Qubit,
    a: &mut Q::Qubit,
    b: &mut Q::Qubit,
) {
    csiswap_with(q, c, a, b, Forward);
}

#[doc(alias = "controlled_sqrt_iswap_dagger")]
pub fn csiswap_dagger<Q: Rotations + ?Sized>(
    q: &mut Q,
    c: &mut Q::Qubit,
    a: &mut Q::Qubit,
    b: &mut Q::Qubit,
) {
    csiswap_with(q, c, a, b, Inverse);
}

// HELPERS
#[doc(alias = "sqrt_iswap_with")]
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

#[doc(alias = "controlled_sqrt_iswap_with")]
fn csiswap_with<Q: Rotations + ?Sized>(
    q: &mut Q,
    c: &mut Q::Qubit,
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
            q.ct_dagger(c, a);
            q.h(a);
            q.ct(c, b);
        }
        Inverse => {
            q.ct(c, a);
            q.h(a);
            q.ct_dagger(c, b);
        }
    }

    q.cx(a, b);

    q.sx_dagger(a);
    q.sx(b);
}
