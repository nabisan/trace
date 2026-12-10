use std::collections::BTreeMap;
use std::fmt::Write as _;

struct Words<'a> {
    rest: &'a [u64],
    read: usize,
}

impl Words<'_> {
    fn next(&mut self) -> u64 {
        let (w, rest) = self.rest.split_first().expect("a word");
        self.rest = rest;
        self.read += 1;
        *w
    }

    fn stream(&mut self, len: usize) -> String {
        let mut bytes = Vec::new();
        for _ in 0..len.div_ceil(8) {
            bytes.extend_from_slice(&self.next().to_le_bytes());
        }
        let pad = bytes.split_off(len);
        assert!(pad.iter().all(|b| *b == 0), "padding is not zero");
        String::from_utf8(bytes).expect("utf-8")
    }
}

fn bits(w: u64, low: u32, high: u32) -> u64 {
    (w >> low) & ((1 << (high - low + 1)) - 1)
}

fn small(w: u64, low: u32, high: u32) -> usize {
    usize::try_from(bits(w, low, high)).expect("small")
}

#[derive(Default)]
struct Tables {
    strings: BTreeMap<u64, String>,
    threads: BTreeMap<u64, (u64, u64)>,
}

impl Tables {
    fn text(&self, r: u64, w: &mut Words<'_>) -> String {
        if r == 0 {
            String::new()
        } else if r & 0x8000 != 0 {
            w.stream(usize::try_from(r & 0x7fff).expect("small"))
        } else {
            self.strings
                .get(&r)
                .cloned()
                .unwrap_or_else(|| format!("?{r}"))
        }
    }

    fn arg(&self, w: &mut Words<'_>) -> String {
        let h = w.next();
        let key = self.text(bits(h, 16, 31), w);
        match bits(h, 0, 3) {
            3 => format!("{key}={}", w.next().cast_signed()),
            8 => format!("{key}=koid {}", w.next()),
            other => panic!("argument type {other}"),
        }
    }

    fn args(&self, n: u64, w: &mut Words<'_>) -> String {
        let mut s = String::new();
        for _ in 0..n {
            write!(s, " {}", self.arg(w)).expect("string");
        }
        s
    }

    fn event(&self, h: u64, w: &mut Words<'_>) -> String {
        let at = w.next().cast_signed();
        let thread = match bits(h, 24, 31) {
            0 => format!("pid {} tid {}", w.next(), w.next()),
            index => match self.threads.get(&index) {
                Some((pid, tid)) => format!("thread {index} = {pid}/{tid}"),
                None => format!("thread ?{index}"),
            },
        };
        let category = self.text(bits(h, 32, 47), w);
        let name = self.text(bits(h, 48, 63), w);
        let args = self.args(bits(h, 20, 23), w);
        let what = match bits(h, 16, 19) {
            0 => "instant".to_owned(),
            1 => format!("counter id {}", w.next()),
            4 => format!("span to {}", w.next().cast_signed()),
            other => panic!("event type {other}"),
        };
        format!("{at} {what} \"{name}\" [{category}, {thread}]{args}")
    }

    fn record(&mut self, w: &mut Words<'_>) -> String {
        let h = w.next();
        match bits(h, 0, 3) {
            0 => {
                assert_eq!((bits(h, 16, 19), bits(h, 20, 23)), (4, 0), "metadata");
                format!("magic {:#x}", bits(h, 24, 55))
            }
            1 => format!("ticks per second {}", w.next()),
            2 => {
                let index = bits(h, 16, 30);
                let s = w.stream(small(h, 32, 46));
                let line = format!("string {index} \"{s}\"");
                self.strings.insert(index, s);
                line
            }
            3 => {
                let index = bits(h, 16, 23);
                let (pid, tid) = (w.next(), w.next());
                self.threads.insert(index, (pid, tid));
                format!("thread {index} = pid {pid} tid {tid}")
            }
            4 => self.event(h, w),
            7 => {
                let koid = w.next();
                let name = self.text(bits(h, 24, 39), w);
                let args = self.args(bits(h, 40, 43), w);
                let kind = match bits(h, 16, 23) {
                    1 => "process",
                    2 => "thread",
                    other => panic!("object type {other}"),
                };
                format!("object {kind} {koid} \"{name}\"{args}")
            }
            other => panic!("record type {other}"),
        }
    }
}

pub(crate) fn words(bytes: &[u8]) -> Vec<u64> {
    let (whole, rest) = bytes.as_chunks::<8>();
    assert!(rest.is_empty(), "not whole words");
    whole.iter().map(|c| u64::from_le_bytes(*c)).collect()
}

pub(crate) fn list(bytes: &[u8]) -> Vec<String> {
    let all = words(bytes);
    let mut w = Words {
        rest: &all,
        read: 0,
    };
    let mut tables = Tables::default();
    let mut lines = Vec::new();
    while !w.rest.is_empty() {
        let size = small(w.rest[0], 4, 15);
        let from = w.read;
        let line = tables.record(&mut w);
        assert_eq!(w.read - from, size, "record size: {line}");
        lines.push(line);
    }
    lines
}
