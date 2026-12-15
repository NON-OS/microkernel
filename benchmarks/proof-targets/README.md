# Proof targets for the agents

The open theorem statements of `formal/proof-targets.md` as projects the agent loop works on, each in the shape of
`../proofs`: the statement sealed in `tests/sealed/test_proof.sh`, the agent
writing only `Proof.lean` in `src/`, Lean the only judge (`--reviewer sealed`), no
`sorry`, no `admit` and no axiom beyond Lean three.

These have no reference proof, so `forge bench-check` does not apply to them.
Each statement was checked to elaborate against the extraction library, and an
empty tree fails its sealed test. A statement is copied from `formal/proof-targets.md`
as written, with only the hypothesis it says to state; if that document changes
one, it is changed here the same day.

| Project | Proof target | Status |
|---|---|---|
| e3-usable-runs-touches | E3, `touches_is_overlap_or_full` | open |
| e3-usable-runs-covers | E3, `covers_is_inside_one_run` | open |

Not here yet, and why: E1 and E2 are blocked on the extraction work `formal/proof-targets.md`
names; U1 to U4 wait for the runtimes' extracted crate; F1 to F3 are in `formal/`, on Lean v4.15 rather than
the extraction v4.30, and need that project built for the box.

The prover is the Tide engine DeepSeek-Prover endpoint once it exists. A run, attempts,
proofs accepted and accepted per hour come from `forge bench` over this folder.
