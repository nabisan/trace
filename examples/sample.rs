use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;

use trace::{Ticks, Trace, Who};

#[derive(Clone, Debug, Default)]
struct Clock(Rc<Cell<i64>>);

impl Clock {
    fn add(&self, ticks: i64) {
        self.0.set(self.0.get() + ticks);
    }
}

impl Ticks for Clock {
    fn ticks(&self) -> i64 {
        self.0.get()
    }
}

fn sample() -> Result<Vec<u8>, trace::Error> {
    let clock = Clock::default();
    let mut t = Trace::new(64, clock.clone())?;
    let runner = t.name("runner.frame")?;
    let paper = t.name("paper.frame")?;
    let feed = t.name("feed.frame")?;
    let step = t.name("strategy.step")?;
    let late = t.name("timer late")?;
    let inputs = t.name("inputs")?;
    let orders = t.name("orders")?;
    for i in 1..=5 {
        clock.add(900_000);
        if i == 3 {
            t.instant(late, 50_700_000);
        }
        clock.add(30_000);
        let outer = t.begin();
        clock.add(2_000);
        let middle = t.begin();
        clock.add(1_000);
        let inner = t.begin();
        clock.add(40_000);
        t.end(inner, feed, 512);
        clock.add(15_000);
        t.end(middle, paper, 512);
        clock.add(3_000);
        let s = t.begin();
        clock.add(8_000);
        t.end(s, step, i);
        clock.add(1_000);
        t.end(outer, runner, 512);
        t.counter(inputs, i * 10);
        t.counter(orders, i / 2);
    }
    let who = Who {
        process: "sample",
        thread: "loop",
        pid: 1,
        tid: 2,
    };
    let mut out = Vec::new();
    t.snapshot(&who, &mut out);
    Ok(out)
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: sample <file.fxt>");
        return ExitCode::FAILURE;
    };
    let written = sample()
        .map_err(|e| e.to_string())
        .and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| format!("{path}: {e}")));
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sample: {e}");
            ExitCode::FAILURE
        }
    }
}
