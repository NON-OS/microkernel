# city_sense

What the city senses of the machine it runs on, written as NEVL records
(`abi/event_log.md`, section 4). `no_std` with `alloc`. The capsule makes
the calls; this crate reads the bytes they return, so all of it runs on the
host under test.

- `procstat`: reads the `MkProcStat` table by offset. `tests/layout.rs`
  holds every offset to the `ProcStatHeader` of the kernel and
  `ProcStatEntry`, mounted whole.
- `attest`: reads the `MkAttestEntries` registry, 45 big-endian bytes per
  capsule.
- `watch::Watcher`: compares each look at the table with the last.
  - A process that appears is a `capsule_start`, with its measurement and
    capabilities taken from the registry when the caller holds AttestRead.
  - A process that goes is a `capsule_exit` with code -1. Only a parent
    learns how its child ended.
  - The ticks between two looks give `compute_load`.
  - The first look starts everything then running.
- `tail::Tail`: finds the new whole lines in what `MkLogTail` returns.
  - While the tail grows, the new lines are those past the last length.
  - Once it is full and sliding, the reader finds its place by the last
    kilobyte it read.
  - The first look takes nothing, so old lines are never misdated as
    happening now.
- `lines`: reads `[CAP-DENY]` and `[CAP-KILL]` lines into `refusal`
  records, and `[BOX] v=1` lines into `box_run` records. Tests check the
  format strings in the kernel and the sources of capsule_linux.
- `Sense::look`: one look. The table is read first, then the tail. A deny
  the capsule of the line is named from the table.

What it cannot see:
- refusals the serial budget dropped (8 lines per second per tag);
- the tail on a hardened image, which keeps none;
- anything at all without AttestRead, where the table other processes
  read redacted.
