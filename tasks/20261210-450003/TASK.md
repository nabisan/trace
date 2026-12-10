# Stage 3: roundtrip v0.2

- STATUS: OPEN
- PRIORITY: 70
- TAGS: stage

In the probe: Traced<A: Adapter> around each layer, three points inside
Runner (timer late, strategy.step, ledger.apply), one .fxt file per period
and one at exit. The six transcripts must not change, and a traced live run
must replay to the same summary and digest. First question: why the timers of
2026-12-10 fired 50.7, 50.7 and 0.7 ms late.
