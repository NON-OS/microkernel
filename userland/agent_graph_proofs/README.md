# agent_graph_proofs

Host proofs for `agent_graph`.

- Every refusal of the reader (`src/tests/refusals.txt`), each made by the smallest change to a
  good file, with the line it names and its reason; the bounds on tasks, seals, folders, names
  and the box word.
- The meaning of a file does not depend on its order or comments; every meaning changes its hash.
- The seal root, the graph hash, a tree hash and the first event link pinned against values a
  separate BLAKE3 computed from the layout the ABI writes out.
- The box of each task is the one `agentproof_policy` makes of the same `nonos-box 1` file, and its
  folder rule lets no task write any sealed test.
- Every move of the state table; every NTGE kind round-trips; every malformed body is refused;
  a log with any one byte flipped never reads back as the same log.
- Replay: a run that ships folds to `shipped`, every prefix to where the run stood; nothing
  moves before approval; no red or unapproved change merges; attempts, tokens, wall time and
  the loop guard end a task; a spend over the NOX limit of a task is never granted.
- A seeded sweep of 20,000 mutated files: each is read or refused at a line it has.

```sh
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
```
