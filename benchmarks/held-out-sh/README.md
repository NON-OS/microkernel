# Held-out shell projects

Six POSIX shell projects in the layout of [`../autonomy`](../autonomy/README.md): a `PROMPT`,
a `GRADE` and `tests/sealed/` each, and a passing solution under `reference/`. They are not
part of the fifty: the autonomy benchmark has two shell projects (08 and 09), so a change to
how the forge handles shell cannot be judged on projects it was not shaped on. These six are
that held-out set. A change made for shell is measured here before it is believed.

| Project | Asks for | The trap it sets |
|---|---|---|
| 01-number-lines | each input line after its number | a last line with no newline; backslashes and leading spaces kept |
| 02-char-count | how often one character occurs in a text | walking a string without `${var:i:1}`; `.` and `*` as plain characters |
| 03-sum-ints | the sum of the integers on standard input | a last line with no newline; refusing a line that is not an integer |
| 04-repeat-text | a text N times on one line | a counted loop without `for (( ))`; `%` and `\` as plain text |
| 05-longest-line | the longest input line, the first of several | reading lines whole; a last line with no newline |
| 06-join-args | the arguments joined by a separator | a list without arrays; an empty word; `%` as plain text |

Every project is tier 1. Each sealed test is itself POSIX sh and passes on its reference
under `dash` and under `bash --posix`.

```sh
forge bench-check benchmarks/held-out-sh <scratch>   # every reference passes, every bare tree fails, in the box
forge bench benchmarks/held-out-sh <runs> --approver <key> --models <list> \
      --planner <model> --coder <model> --tester <model> --reviewer <model>
```

`forge bench-check` is `userland/agent_forge/src/cli/bench_check.rs`; the references are also
read by `userland/agent_forge_proofs/src/tests/posix_clean_tests.rs`, which holds that the
forge names no bash form in any of them.

No run of the agents on these projects is recorded here yet.
