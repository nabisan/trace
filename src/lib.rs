#![forbid(unsafe_code)]

mod event;
mod fxt;
mod trace;

pub use trace::{Error, Name, Start, Ticks, Trace, Who};
