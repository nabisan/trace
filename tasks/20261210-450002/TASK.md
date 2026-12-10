# Stage 2: the viewer and the bench

- STATUS: CLOSED
- PRIORITY: 80
- TAGS: stage

Open a snapshot in the Perfetto UI: spans nested as recorded, instants, a
counter track, the right names and durations. Spans are stored in end order,
so check that an inner span written before its outer one still nests.

make bench: one span, one instant, a snapshot of a full ring. On the Mac and
on EC2 with nice -n 19. The README gets its figures from here only.

## Viewer, 2026-12-10

examples/sample.rs loaded into ui.perfetto.dev and read back through the
trace engine. 21 slices: 20 spans and 1 instant. paper.frame sits under
runner.frame, feed.frame under paper.frame, strategy.step under runner.frame,
though each inner span is written before its outer one. Start and duration
match the scripted clock to the nanosecond, for example runner.frame 930000
for 70000 and feed.frame 933000 for 40000. The instant has duration 0 and
arg 50700000. The counter track holds 10, 20, 30, 40, 50. Thread loop,
process sample, category trace.

The viewer names a counter track name:arg:id, so the track reads
inputs:value:10. The sample later gained a second counter, orders; that
version was not opened in the viewer.

## Bench, 2026-12-10

Two runs on each machine.

|                                 | Apple M4        | Xeon 8488C      |
|---------------------------------+-----------------+-----------------|
| clock read                      | 28.09, 27.19 ns | 36.64, 33.19 ns |
| span, begin + end               | 56.35, 56.25 ns | 65.36, 63.31 ns |
| instant                         | 27.91, 27.87 ns | 33.00, 33.45 ns |
| counter                         | 27.91, 27.83 ns | 36.34, 35.54 ns |
| span, clock taken out           | 2.71, 2.72 ns   | 4.06, 3.47 ns   |
| instant, clock taken out        | 2.12, 2.11 ns   | 3.83, 2.94 ns   |
| snapshot, 65,536 events         | 376.0, 372.6 us | 605.5, 545.5 us |

The Xeon is gt-algo, an m7i-flex.xlarge, at nice -n 19 with a load average
of 5.8 to 6.5 on 4 vCPUs. The clock read is nearly all of the cost; the ring
write is a few nanoseconds.
