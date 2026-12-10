mod cases;
mod reader;

use cases::{bytes, clock, empty, events, labels, setup, strange_name, wraps};

expect_test::main!(
    setup,
    events,
    wraps,
    empty,
    bytes,
    labels,
    strange_name,
    clock
);
