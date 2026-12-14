# agent_forge

The agents that build a project from its sealed tests, offline, on the task graph of
`abi/task_graph.md`.

- `forge/`: a run. The tasks of the planner are composed into a graph and read back by
  `agent_graph`; the user approval of the seal root starts it; each task gets a worktree
  from the green tree and a coder; the files of the coder are written only where the task box
  lets them be, and each refused write is a `refused` event; the sealed tests that bind it
  and the extra tests of a tester run in the box; a green change goes to a reviewer; an approved
  one merges. A failure rewinds the task with what failed; a repeated failure is caught by
  the loop guard; tokens, wall time and attempts end a task. Every event is applied to
  `agent_graph` replay before it is written (`recorder.rs`), so the log of a run always replays.
- `jail/`: the box of the host. New user, mount, network and pid namespaces and a root holding
  the program folders of only the system, read-only, and the worktree at `/tmp/wt`, read-only
  but for the folders of the task: the same shape as `linux --box allow:/tmp/wt/...` on NØNOS.
  A box holds at most 4096 tasks (`jail/cap.rs`): RLIMIT_NPROC set inside its user namespace
  for a forge run as an ordinary user, a pids cgroup of its own for a forge run as root, which
  the kernel exempts from RLIMIT_NPROC; as root with no pids cgroup to make, no box runs.
- `engine/`: the engine trait the roles are asked through, and two engines behind it: Tide,
  the NONOS engine (`abi/engine.toml`), in process, each question a deterministic session whose
  receipt digest the run keeps in `talk/`, its text turned into tokens by `agent_tokens`; and
  the server of llama.cpp on the loopback. A models line `<name> tide <gguf>` puts a model on Tide.
- `agents/`: what each role is told, and how its answer is read.
- `tree/`, `check/`: worktrees, their hashes and diffs; running test files.

```sh
cargo build --release --locked
forge seal <project>                       # the seal root, for the user to approve
forge run <project> <run> --approve <root> --approver <key> \
      --models <name-and-file list> --server <llama-server>
forge replay <run> [--events on]           # the log, checked and folded
```

A project is a folder with its prompt in `PROMPT` and its sealed tests in `tests/sealed/`.
A run leaves `graph.txt`, `log.ntge`, `log.nevl` (the same run in NEVL v1, `abi/event_log.md`, for the city, the flight recorder and the jury; `nevl/`), every exchange with a model in `talk/`, each attempt
worktree in `wt/`, the verified examples in `examples/` and, when it ships, `package/`.

The proofs are in `../agent_forge_proofs`.
