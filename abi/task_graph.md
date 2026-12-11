# Task graph ABI, version 1

The contract between the agent that plans a project, the agents that build it,
the kernel box that holds each of them, the flight recorder that keeps what
happened, and the city that draws it. A task graph is a text file a person can
read in one sitting and a planner model can write; its meaning is one canonical
byte string, and its hash is the name every receipt, event and package uses
for it. The reader and the folds below are `userland/agent_graph`; its proofs
are `userland/agent_graph_proofs`.

## 1. The rule it exists for

Tests are the specification. The acceptance tests of a project are written before
any code, hashed into the graph, and approved once by the owner. From then on
no coding agent can change them: each task runs in a box whose writable
folders are named in the graph, and the graph is refused if any of those
folders holds a sealed test. A change merges only when every sealed test it
must prove passes, no sealed test that passed before it fails after it, and a
reviewer approved its diff. A project ships only when every sealed test passes.

## 2. The file: `nonos-taskgraph 1`

Lines of words separated by single spaces. Printable ASCII, spaces and
newlines; at most 65536 bytes; a tab or carriage return is refused. Blank lines
and lines whose first word starts with `#` are skipped. Every other line is
read or refused with its number, never skipped. The first line read is
`nonos-taskgraph 1`.

| line | meaning | limits |
|---|---|---|
| `project <name>` | the name of the project | once; `[a-z0-9-]`, 1 to 64 |
| `prompt <hex>` | BLAKE3 of the prompt of the owner, as UTF-8 bytes | once; 64 lower-case hex |
| `seal <path> <hex>` | a sealed test: its path in the worktree and the BLAKE3 of its bytes | 1 to 256; each path once |
| `role <role> <model>` | the engine model a role runs | `planner`, `coder`, `tester`, `reviewer`, each once, all four; model `[a-z0-9.-]`, 1 to 64 |
| `budget <unit> <n>` | the whole allowance of the project | `nox`, `tokens`, `wall`, `attempts`, each once, all four |
| `task <id> <title>` | a task | 1 to 512; id `[a-z0-9-]`, 1 to 32, unique; title the rest of the line, 1 to 120 bytes |
| `after <id> <dep>` | `id` starts only once `dep` merged | each pair once |
| `writes <id> <path>` | a folder the task may write in, or one file it may write | 1 to 8 per task |
| `proves <id> <path>` | a sealed test the task must turn green | any number per task |
| `limit <id> <unit> <n>` | the allowance of the task | all four units, each once per task |

A path or folder is relative to the worktree root: printable ASCII with no
space, no empty, `.` or `..` part, no leading or trailing `/`, at most 200
bytes. `wall` is in seconds, `tokens` counts engine tokens in and out,
`attempts` counts builds, and `nox` is in the smallest NOX unit. A number is
decimal, without sign or leading zero, at most 2^63 - 1.

A file is refused, with the reason, when:

- a task, dependency or `proves` path names something the file does not define;
- the `after` edges have a cycle;
- a `writes` folder of any task is a sealed path, or holds one, or lies inside
  one (the sealed tests are outside every box writable folders);
- a sealed test is proved by no task;
- the limit of a task in any unit is over the project budget in that unit, or the
  tasks' `nox` limits together are over the project `nox` budget (every NOX a
  run may spend is committed before it starts).

## 3. Hashes

All BLAKE3-256. `|` is concatenation; `u16`, `u32`, `u64` are big-endian.

- **seal root** = BLAKE3(`NONOS.taskgraph.seal.v1` | for each seal in path
  byte order: `u16` path length | path | file hash). This is what the owner
  approves: their one approval covers exactly these test bytes.
- **graph hash** = BLAKE3(`NONOS.taskgraph.graph.v1` | canonical bytes). The
  canonical bytes (`agent_graph::encode`) are the meaning of the file with its order
  and comments gone: the header, the project, the prompt hash, the seal root,
  the roles in the order above, the budget in the order above, then each task
  in id byte order with its sorted dependencies, sorted folders, sorted proved
  paths and its four limits. Two files with one meaning have one hash.
- **tree hash** = BLAKE3(`NONOS.taskgraph.tree.v1` | for each regular file in
  path byte order: `u16` path length | path | BLAKE3 of its bytes). The state
  of a worktree; empty folders are not part of it.
- **box word** of a task: `allow:/tmp/wt/<folder>,...` over its sorted
  folders, read by `capsule_linux` folder rule
  (`userland/capsule_linux/src/linux/boxed/folders.rs`), with its box hash from
  `userland/capsule_linux/src/linux/boxed/hash.rs`. The worktree is mounted at
  `/tmp/wt` in the box. No box names a destination: every task is offline.

## 4. States

| state | meaning | leaves to |
|---|---|---|
| `pending` | a dependency has not merged | `ready`, `blocked` |
| `ready` | every dependency merged; waiting for a coder | `building` |
| `building` | attempt *n* is writing in its worktree | `testing`, `rewound`, `exhausted` |
| `testing` | the sealed and the testers' tests run on its tree | `reviewing`, `rewound`, `exhausted` |
| `reviewing` | a reviewer reads its diff | `merged`, `rewound`, `exhausted` |
| `rewound` | its worktree was put back to its last green tree | `ready`, `exhausted` |
| `merged` | its tree is the new green tree of the project | final |
| `exhausted` | an allowance ran out, or the loop guard stopped it | final |
| `blocked` | a dependency ended `exhausted` or `blocked` | final |

Any other move is refused and is not an event. A task is `rewound` when its
tests are red, its reviewer rejects it, or its attempt wrote outside its
folders; it is `exhausted` when its `attempts`, `tokens`, `wall` or `nox` are
spent. The **loop guard**: an attempt whose diff hash equals the diff of an
earlier failed attempt of the same task from the same base tree is a repeat; a
second repeat ends the task `exhausted`.

The project is `shipped` when every task merged and every sealed test passes
on the final tree; `stopped` when any task ended `exhausted` or `blocked`.

## 5. Events: `NTGE` v1

What the flight recorder keeps. Each record:

```
seq u64 | prev [32] | kind u8 | task u16 | attempt u16 | len u16 | body [len]
```

`task` is the index of the task in id byte order, `0xFFFF` for the project.
`prev` is the link of the previous record, and the first record `prev` is the
graph hash; the link of a record is BLAKE3(`NONOS.taskgraph.event.v1` | its bytes).
`seq` starts at 0 and steps by one. A reader refuses a gap, a wrong `prev`,
an unknown kind, a body of the wrong length, or a move section 4 refuses.
Replay is the fold: the state of every task, and the green tree of the project, at
any `seq` is a pure function of the graph and the records up to it.

| kind | name | body |
|---|---|---|
| 1 | `sealed` | seal root [32] |
| 2 | `approved` | seal root [32], approver key [32] |
| 3 | `ready` | (empty) |
| 4 | `attempt` | base tree [32], box hash [32] |
| 5 | `refused` | what u8 (1 write, 2 network, 3 exec, 4 other), path (rest of body, at most 255) |
| 6 | `tested` | tree [32], sealed passed u16, sealed failed u16, added passed u16, added failed u16 |
| 7 | `reviewed` | diff [32], verdict u8 (1 approve, 2 reject) |
| 8 | `merged` | tree [32] |
| 9 | `rewound` | tree [32], why u8 (1 red, 2 rejected, 3 outside, 4 stuck) |
| 10 | `repeat` | diff [32] |
| 11 | `exhausted` | unit u8 (1 nox, 2 tokens, 3 wall, 4 attempts, 5 loop) |
| 12 | `blocked` | dependency u16 |
| 13 | `spend` | amount u64, recipient [32], granted u8 (1 granted, 2 refused) |
| 14 | `used` | tokens u64, wall ms u64 |
| 15 | `example` | example hash [32] |
| 16 | `shipped` | tree [32], package [32] |

A `spend` records a payment an agent asked for and the answer of the keyring to
it. The recipient is the 20-byte address as the chain writes it in a word:
twelve zero bytes, then the address. An amount past `u64` is recorded as
`u64::MAX` and is never granted, being past any limit. The keyring knows a
the agent of task as BLAKE3(`NONOS.forge.agent.v1` | graph hash | task `u16`).

`approved` must follow `sealed`, and no task event comes before `approved`:
nothing runs until the owner has approved the sealed tests.

`tested` counts the sealed tests that bind the attempt: the ones its task
proves and every one that passed on its base tree. An attempt is green when
none of them failed: the sealed tests are the only binding gate. A tester
failing test does not stop a green attempt being reviewed and merged; it is
evidence the reviewer weighs, and it may still be the cause of a `red`
rewind, which a log made before this rule shows. (Since the first
benchmark, a fold now reviews a green attempt whatever its
testers' tests did; every earlier log still replays.) The rule is
`agent_graph::rules::may_merge`, which the forge runs and the Lean proofs in
`verification/extraction` are about. Since every sealed test is
some task to prove, and each merge keeps every test that passed before it,
the tree is green on every sealed test once every task merged.

A fold refuses a record that claims what the state of the run does not bear out:

- an `attempt` that is not the task next, not from the green tree of the project,
  not in the box hash of the task, or past its `attempts` limit;
- a `reviewed` of an attempt that is not green, a `merged` of any tree but the
  tested one or of one the reviewer rejected;
- a `rewound` whose tree is not the base of the attempt, or whose cause the run does
  not show (`red` needs a red `tested`, `rejected` a rejection);
- an `exhausted` naming a unit the task has not used up, or the loop guard
  before the second `repeat`; once a task has gone past its `nox`, `tokens` or
  `wall` limit, `exhausted` is the only move left to it;
- a granted `spend` that would take the task past its `nox` limit;
- a `blocked` naming anything but a dependency that ended without merging;
- `shipped` before every task merged, or of any tree but the green one.

A run interrupted part way (the machine went down, the forge was killed) is
taken up from this log, with no new record kind. Its records are replayed; a
last record cut short by the interruption is dropped, and a log the fold
refuses is not resumed. An attempt the run stopped in, `building`, `testing`
or `reviewing`, is rewound to its base as `stuck` (4), and its task goes on
from the next attempt within the same limits, so the stopped attempt counts
against the task `attempts`; a task stopped `ready` goes on with the
attempt it was ready for. What the coder was told after the last failed attempt of the task is kept in the folder of the run (`told/<task>.txt`, not part of
this ABI) and told again to the next attempt. The NEVL log goes on in the same log, its
chain rebuilt from its records.

## 6. What this does not claim

The graph is not signed: the approval of the owner is the `approved` event, whose
signature is carried by the receipt that ships the project, not by this file.
The counts in `refused` are what the box reported for the attempt.
