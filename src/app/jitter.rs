//! A tiny random source, for the one thing that needs randomness: where the
//! pet appears the first time it is launched.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The Electron version calls `Math.random()`
//! (`web/lib/state-machine.js:33-34`). This is the same thing without pulling
//! in a dependency: a xorshift64* generator, seeded from the clock.

/// A small pseudo-random generator.
///
/// READS: its own state.
/// WRITES: its own state.
pub struct Jitter {
    state: u64,
}

impl Jitter {
    /// A generator seeded with the given value.
    ///
    /// READS: nothing.
    /// WRITES: the generator's state.
    ///
    /// A zero seed would make xorshift stuck at zero forever, so it is
    /// replaced with a fixed non-zero constant.
    pub fn new(seed: u64) -> Self {
        Jitter {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// A generator seeded from the system clock.
    ///
    /// READS: the operating system's wall clock.
    /// WRITES: the generator's state.
    pub fn from_clock() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos() as u64)
            .unwrap_or(0x2545_F491_4F6C_DD1D);

        Jitter::new(nanos ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    /// The next number in the sequence.
    ///
    /// READS: the generator's state.
    /// WRITES: the generator's state.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in `0..bound`, or zero when the bound is zero.
    ///
    /// READS: the generator's state.
    /// WRITES: the generator's state.
    pub fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 {
            0
        } else {
            self.next_u64() % bound
        }
    }
}
