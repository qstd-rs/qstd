use std::{thread::sleep, time::Duration};

use indicatif::{MultiProgress, ProgressBar, ProgressFinish::Abandon, ProgressStyle};

use qstd::prelude::*;

fn bell<Q: Quantum + Clifford + ?Sized>(q: &mut Q) -> (Q::Bit, Q::Bit) {
    let (mut q_0, mut q_1) = (q.qubit(), q.qubit());

    q.h(&mut q_0);
    q.cx(&mut q_0, &mut q_1);

    (q.take(q_0), q.take(q_1))
}

fn combine(a: bool, b: bool) -> usize {
    (a as usize) << 1 | (b as usize)
}

const SEED: u64 = 139613;
const QUBITS: usize = 2;
const SHOTS: u64 = 10_000;
const ONE: u64 = 1;

const PERIOD: Duration = Duration::from_micros(100);

const VALID: &str = "template is valid";

const TEMPLATE: &str = "{prefix} {bar:32} {percent:>3}% [{pos}]";
const PROGRESS: &str = "█▉▊▋▌▍▎▏ ";

const BELL: &str = "[bell demonstration]";

fn main() {
    println!("{BELL}");

    let multi = MultiProgress::new();

    let style = ProgressStyle::with_template(TEMPLATE)
        .expect(VALID)
        .progress_chars(PROGRESS);

    let bars: Vec<_> = ["00", "01", "10", "11"]
        .into_iter()
        .map(|label| {
            let new = ProgressBar::new(SHOTS)
                .with_style(style.clone())
                .with_prefix(label)
                .with_finish(Abandon);

            let bar = multi.add(new);

            bar.tick();

            bar
        })
        .collect();

    guard!(guard);

    let mut state = StateOptions::initial()
        .default_simple_seeded(SEED)
        .strict()
        .global()
        .capacity(QUBITS)
        .generative(guard);

    for _ in 0..SHOTS {
        let (m_0, m_1) = bell(&mut state);

        let bar = combine(m_0, m_1);

        bars[bar].inc(ONE);

        sleep(PERIOD);
    }

    bars.iter().for_each(|reference| reference.abandon());
}
