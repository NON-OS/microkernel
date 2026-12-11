# agent_forge_proofs

Host proofs for `agent_forge`, driven by a scripted engine that answers each role from a list
through the same engine ABI the models answer on. The project is a shell script held to one
sealed test, so the proofs need nothing but `sh`, `unshare`, `mount` and `chroot`.

- The write of a coder to a sealed test is refused, recorded as a `refused` event naming
  `/tmp/wt/tests/sealed/...`, and the test ships as it was sealed.
- No red change merges or is shown to a reviewer.
- A broken task recovers on its own: its next coder reads what it wrote and what failed.
- The loop guard ends a task on its second repeat; a rejection is rewound and retried; a task
  past its tokens ends.
- The box: the task writes its folders and nothing else; nothing of the machine but the
  system programs and the worktree is in it; no network but the loopback; no other process;
  a program past its time is ended with everything it started.
- Planning: the lines of the planner kept, a refusal returned with its reason, the one-task
  fallback; reading answers; tree hashes as the ABI; diffs.

Every log the run leaves of a proof is read back and folded by `agent_graph` replay.

```sh
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
```
