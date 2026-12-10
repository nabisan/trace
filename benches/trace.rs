use std::hint::black_box;
use std::time::Instant;

use time_ns::Counter;
use trace::{Ticks, Trace, Who};

const CALLS: u32 = 10_000_000;
const RING: usize = 65_536;
const SNAPSHOTS: u32 = 200;

#[derive(Clone, Copy, Debug)]
struct Still;

impl Ticks for Still {
    fn ticks(&self) -> i64 {
        black_box(0)
    }
}

fn bench(name: &str, mut f: impl FnMut(i64)) {
    for i in 0..CALLS / 10 {
        f(black_box(i64::from(i)));
    }
    let start = Instant::now();
    for i in 0..CALLS {
        f(black_box(i64::from(i)));
    }
    let ns = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    println!("{name:<36} {ns:>7.2} ns/call");
}

fn main() {
    let origin = Counter::now();
    bench("clock read", |_| {
        black_box(origin.ticks());
    });

    let mut t = Trace::new(RING, Counter::now()).expect("trace");
    let n = t.name("work").expect("name");
    bench("span: begin + end", |i| {
        let s = t.begin();
        black_box(t.end(s, n, i));
    });
    bench("instant", |i| t.instant(n, i));
    bench("counter", |i| t.counter(n, i));

    let mut still = Trace::new(RING, Still).expect("trace");
    let m = still.name("work").expect("name");
    bench("span, clock taken out", |i| {
        let s = still.begin();
        black_box(still.end(s, m, i));
    });
    bench("instant, clock taken out", |i| still.instant(m, i));

    let who = Who {
        process: "bench",
        thread: "main",
        pid: 1,
        tid: 1,
    };
    let mut out = Vec::new();
    t.snapshot(&who, &mut out);
    let bytes = out.len();
    let start = Instant::now();
    for _ in 0..SNAPSHOTS {
        out.clear();
        t.snapshot(black_box(&who), &mut out);
        black_box(&out);
    }
    let us = start.elapsed().as_secs_f64() * 1e6 / f64::from(SNAPSHOTS);
    println!("snapshot, {RING} events, {bytes} bytes {us:>8.1} us/call");
}
