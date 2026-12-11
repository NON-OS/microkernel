# nonos_eventlog

The NEVL event log (`abi/event_log.md`, `abi/event_log.toml`): an
append-only, SHA-256-chained record of what agents, tests, the kernel, the
model engine, builds, the wallet, the owner and peers did on one machine.
The city capsule draws it, the flight recorder replays and forks it, and the
jury checks claims against it. `no_std` with `alloc`; its one dependency is
`nonos_hash`.

## Public surface

- `LogWriter`: `new(header)`, `append(t_ms, &Event) -> seq`, `seal()`,
  `fork_from(header, Fork)`, `resume(bytes)` (checks the whole log first),
  `bytes()`, `chain()`. It seals every `SEAL_EVERY` records and refuses a
  seal, a fork or an unknown kind from a caller.
- `LogReader::new(bytes)`: the header, then an iterator of checked
  `Record`s (`head`, `body`, `event()`); `chain_so_far()`.
- `records_after(bytes, from)`: the records past a byte offset the caller
  already checked or wrote, without walking the chain again.
- `Checker::feed(log)`: checks a log arriving a piece at a time, as a
  visited the does of the city. It reads on from where it stopped and proves the
  prefix through the last seal.
- `Event`: one variant per kind in `body`, plus `Unknown` for kinds a newer
  producer added.

## Tests

- `tests/records.rs`: every kind reads back as written; one encoding per
  body; closed values, limits and unknown kinds.
- `tests/chain.rs`: seals, every byte of a sealed log flipped in turn,
  truncation, sequence and time.
- `tests/resume.rs`: a resumed writer against an unbroken one; forks;
  `records_after`, a writer reader of what it appended since.
- `tests/checker.rs`: a log fed in pieces proves exactly what a whole read
  proves; a changed byte fails and stays failed.
- `tests/spec.rs`: the code against `abi/event_log.toml`, framing, kind
  numbers, sources and the length of every body.
