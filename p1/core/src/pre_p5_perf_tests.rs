//! Opt-in synthetic acceptance probes only. Never compiled into the application.
//! Raw monotonic samples are microseconds; P95 uses nearest rank (no interpolation).
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

pub(crate) const N: usize = 30;
#[derive(Clone, Copy)]
enum Probe {
    Off,
    Armed,
    Seen(Instant),
}
thread_local! { static FIRST: Cell<Probe> = const { Cell::new(Probe::Off) }; }
pub(crate) fn mark_first_response_read() {
    FIRST.with(|slot| {
        if matches!(slot.get(), Probe::Armed) {
            slot.set(Probe::Seen(Instant::now()))
        }
    });
}
pub(crate) fn first_response<T>(f: impl FnOnce() -> T) -> (T, Instant) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            FIRST.with(|s| s.set(Probe::Off));
        }
    }
    FIRST.with(|s| assert!(matches!(s.replace(Probe::Armed), Probe::Off)));
    let _reset = Reset;
    let result = f();
    let Probe::Seen(first) = FIRST.with(Cell::get) else {
        panic!("missing client first-byte sample");
    };
    (result, first)
}
pub(crate) fn report(name: &str, samples: &[Duration]) -> Duration {
    assert_eq!(samples.len(), N);
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let q = |percent: usize| sorted[(N * percent).div_ceil(100) - 1];
    println!(
        "P4PERF {} n={} p50_us={} p95_us={} max_us={} raw_us={:?}",
        name,
        N,
        q(50).as_micros(),
        q(95).as_micros(),
        sorted[N - 1].as_micros(),
        samples.iter().map(|d| d.as_micros()).collect::<Vec<_>>()
    );
    q(95)
}
