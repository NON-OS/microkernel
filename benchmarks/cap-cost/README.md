# Capability call cost, before and after

The host cost of the capability calls the kernel makes around its core,
timed over the core as it was before a change and as it is after it, on one
machine, one build after the other. It is a host figure: no trap, no lock, no
scheduler and no wake are timed, and they are the same in both builds. It
ranks the change; it is not a time on a booted NONOS.

```
python3 benchmarks/cap-cost/run.py [--before REV] [--after REV] [--runs 31] [--no-pin]
python3 -m unittest benchmarks/cap-cost/test_run.py
```

For each commit `run.py` takes `src/capabilities/core` out of git into
`target/cap-cost/<build>/core`, puts a copy of `cap_cost.rs` beside it and
builds it with `rustc` (opt-level 3, one codegen unit). Over the core after
the change each round is the call as the kernel wrappers
(`src/capabilities/calls.rs`, `src/capabilities/held.rs`) make it now; the
before build, with `--cfg cap_cost_before`, makes each round as they made it
then. The two binaries run in turn, pinned to CPU 0, 31 times each by
default. Every outcome is checked, so a refused step is never timed as a fast
one. Each case is 31 repeats of 100 000 rounds; a run gives the median and
p90 of a round, and the table gives the fastest and the median p50 over the
runs of each build, and the change in each.

| Case | One round |
|---|---|
| ipc call and reply | a server receive, a client call, the server poll and reply, the client poll |
| identify a held handle | the kind, rights and badge at a handle, two handles in turn |
| make an endpoint and delete it | the make of `calls.rs` and the delete of `held.rs` |
| signal then a wait that takes it | a signal, one pass of the wait loop of `calls.rs`, the unlisting |
| wait listed, signal, wait again | a wait that finds nothing and is listed, the signal that wakes it, the wait that takes the bits |

## Recorded

Machine: Intel Xeon Processor at 2.10 GHz, 4 CPUs, a shared virtual machine,
Linux 6.18, rustc 1.94.0 nightly, pinned to CPU 0, 31 runs of each build.
Before: the core at `c25febaa48`, the commit before the core was given room
ahead of its allocations. After: the core at `f0f22bbdb4`. Between them the
core gained `room.rs` and `look.rs` and changed in no other file.

| Case | Before p50 ns, fastest / median | After p50 ns, fastest / median | Change, fastest | Change, median |
|---|---|---|---|---|
| ipc call and reply | 53 / 54 | 53 / 54 | +0 ns (+0%) | +0 ns (+0%) |
| identify a held handle | 6 / 6 | 6 / 6 | +0 ns (+0%) | +0 ns (+0%) |
| make an endpoint and delete it | 60 / 61 | 93 / 96 | +33 ns (+55%) | +35 ns (+57%) |
| signal then a wait that takes it | 25 / 25 | 48 / 48 | +23 ns (+92%) | +23 ns (+92%) |
| wait listed, signal, wait again | 66 / 67 | 87 / 88 | +21 ns (+32%) | +21 ns (+31%) |

A second run of 31 each gave the same figures to within 2 ns.

An endpoint call and identify cost what they did: send, receive and reply
take no room, and identify through `core/look.rs` reads the slot as the old
body of `held.rs` did. Two cases gained an allocation a round: a delete
allocates and frees the list of the threads it could wake (`room_woken`), and
a wait after a signal reserves the waiter list again, since the signal took
the list with its room (`take_note` in `core/waits.rs`). Counted with an
allocator that counts, the make and delete round went from 0.02 to 1.03
allocations and the signal and wait round from 0 to 1. The listed round makes
2 in both, so its change is the room checks of its two waits alone.
