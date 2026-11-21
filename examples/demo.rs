use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use qstd::prelude::*;

fn bell<Q: Quantum + Clifford>(q: &mut Q) -> (Q::Bit, Q::Bit) {
    let (mut q_0, mut q_1) = (q.qubit(), q.qubit());

    q.h(&mut q_0);
    q.cx(&mut q_0, &mut q_1);

    (q.take(q_0), q.take(q_1))
}

fn combine(a: bool, b: bool) -> usize {
    (a as usize) << 1 | (b as usize)
}

const SEED: u64 = 13;
const SHOTS: u64 = 10_000;
const ONE: u64 = 1;

const VALID: &str = "template is valid";

const TEMPLATE: &str = "{prefix} {bar:50.magenta} {percent:>3}%";
const PROGRESS: &str = "#> ";

fn main() {
    let multi = MultiProgress::new();

    let style = ProgressStyle::with_template(TEMPLATE)
        .expect(VALID)
        .progress_chars(PROGRESS);

    let bars: Vec<_> = ["00", "01", "10", "11"]
        .into_iter()
        .map(|label| {
            let new = ProgressBar::new(SHOTS);

            let bar = multi.add(new);

            bar.set_prefix(label);

            bar.set_style(style.clone());

            bar
        })
        .collect();

    guard!(guard);

    let state = StateOptions::initial()
        .simple_seeded::<DefaultRandom>(13)
        .strict()
        .global()
        .capacity(2)
        .guarded(guard);

    for _ in 0..SHOTS {
        let (m_0, m_1) = bell(&mut state);

        let bar = combine(m_0, m_1);

        bars[bar].inc(ONE);
    }
}
