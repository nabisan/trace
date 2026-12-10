use std::cell::Cell;
use std::fmt;

use time_ns::{Counter, Span};

use crate::event::{Event, Kind};
use crate::fxt::{self, Refs};

const PER_SECOND: u64 = 1_000_000_000;
const LABEL_MAX: usize = 255;

const CATEGORY: u16 = 1;
const ARG: u16 = 2;
const VALUE: u16 = 3;
const OWNER: u16 = 4;
const FIRST: u16 = 5;

const THREAD: u8 = 1;

pub trait Ticks {
    fn ticks(&self) -> i64;
}

impl Ticks for Counter {
    fn ticks(&self) -> i64 {
        self.elapsed().ns()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start(i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Who<'a> {
    pub process: &'a str,
    pub thread: &'a str,
    pub pid: u64,
    pub tid: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Names,
    Name,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Capacity => "capacity must be a power of two",
            Error::Names => "more names than the file format holds",
            Error::Name => "a name must have 1 to 32752 bytes",
        })
    }
}

impl std::error::Error for Error {}

pub struct Trace<T = Counter> {
    ring: Box<[Cell<Event>]>,
    head: Cell<usize>,
    names: Vec<&'static str>,
    ticks: T,
}

impl<T> fmt::Debug for Trace<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Trace")
            .field("capacity", &self.ring.len())
            .field("written", &self.head.get())
            .field("names", &self.names)
            .finish_non_exhaustive()
    }
}

fn label(s: &str) -> &str {
    &s[..s.floor_char_boundary(LABEL_MAX)]
}

impl<T: Ticks> Trace<T> {
    pub fn new(capacity: usize, ticks: T) -> Result<Trace<T>, Error> {
        if !capacity.is_power_of_two() {
            return Err(Error::Capacity);
        }
        Ok(Trace {
            ring: vec![Cell::new(Event::EMPTY); capacity].into_boxed_slice(),
            head: Cell::new(0),
            names: Vec::new(),
            ticks,
        })
    }

    pub fn name(&mut self, name: &'static str) -> Result<Name, Error> {
        if name.is_empty() || fxt::words(name.len()) >= fxt::RECORD_MAX {
            return Err(Error::Name);
        }
        if self.names.len() + usize::from(FIRST) > fxt::STRING_MAX {
            return Err(Error::Names);
        }
        self.names.push(name);
        let at = self.names.len() - 1;
        u16::try_from(at).map(Name).map_err(|_| Error::Names)
    }

    fn put(&self, e: Event) {
        let head = self.head.get();
        self.ring[head & (self.ring.len() - 1)].set(e);
        self.head.set(head.wrapping_add(1));
    }

    pub fn begin(&self) -> Start {
        Start(self.ticks.ticks())
    }

    pub fn end(&self, start: Start, name: Name, arg: i64) -> Span {
        let dur = self.ticks.ticks() - start.0;
        self.put(Event {
            at: start.0,
            dur,
            arg,
            name: name.0,
            kind: Kind::Span,
        });
        Span::nanoseconds(dur)
    }

    pub fn instant(&self, name: Name, arg: i64) {
        self.put(Event {
            at: self.ticks.ticks(),
            dur: 0,
            arg,
            name: name.0,
            kind: Kind::Instant,
        });
    }

    pub fn counter(&self, name: Name, value: i64) {
        self.put(Event {
            at: self.ticks.ticks(),
            dur: 0,
            arg: value,
            name: name.0,
            kind: Kind::Counter,
        });
    }

    pub fn written(&self) -> u64 {
        u64::try_from(self.head.get()).unwrap_or(u64::MAX)
    }

    pub fn overwritten(&self) -> u64 {
        let head = self.head.get();
        u64::try_from(head - head.min(self.ring.len())).unwrap_or(u64::MAX)
    }

    pub fn snapshot(&self, who: &Who<'_>, out: &mut Vec<u8>) {
        fxt::magic(out);
        fxt::init(out, PER_SECOND);
        fxt::string(out, CATEGORY, "trace");
        fxt::string(out, ARG, "arg");
        fxt::string(out, VALUE, "value");
        fxt::string(out, OWNER, "process");
        for (name, index) in self.names.iter().zip(FIRST..) {
            fxt::string(out, index, name);
        }
        fxt::thread(out, THREAD, who.pid, who.tid);
        fxt::object(out, fxt::PROCESS, who.pid, label(who.process), None);
        fxt::object(
            out,
            fxt::THREAD_OBJECT,
            who.tid,
            label(who.thread),
            Some((OWNER, who.pid)),
        );
        let head = self.head.get();
        let mask = self.ring.len() - 1;
        for i in head - head.min(self.ring.len())..head {
            let e = self.ring[i & mask].get();
            let name = if usize::from(e.name) < self.names.len() {
                e.name + FIRST
            } else {
                0
            };
            let refs = Refs {
                thread: THREAD,
                category: CATEGORY,
                name,
                key: ARG,
            };
            match e.kind {
                Kind::Span => {
                    let end = (e.at + e.dur).cast_unsigned();
                    fxt::event(out, fxt::COMPLETE, refs, e.at, e.arg, Some(end));
                }
                Kind::Instant => fxt::event(out, fxt::INSTANT, refs, e.at, e.arg, None),
                Kind::Counter => {
                    let refs = Refs { key: VALUE, ..refs };
                    fxt::event(out, fxt::COUNTER, refs, e.at, e.arg, Some(u64::from(name)));
                }
            }
        }
    }
}
