## Unreleased

## Release v0.1.0

- `Trace`: `begin`/`end` spans, `instant`, `counter`, each with one `i64`
  argument, in a power-of-two ring that overwrites its oldest event.
- `name`: registers a name once and returns its id.
- `snapshot`: the ring, oldest first, as Fuchsia trace format bytes, with the
  process and thread labelled from `Who`.
- `Ticks`: the clock, nanoseconds; implemented for `time_ns::Counter`.
- `make bench`: a span, an instant, a counter, each with and without the
  clock read, and a snapshot of a full ring.
- `examples/sample.rs`: writes a small trace file for a viewer.
