# Proofs built by the agents

The agent loop with a theorem as the sealed test. Each project is one theorem
about extracted code: its statement is sealed in `tests/sealed/test_proof.sh`,
the agent may write only `Proof.lean` in `src/`, and Lean is the only judge. The
proof must check against the extraction library and prove exactly the sealed
statement, with no `sorry`, no `admit` and no axiom beyond `propext`,
`Classical.choice` and `Quot.sound`. No model reviews it (`--reviewer sealed`).
A rejected attempt rewinds; an accepted proof is a verified example for the
fine-tune loop like any other.

`reference/` holds a proof of each statement, kept to show the project is
fair; the agents never see it.

```sh
export NONOS_LEAN=<the lean binary of verification/extraction/lean toolchain>
export NONOS_LEAN_PATH=$(cd verification/extraction/lean && lake env printenv LEAN_PATH)
T=<elan home>,verification/extraction/lean/.lake,verification/lean/.lake,formal/.lake   # absolute paths
forge bench-check benchmarks/proofs <scratch> --tools $T
forge bench benchmarks/proofs <runs> --tools $T --reviewer sealed --testers off \
      --approver <key> --models <list> --server <llama-server> --planner <model> --coder <prover>
```

The extraction library must be built (`lake build` in `verification/extraction/lean`) before
the box can check a proof against it. What the pilot measures, from the runs: attempts,
proofs accepted, accepted per hour of wall time, and the share of the targets closed.

The open proof targets are in `../proof-targets`; the prover is the Tide
engine DeepSeek-Prover endpoint once it exists. 01 here is a statement about the merge rule of the agent loop.
