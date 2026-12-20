# Task graph ABI: the file, hashes and states

This page covers the `nonos-taskgraph 1` file, the hashes over it, and the
states a task moves through.

## 2. The file: `nonos-taskgraph 1`

Lines of words separated by single spaces. Printable ASCII, spaces and
newlines; at most 65536 bytes; a tab or carriage return is refused. Blank lines
and lines whose first word starts with `#` are skipped. Every other line is
read or refused with its number, never skipped. The first line read is
`nonos-taskgraph 1`.

| line | meaning | limits |
|---|---|---|
| `project <name>` | the name of the project | once; `[a-z0-9-]`, 1 to 64 |
| `prompt <hex>` | BLAKE3 of the prompt of the user, as UTF-8 bytes | once; 64 lower-case hex |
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

- seal root = BLAKE3(`NONOS.taskgraph.seal.v1` | for each seal in path
  byte order: `u16` path length | path | file hash). This is what the user
  approves: their one approval covers exactly these test bytes.
- graph hash = BLAKE3(`NONOS.taskgraph.graph.v1` | canonical bytes). The
  canonical bytes (`agent_graph::encode`) are the meaning of the file with its order
  and comments gone: the header, the project, the prompt hash, the seal root,
  the roles in the order above, the budget in the order above, then each task
  in id byte order with its sorted dependencies, sorted folders, sorted proved
  paths and its four limits. Two files with one meaning have one hash.
- tree hash = BLAKE3(`NONOS.taskgraph.tree.v1` | for each regular file in
  path byte order: `u16` path length | path | BLAKE3 of its bytes). The state
  of a worktree; empty folders are not part of it.
- box word of a task: `allow:/tmp/wt/<folder>,...` over its sorted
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
spent. The loop guard: an attempt whose diff hash equals the diff of an
earlier failed attempt of the same task from the same base tree is a repeat; a
second repeat ends the task `exhausted`.

The project is `shipped` when every task merged and every sealed test passes
on the final tree; `stopped` when any task ended `exhausted` or `blocked`.
