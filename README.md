[![qstd][banner]][qstd]

# `qstd`

> _Compile-time-checked quantum programming in Rust._

## Demo

[![demo][recording]][demo]

## Examples

Creating and measuring the Bell state with `qstd` can be done as follows:

```rust
use qstd::prelude::{Clifford, Quantum};

fn bell<Q: Quantum + Clifford + ?Sized>(q: &mut Q) -> (Q::Bit, Q::Bit) {
    let (mut q_0, mut q_1) = (q.qubit(), q.qubit());

    q.h(&mut q_0);
    q.cx(&mut q_0, &mut q_1);

    (q.take(q_0), q.take(q_1))
}
```

Then one can run the simulator and measure the state like so:

```rust
// assuming the `bell` function is defined as above

use qstd::prelude::StateOptions;

fn main() {
    let (b_0, b_1) = StateOptions::initial() // initial options for the state vector
        .default_entropy() // use the system entropy source
        .guarded(|mut state_vec| bell(&mut state_vec)); // guarded simulation context

    assert_eq!(b_0, b_1); // the measured bits are always equal

    println!(
        "measured the state: {m_0}{m_1}",
        // print bits as u8 for better readability
        m_0 = b_0 as u8,
        m_1 = b_1 as u8
    );
}
```

[qstd]: https://github.com/qstd-rs/qstd
[banner]: https://github.com/qstd-rs/qstd/blob/main/images/banner.png?raw=true
[demo]: https://github.com/qstd-rs/qstd/blob/dev/examples/demo.rs
[recording]: https://github.com/qstd-rs/qstd/blob/dev/demo/demo.gif?raw=true
