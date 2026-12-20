# nonos_eventlog fuzz

A cargo-fuzz target for the readers in [nonos_eventlog](../README.md) of an event log read back from
disk, in the format [abi/event_log.md](../../../abi/event_log.md) names
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_eventlog")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`log_read`](fuzz_targets/log_read.rs#L97 "fuzz_target") | Records taken run in sequence and time, every known event writes back to its body, and the checker proves exactly what the reader seals, fed whole or in two parts. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first byte shapes the rest ([`log_read.rs:33`](fuzz_targets/log_read.rs#L33 "fn shape")).
It can write a well formed header in front, renumber the record heads in order with times that
never go back, and append a seal over the chain of the records before it. That way mutations
reach the sequence, time and seal checks behind the header and the length checks.

Then the log is read two ways:

- **[`LogReader`](../src/reader.rs#L48 "pub fn new"):** a record taken has the next sequence
  number ([`log_read.rs:78`](fuzz_targets/log_read.rs#L78 "out of sequence")). A known event,
  read with [`Event::decode`](../src/event.rs#L93 "pub fn decode"), writes back the same
  bytes ([`log_read.rs:88`](fuzz_targets/log_read.rs#L88 "writes back different")).
- **[`Checker::feed`](../src/checker.rs#L52 "pub fn feed"):** fed the whole log, it proves the
  records and bytes up to the last seal the reader took
  ([`log_read.rs:102`](fuzz_targets/log_read.rs#L102 "disagree")). Fed a prefix first and then
  the whole log, it proves what it proves when fed the whole log at once
  ([`log_read.rs:108`](fuzz_targets/log_read.rs#L108 "two parts")).

## Limits

- The writer is reached only through the seal the target appends. It is not fuzzed as a writer
  of arbitrary events.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_eventlog/fuzz
cargo +nightly-2026-01-16 fuzz run log_read -- -max_total_time=1800
```
