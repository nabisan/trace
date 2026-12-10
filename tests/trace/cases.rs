use std::cell::Cell;
use std::rc::Rc;

use expect_test::expect;
use time_ns::Counter;
use trace::{Ticks, Trace, Who};

use crate::reader::{list, words};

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

const WHO: Who<'static> = Who {
    process: "probe",
    thread: "loop",
    pid: 7,
    tid: 9,
};

fn made(capacity: usize) -> String {
    match Trace::new(capacity, Clock::default()) {
        Ok(_) => "ok".to_owned(),
        Err(e) => e.to_string(),
    }
}

fn show(t: &Trace<Clock>) {
    let mut out = Vec::new();
    t.snapshot(&WHO, &mut out);
    println!(
        "written {}, overwritten {}, {} bytes",
        t.written(),
        t.overwritten(),
        out.len()
    );
    for line in list(&out) {
        println!("  {line}");
    }
}

fn long(bytes: usize) -> &'static str {
    Box::leak("n".repeat(bytes).into_boxed_str())
}

pub(crate) fn setup() {
    for capacity in [0, 1, 3, 8, 12, 65_536] {
        println!("capacity {capacity}: {}", made(capacity));
    }
    let mut t = Trace::new(8, Clock::default()).expect("trace");
    println!("empty name: {:?}", t.name("").map(|_| ()));
    println!("32752 bytes: {:?}", t.name(long(32_752)).map(|_| ()));
    println!("32753 bytes: {:?}", t.name(long(32_753)).map(|_| ()));
    let mut most = Trace::new(8, Clock::default()).expect("trace");
    let mut taken = 0;
    while most.name("x").is_ok() {
        taken += 1;
    }
    println!(
        "names taken: {taken}, then: {:?}",
        most.name("x").map(|_| ())
    );
    expect!(
        r"
        capacity 0: capacity must be a power of two
        capacity 1: ok
        capacity 3: capacity must be a power of two
        capacity 8: ok
        capacity 12: capacity must be a power of two
        capacity 65536: ok
        empty name: Err(Name)
        32752 bytes: Ok(())
        32753 bytes: Err(Name)
        names taken: 32763, then: Err(Names)
        "
    );
}

pub(crate) fn events() {
    let clock = Clock::default();
    let mut t = Trace::new(8, clock.clone()).expect("trace");
    let frame = t.name("runner.frame").expect("name");
    let inner = t.name("paper.frame").expect("name");
    let late = t.name("timer late").expect("name");
    let inputs = t.name("inputs").expect("name");
    clock.add(100);
    let outer = t.begin();
    clock.add(10);
    let start = t.begin();
    clock.add(25);
    println!("paper.frame took {:?}", t.end(start, inner, 512));
    clock.add(5);
    println!("runner.frame took {:?}", t.end(outer, frame, 512));
    clock.add(60);
    t.instant(late, 50_700_000);
    clock.add(1);
    t.counter(inputs, 4384);
    t.instant(late, -3);
    show(&t);
    expect!(
        r#"
        paper.frame took Span(25)
        runner.frame took Span(40)
        written 5, overwritten 0, 448 bytes
          magic 0x16547846
          ticks per second 1000000000
          string 1 "trace"
          string 2 "arg"
          string 3 "value"
          string 4 "process"
          string 5 "runner.frame"
          string 6 "paper.frame"
          string 7 "timer late"
          string 8 "inputs"
          thread 1 = pid 7 tid 9
          object process 7 "probe"
          object thread 9 "loop" process=koid 7
          110 span to 135 "paper.frame" [trace, thread 1 = 7/9] arg=512
          100 span to 140 "runner.frame" [trace, thread 1 = 7/9] arg=512
          200 instant "timer late" [trace, thread 1 = 7/9] arg=50700000
          201 counter id 8 "inputs" [trace, thread 1 = 7/9] value=4384
          201 instant "timer late" [trace, thread 1 = 7/9] arg=-3
        "#
    );
}

pub(crate) fn wraps() {
    let clock = Clock::default();
    let mut t = Trace::new(4, clock.clone()).expect("trace");
    let n = t.name("n").expect("name");
    for i in 1..=6 {
        clock.add(10);
        t.instant(n, i);
    }
    show(&t);
    for i in 7..=8 {
        clock.add(10);
        t.instant(n, i);
    }
    show(&t);
    expect!(
        r#"
        written 6, overwritten 2, 320 bytes
          magic 0x16547846
          ticks per second 1000000000
          string 1 "trace"
          string 2 "arg"
          string 3 "value"
          string 4 "process"
          string 5 "n"
          thread 1 = pid 7 tid 9
          object process 7 "probe"
          object thread 9 "loop" process=koid 7
          30 instant "n" [trace, thread 1 = 7/9] arg=3
          40 instant "n" [trace, thread 1 = 7/9] arg=4
          50 instant "n" [trace, thread 1 = 7/9] arg=5
          60 instant "n" [trace, thread 1 = 7/9] arg=6
        written 8, overwritten 4, 320 bytes
          magic 0x16547846
          ticks per second 1000000000
          string 1 "trace"
          string 2 "arg"
          string 3 "value"
          string 4 "process"
          string 5 "n"
          thread 1 = pid 7 tid 9
          object process 7 "probe"
          object thread 9 "loop" process=koid 7
          50 instant "n" [trace, thread 1 = 7/9] arg=5
          60 instant "n" [trace, thread 1 = 7/9] arg=6
          70 instant "n" [trace, thread 1 = 7/9] arg=7
          80 instant "n" [trace, thread 1 = 7/9] arg=8
        "#
    );
}

pub(crate) fn empty() {
    let t = Trace::new(1, Clock::default()).expect("trace");
    show(&t);
    expect!(
        r#"
        written 0, overwritten 0, 176 bytes
          magic 0x16547846
          ticks per second 1000000000
          string 1 "trace"
          string 2 "arg"
          string 3 "value"
          string 4 "process"
          thread 1 = pid 7 tid 9
          object process 7 "probe"
          object thread 9 "loop" process=koid 7
        "#
    );
}

pub(crate) fn bytes() {
    let clock = Clock::default();
    let mut t = Trace::new(2, clock.clone()).expect("trace");
    let n = t.name("step").expect("name");
    clock.add(16);
    let start = t.begin();
    clock.add(4);
    t.end(start, n, -1);
    let mut out = Vec::new();
    t.snapshot(&WHO, &mut out);
    for w in words(&out) {
        println!("{w:016x}");
    }
    expect!(
        r"
        0016547846040010
        0000000000000021
        000000003b9aca00
        0000000500010022
        0000006563617274
        0000000300020022
        0000000000677261
        0000000500030022
        00000065756c6176
        0000000700040022
        00737365636f7270
        0000000400050022
        0000000070657473
        0000000000010033
        0000000000000007
        0000000000000009
        0000008005010037
        0000000000000007
        00000065626f7270
        0000018004020057
        0000000000000009
        00000000706f6f6c
        0000000000040028
        0000000000000007
        0005000101140054
        0000000000000010
        0000000000020023
        ffffffffffffffff
        0000000000000014
        "
    );
}

pub(crate) fn labels() {
    let t = Trace::new(1, Clock::default()).expect("trace");
    let process = "p".repeat(300);
    let thread = format!("{}é", "t".repeat(254));
    let who = Who {
        process: &process,
        thread: &thread,
        pid: 1,
        tid: 2,
    };
    let mut out = Vec::new();
    t.snapshot(&who, &mut out);
    for line in list(&out).iter().filter(|l| l.starts_with("object")) {
        let (head, rest) = line.split_once('"').expect("quote");
        let (name, tail) = rest.rsplit_once('"').expect("quote");
        println!("{head}<{} bytes>{tail}", name.len());
    }
    expect!(
        r"
        object process 1 <255 bytes>
        object thread 2 <254 bytes> process=koid 1
        "
    );
}

pub(crate) fn strange_name() {
    let clock = Clock::default();
    let mut other = Trace::new(1, clock.clone()).expect("trace");
    other.name("a").expect("name");
    let b = other.name("b").expect("name");
    let mut t = Trace::new(2, clock).expect("trace");
    let a = t.name("only").expect("name");
    t.instant(a, 1);
    t.instant(b, 2);
    show(&t);
    expect!(
        r#"
        written 2, overwritten 0, 256 bytes
          magic 0x16547846
          ticks per second 1000000000
          string 1 "trace"
          string 2 "arg"
          string 3 "value"
          string 4 "process"
          string 5 "only"
          thread 1 = pid 7 tid 9
          object process 7 "probe"
          object thread 9 "loop" process=koid 7
          0 instant "only" [trace, thread 1 = 7/9] arg=1
          0 instant "" [trace, thread 1 = 7/9] arg=2
        "#
    );
}

pub(crate) fn clock() {
    let mut t: Trace = Trace::new(8, Counter::now()).expect("trace");
    let n = t.name("work").expect("name");
    let start = t.begin();
    let took = t.end(start, n, 0);
    let mut out = Vec::new();
    t.snapshot(&WHO, &mut out);
    let lines = list(&out);
    println!("duration is not negative: {}", took.ns() >= 0);
    println!("{}", lines[1]);
    println!(
        "spans in the snapshot: {}",
        lines.iter().filter(|l| l.contains(" span ")).count()
    );
    expect!(
        r"
        duration is not negative: true
        ticks per second 1000000000
        spans in the snapshot: 1
        "
    );
}
