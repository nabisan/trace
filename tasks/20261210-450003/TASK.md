# Stage 3: roundtrip v0.2

- STATUS: CLOSED
- PRIORITY: 70
- TAGS: stage

In the probe: Traced<A: Adapter> around each layer, three points inside
Runner (timer late, strategy.step, ledger.apply), one .fxt file per period
and one at exit. The six transcripts must not change, and a traced live run
must replay to the same summary and digest. First question: why the timers of
2026-12-10 fired 50.7, 50.7 and 0.7 ms late.

Done in roundtrip, its task 20261210-440005. Upstox, 2026-12-10, live 1000 s
with the 300 s period: four files, the replay prints the same summary and
digest, and the six transcripts are unchanged. The ring of 65,536 events held
the whole run, 19,684 events.

The answer: the loop was asleep. Before each late timer the trace shows no
adapter call for 100 to 200 ms. async_unix does not arm its kernel timer
again after a wake that comes just before the alarm is due, so the alarm
waits one max_wait, 50 ms. Its task 20261210-460001 has the measurements.

The files were read with a script, not opened in the viewer.
