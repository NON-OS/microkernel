# Task graph ABI: events

This page covers the `NTGE` v1 event records a task graph run writes.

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
nothing runs until the user has approved the sealed tests.

`tested` counts the sealed tests that bind the attempt: the ones its task
proves and every one that passed on its base tree. An attempt is green when
none of them failed: the sealed tests are the only binding gate. A tester
failing test does not stop a green attempt being reviewed and merged; it is
evidence the reviewer weighs. A fold still accepts a `red` rewind caused by
the test of a tester, so older logs replay. The rule is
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
