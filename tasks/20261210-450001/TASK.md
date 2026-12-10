# Stage 1: ring, names, events, snapshot

- STATUS: CLOSED
- PRIORITY: 90
- TAGS: stage

Eight transcripts on a scripted clock. A reader in tests/, written from the
format page, lists every record of a snapshot; one small snapshot is kept as
hex words.

Changed from the design page: Ticks has no per_second, ticks are nanoseconds;
Error has a third case, Name, for an empty or oversized name; a process or
thread label is cut at 255 bytes.
