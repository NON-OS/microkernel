# NEVL v1: the event log and its replay format

NEVL is the record of what happened on one machine: what agents wrote, which
tests passed, what the kernel refused, how hard the model engine worked,
what was built, what the wallet moved, what the user approved, and who
visited. Three readers share it. The city draws it, the flight recorder
rewinds and replays it, and the jury checks claims against it. Nothing on
the screen of the city comes from anywhere else.

The byte layout and the kind registry are in [event_log.toml](event_log.toml).
`userland/nonos_eventlog` writes and reads the format. Its tests
(`tests/spec.rs`) fail when the code and the table disagree.

## 1. Shape

A log is a 32-byte header followed by records, and nothing else. All
integers are little-endian, as in the rest of the ABI.

- The header: `NEVL`, version 1, header length 32, a 16-byte `log_id` drawn
  at random when the log is created, and `start_ms`, the wall-clock
  milliseconds since the Unix epoch when it began.
- A record: a 24-byte head (`seq u64`, `t_ms u64`, `kind u16`,
  `source u16`, `len u32`) and then `len` bytes of body.
  - `seq` is 0 for the first record and goes up by one each time.
  - `t_ms` counts from `start_ms` and never goes backwards. A writer raises
    an earlier time to those of the last record, so the time of a record is when it was
    appended.
  - `source` is the high byte of the kind. Readers can filter by source without
    knowing every kind.
  - The body is the fields of the kind in order, with no padding. A text field is
    a u16 length followed by that many bytes of UTF-8, at most 1024. A flag
    is one byte, 0 or 1. A body is at most 4096 bytes.
- Readers refuse any of these, so each log has one encoding:
  - a body with bytes left over, or one cut short;
  - a flag or closed value outside its set;
  - a load above 1000 permille;
  - a source that is not that of its kind;
  - a sequence gap;
  - a time that runs back.

## 2. The chain and seals

The chain starts as `SHA-256("NONOS.eventlog.chain.v1" | header)`. Each
the whole bytes of record, head and body, then fold in:
`chain = SHA-256(chain | record)`.

Every 256 records the writer appends a seal, kind `0x0001`. Its body is
the chain just before the seal, and its time equals the record before it.
The writer also seals when asked, for example before a log is shared or
closed.

A reader recomputes the chain as it goes and refuses a seal that does not
match. A log cut anywhere therefore proves every record up to its last
seal, and nothing after it. Changing any byte before the last seal makes
the read fail. `tests/chain.rs` flips each byte of a sealed log in turn to
show it.

Callers never write seals or forks themselves. The writer refuses both.

## 3. Kinds

| Source | Range | Kinds |
|---|---|---|
| log | `0x00xx` | `seal` 0x0001, `fork` 0x0002 |
| agent | `0x01xx` | `task_open` 0x0101, `task_close` 0x0102, `edit` 0x0103 |
| test | `0x02xx` | `test_run` 0x0201, `test_sealed` 0x0202 |
| kernel | `0x03xx` | `refusal` 0x0301, `capsule_start` 0x0302, `capsule_exit` 0x0303, `box_run` 0x0304, `compute_load` 0x0305 |
| engine | `0x04xx` | `engine_stats` 0x0401, `engine_wave` 0x0402, `engine_replay` 0x0403, `engine_agent` 0x0404 |
| build | `0x05xx` | `build_done` 0x0501, `receipt` 0x0502 |
| wallet | `0x06xx` | `wallet` 0x0601 |
| owner | `0x07xx` | `permission` 0x0701, `sealed_approval` 0x0702, `command` 0x0703 |
| peer | `0x08xx` | `peer_visit` 0x0801, `message` 0x0802 |

The fields of each kind are listed in the table. How the readers treat kinds:

- A published number is never reused or changed.
- A producer adds a kind by taking the next number in its source range
  and adding it to the table.
- A v1 reader that meets a kind it does not know keeps the record whole as
  unknown and folds it into the chain. A newer producer never breaks an
  older city.
- The log source is closed. An unknown `0x00xx` kind is refused, because a
  new log kind needs a new version.

Hashes stand in for anything large or private:

- an artifact or receipt is its SHA-256;
- a peer is the SHA-256 of its Nym address;
- a sealed suite is the SHA-256 of its bytes.

A juror asks the user for the thing by its hash and checks it.

## 4. Where each kind comes from today

The kernel pushes nothing. Every kernel kind is produced by `city_sense`
polling the kernel and comparing successive readings.

| Kind | Real source now |
|---|---|
| `refusal` | `[CAP-DENY] pid= syscall=Name(nr)` and `[CAP-KILL] pid= capsule= syscall=Name(0x..)` lines read through `MkLogTail` (AttestRead; only on builds with `nonos-log-tail` or `capsule-serial-debug`). The capsule name comes from the kill line, or from `MkProcStat` for a deny. |
| `capsule_start`, `capsule_exit` | Differences between successive `MkProcStat` readings (valid token). The measurement comes from `MkAttestEntries` (AttestRead). An exit code is known only for the children of the producer (`MkWait`). Otherwise it is recorded as -1. |
| `box_run` | The `[BOX] v=1` report line (`capsule_linux/src/linux/boxed/line.rs`) read through `MkLogTail`, and the agent forge for each tested attempt. |
| `compute_load` | `run_ticks` and `mem_kb` summed across `MkProcStat` readings. |
| `task_open`, `task_close` | The agent forge (`userland/agent_forge/src/nevl/mirror.rs`), from its task graph events. `city_feed` also writes them on a host, one task per commit. |
| `edit` | `city_feed` on a host: one per file per commit, the author of the commit as agent (`city_feed/src/git.rs`, `tree.rs`). |
| `test_sealed` | The agent forge, when the suites of a task graph are sealed. `digest` is the seal root the approval covers of the user. The town hall lists the suites with no `sealed_approval` yet. |
| `test_run`, `build_done` | The agent forge (`userland/agent_forge`); `city_feed` also writes `test_run` from cargo test output. A `test_run` is one per the sealed tests of the attempt, and one for those of the tester. A `build_done` is one per test file the box builds before it runs: the task, whether it built, how long the compiler ran, the SHA-256 of what it made as the artifact (Python marshalled code), the SHA-256 of the source as the receipt, and `c`, `rust` or `python` as the target. The shipped package writes one more, with task `0xFFFFFFFF`, the SHA-256 of the manifest, the NTGE log SHA-256 and the project name. |
| `receipt` | A receipt the city is handed for a program (`receipt_chain.md`), named by its id `L7`, with the ELF BLAKE3 and the admission kind byte exactly as link 5 carries it. The city draws a seal only for a receipt whose every link the NOX receipt checker passes, and draws kind 4 plainly, as a local build. No component writes it. |
| `engine_stats` | The Tide engine, one per model a stats window (a second): the share of the window it ran waves, the tokens it made a second, the context its sessions hold, its memory and the name of the model. engine.tide writes it as a `[TIDE] nevl` kernel log line. |
| `engine_wave` | The Tide engine, one per wave it runs: tokens over waves is the gate tokens per wave. engine.tide writes it as a `[TIDE] nevl` kernel log line, as it writes `engine_stats`. |
| `engine_replay` | The Tide engine, one per inference record a jury re-runs (proof by re-execution, not a zero-knowledge proof): matched over all is the determinism rate. `record` is the digest of the record, BLAKE3 under `NONOS.engine.inference.v1` (`abi/engine.toml`), not a SHA-256. |
| `engine_agent` | The Tide engine, beside each `engine_stats`: one for every session alive on the model, with the wave the window ended at, its latest request, the tokens that request has made, the wave that made its latest, its tokens a second over the window, its priority and whether it is running, idle or asleep. At most 128 a model a window (the largest class agents), the lowest sessions first, so the city sees each agent live at a bounded rate. |
| `wallet` | The agent forge, one per payment the keyring granted an agent (`agent_forge/src/nevl/mirror.rs`). The NOX wallet capsule writes none. |
| `permission`, `sealed_approval`, `command` | the input of the user at the town hall, written by the city at each of the actions of the user. |
| `peer_visit`, `message` | The city capsule, from the notes `city_agora` returns for visits and messages over Nym (`capsule_city/src/city/agora/notes.rs`). |

## 5. Replay, rewind and fork

The state of the city is a pure function of the records of a log, folded in order.
Replaying a log through record `n` always draws the same city. Rewind is
replay to an earlier `seq`.

The recorder may cache folded states to make seeking fast. A cached state
is derived from the log and never written into it.

A fork is a new log with its own `log_id`. Its first record is `fork`
(0x0002) and names three things:

- the parent `log_id`;
- `parent_seq`, the last parent record the fork keeps;
- `parent_chain`, the chain of the parent just after that record.

To replay a fork:

1. Read the parent through `parent_seq`.
2. Check that its chain equals `parent_chain`.
3. Continue with the records of the fork.

A fork can appear only as record 0. A fork whose parent is not at hand is
still a valid log. It just cannot be replayed from the start.

## 6. What a jury checks

A claim such as "the tests of this city passed at seq 812" is checked like this:

1. Take the log through a seal at or after 812.
2. Read it with a v1 reader. Every check in sections 1 and 2 must hold.
3. Read record 812.
4. Ask for anything the record names by hash and compare its SHA-256.

A log shows what its writer recorded and in what order. It does not prove
that the writer recorded everything. Where the facts of each kind come from is
section 4.
