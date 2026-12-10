# Stage 2: the viewer and the bench

- STATUS: OPEN
- PRIORITY: 80
- TAGS: stage

Open a snapshot in the Perfetto UI: spans nested as recorded, instants, a
counter track, the right names and durations. Spans are stored in end order,
so check that an inner span written before its outer one still nests.

make bench: one span, one instant, a snapshot of a full ring. On the Mac and
on EC2 with nice -n 19. The README gets its figures from here only.
