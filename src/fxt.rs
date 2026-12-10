const MAGIC: u64 = 0x0016_5478_4604_0010;

const INIT: u64 = 1;
const STRING: u64 = 2;
const THREAD: u64 = 3;
const EVENT: u64 = 4;
const OBJECT: u64 = 7;

const ARG_I64: u64 = 3;
const ARG_KOID: u64 = 8;

const INLINE: u64 = 0x8000;

pub(crate) const INSTANT: u64 = 0;
pub(crate) const COUNTER: u64 = 1;
pub(crate) const COMPLETE: u64 = 4;

pub(crate) const PROCESS: u64 = 1;
pub(crate) const THREAD_OBJECT: u64 = 2;

pub(crate) const STRING_MAX: usize = 0x7fff;
pub(crate) const RECORD_MAX: usize = 0xfff;

fn word(out: &mut Vec<u8>, w: u64) {
    out.extend_from_slice(&w.to_le_bytes());
}

fn len(n: usize) -> u64 {
    u64::try_from(n).expect("length fits")
}

pub(crate) fn words(bytes: usize) -> usize {
    bytes.div_ceil(8)
}

fn stream(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.resize(out.len() + words(s.len()) * 8 - s.len(), 0);
}

pub(crate) fn magic(out: &mut Vec<u8>) {
    word(out, MAGIC);
}

pub(crate) fn init(out: &mut Vec<u8>, per_second: u64) {
    word(out, INIT | 2 << 4);
    word(out, per_second);
}

pub(crate) fn string(out: &mut Vec<u8>, index: u16, s: &str) {
    let size = len(1 + words(s.len()));
    word(
        out,
        STRING | size << 4 | u64::from(index) << 16 | len(s.len()) << 32,
    );
    stream(out, s);
}

pub(crate) fn thread(out: &mut Vec<u8>, index: u8, pid: u64, tid: u64) {
    word(out, THREAD | 3 << 4 | u64::from(index) << 16);
    word(out, pid);
    word(out, tid);
}

pub(crate) fn object(
    out: &mut Vec<u8>,
    kind: u64,
    koid: u64,
    name: &str,
    owner: Option<(u16, u64)>,
) {
    let args = u64::from(owner.is_some());
    let size = len(2 + words(name.len())) + 2 * args;
    let name_ref = INLINE | len(name.len());
    word(
        out,
        OBJECT | size << 4 | kind << 16 | name_ref << 24 | args << 40,
    );
    word(out, koid);
    stream(out, name);
    if let Some((key, process)) = owner {
        word(out, ARG_KOID | 2 << 4 | u64::from(key) << 16);
        word(out, process);
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Refs {
    pub(crate) thread: u8,
    pub(crate) category: u16,
    pub(crate) name: u16,
    pub(crate) key: u16,
}

pub(crate) fn event(
    out: &mut Vec<u8>,
    kind: u64,
    refs: Refs,
    at: i64,
    arg: i64,
    last: Option<u64>,
) {
    let size = 4 + u64::from(last.is_some());
    word(
        out,
        EVENT
            | size << 4
            | kind << 16
            | 1 << 20
            | u64::from(refs.thread) << 24
            | u64::from(refs.category) << 32
            | u64::from(refs.name) << 48,
    );
    word(out, at.cast_unsigned());
    word(out, ARG_I64 | 2 << 4 | u64::from(refs.key) << 16);
    word(out, arg.cast_unsigned());
    if let Some(w) = last {
        word(out, w);
    }
}
