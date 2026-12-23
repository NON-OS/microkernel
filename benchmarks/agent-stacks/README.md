# Other agent stacks on the autonomy benchmark

The method and the harness of the CMP-AGT row of the 0.9.4 release table:
another agent stack given the projects of [`../autonomy`](../autonomy/README.md)
with the same model and model server the forge uses, and graded by the same
grader, so its rate can be read against the rate of the forge.

## How it works

`fetch_pins.sh` fetches what a run needs and refuses any byte that differs
from its pin, all three taken on 2026-12-21:

- the model the forge asks on the 4 GB class
  ([`abi/engine.toml:384`](../../abi/engine.toml#L384 "coder-1.5b")),
  Qwen2.5-Coder 1.5B Instruct Q4_K_M, at the sha256 the tree pins
  ([`userland/capsule_linux/src/linux/file/models/pinned_coder.rs:40`](../../userland/capsule_linux/src/linux/file/models/pinned_coder.rs#L40 "coder-1.5b"),
  [`benchmarks/agent-stacks/fetch_pins.sh:31`](fetch_pins.sh#L31 "model_sha")),
  which the Qwen release publishes as the same sum;
- llama.cpp at the commit `tools/nix/sources.txt` pins
  ([`benchmarks/agent-stacks/fetch_pins.sh:34`](fetch_pins.sh#L34 "llama")),
  whose `llama-server` serves the model;
- Goose 1.64.0, the stack compared: open source, offline against a local
  server, no account. Its release publishes no sum, so its pin is the
  sha256 of the file as fetched
  ([`benchmarks/agent-stacks/fetch_pins.sh:33`](fetch_pins.sh#L33 "goose_sha")).

`run.py` builds `llama-server` without its web UI, which is fetched from
outside the pins, and builds `forge` from the tree
([`benchmarks/agent-stacks/run.py:43`](run.py#L43 "build")). For each
project, Goose runs headless in an empty tree with a home of its own, given
the prompt alone, never the sealed tests
([`benchmarks/agent-stacks/stack.py:54`](stack.py#L54 "run")). It reaches
the model as an OpenAI-compatible provider on the loopback with a
placeholder key the server never reads
([`benchmarks/agent-stacks/stack.py:28`](stack.py#L28 "PLACEHOLDER")).

The trees are graded by `forge bench-check`, the grader the forge itself
faces: each project laid out with its prompt, grade and sealed tests, and
the tree Goose wrote as its reference
([`benchmarks/agent-stacks/grade.py:52`](grade.py#L52 "layout")). A
project counts when that tree passes every sealed test in the box
([`benchmarks/agent-stacks/grade.py:65`](grade.py#L65 "verdicts")).
`summary.md` gives the rate per tier and in all, and the median seconds a
project took
([`benchmarks/agent-stacks/grade.py:71`](grade.py#L71 "table")).

## Limits

- One stack so far. A stack that needs a hosted service or a key is out by
  the method; another offline stack takes a `stack.py` of its own.
- Goose acts through tool calls. A model that writes its tool call as text
  instead, as the 1.5B model did on `01-roman-numerals` in the first run
  (2026-12-21), writes no file, and the project fails. That is a result of
  the stack with that model, and the table records it.
- The forge side of the row is `forge bench` on the same suite, server and
  model; this harness does not run it.
- The builds and the model server take at most 8 cores, `--threads`, and
  the summary names it; the forge side is read beside the same count.
- Fifty projects of up to 30 minutes each can take a day. A run under a
  time cap takes one tier at a time with `--tier N` and an `--out` of its
  own, and `merge.py OUT_T1 ... OUT_T5` joins them into the table of one
  run, refusing runs whose settings differ. A project name the
  benchmark lacks stops the run, so a typo never shrinks it.

## Check it yourself

Each rule of the grading and the merge (`mutants.json`) is broken in turn
in a copy of the directory, and the tests must fail every time;
`test_mutants.py` runs them.

```sh
python3 -m unittest discover -s benchmarks/agent-stacks -p 'test_*.py'
bash benchmarks/agent-stacks/fetch_pins.sh <pins>
python3 benchmarks/agent-stacks/run.py --pins <pins>
cat target/agent-stacks/summary.md
```
