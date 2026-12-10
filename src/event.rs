#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Span,
    Instant,
    Counter,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Event {
    pub(crate) at: i64,
    pub(crate) dur: i64,
    pub(crate) arg: i64,
    pub(crate) name: u16,
    pub(crate) kind: Kind,
}

impl Event {
    pub(crate) const EMPTY: Event = Event {
        at: 0,
        dur: 0,
        arg: 0,
        name: 0,
        kind: Kind::Instant,
    };
}

const _: () = assert!(size_of::<Event>() == 32);
