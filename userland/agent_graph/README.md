# agent_graph

The task graph the agents are held to, as `abi/task_graph.md` defines it.

- `text/`: the `nonos-taskgraph 1` reader. Every line it does not know is refused with its
  number, and so is a graph whose `after` lines make a cycle, whose tasks may write a folder
  holding a sealed test, whose sealed tests are not all some task to prove, or whose tasks'
  limits are over the budget of the project.
- `encode.rs`, `hash.rs`: the canonical bytes and the four hashes (seal root, graph, tree,
  event link).
- `boxed.rs`: the box a task runs in, its word, its policy and its hash, made by
  `agentproof_policy` from the box files of capsule_linux; the folder rule is never restated.
- `state.rs`: a task states and the moves between them.
- `event/`: the NTGE v1 records and the chain that links them.
- `replay/`: the fold of a graph and its records into where the project stands, refusing any
  record whose move the ABI does not allow.

`no_std` with `alloc`. Host only for now.

```sh
cargo build --release --locked
cargo clippy --all-targets --locked -- -D warnings
```

The proofs are in `../agent_graph_proofs`.
