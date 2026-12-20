# The autonomy benchmark: bench8

This page gives the bench8 run, measured at 10 of 50.

## bench8: 10 of 50 (20.0%), measured

| tier | autonomous |
|---|---|
| 1 | 7 of 10 |
| 2 | 3 of 10 |
| 3 | 0 of 10 |
| 4 | 0 of 10 |
| 5 | 0 of 10 |

bench8 ran all 50 projects to the end, offline, with DeepSeek Coder 6.7B planning and reviewing,
Qwen2.5 Coder 7B coding and Qwen3 1.7B testing (Q4_K_M and Q8_0 files through llama.cpp
server, context 6144), on a 4-core Intel Xeon at 2.30 GHz with no GPU. Projects 01 to 14 ran on one
build and 15 to 50 on a build with the file-writes fix; the run stopped twice and
the run was resumed from its logs both times (16-dotted-path lost an attempt to the second). The
the plan of the planner was used in 48 of 50 projects; 456,909 tokens in all. Command:

```
forge bench benchmarks/autonomy <runs> --resume on --context 6144 --approver <key> \
  --models <models file> --server llama-server \
  --planner deepseek-coder-6.7b --coder qwen2.5-coder-7b --tester qwen3-1.7b --reviewer deepseek-coder-6.7b
```

This is the rate the 0.9.4 gate publishes as measured. It is low past tier 2, and the reasons are
grouped below: most are the models' own code, the rest are loop causes fixed after this build.
bench9 runs the same 50 on a build with those fixes and is published beside it.

bench8 runs to the end on the build it was started with (the file-writes build from project 15). Six
changes to the loop came from reading its tier 4 runs and are not in that build; a rerun of
tier 4 on a build with them measures them, and is published beside bench8, not mixed into it:

- 536e4e9c6a: a retry is told the worktree is back where the failed attempt started, and
  asked for every file the task needs. 3 of the first 64 retries of bench8 sent only the file they
  changed and lost the rest of the package (31-calc, 32-dijkstra, 33-txnstore).
- a6f3dc0e66: a retry whose errors are all ones it was already shown is told the last change
  did not reach their cause. 17 of 36 consecutive pairs of red reports named the same errors.
- e5e867cdce: the only task of a plan is told it is the whole project. 35 of 36 plans were one
  task, named after a part ("the lexer module", "the compiler module").
- 47a1ed2b81: a plan whose tasks all prove the same sealed tests goes
  back to the planner: 36-ledger was split into three tasks that each had to turn the whole
  project green alone.
- 6cb169ef27: after a red attempt, a Python class whose attribute hides a method of the same
  name is named to the coder (12-bank-account, 34-iniconf: `self.sections = []` beside
  `def sections`).
- b207122335: a red attempt is told which of its files were outside its folders and refused
  (39-cronmatch, 40-eventlog lost `__init__.py` and `store.py` on every attempt, unsaid).

the misses of bench8, grouped by what their logs show (a project can be in more than
one group):

- Lost files on a retry, the rest of a multi-file package not sent again: 31, 32, 33, 38, 41,
  42, 43, 45, 46, 47, 50. Agent-side.
- Writes outside the folders of the task refused without a word: 39, 40. Agent-side.
- The tasks of a plan named after a part, or split in name only: 31, 35, 36. Agent-side.
- An attribute hiding a method: 12, 34. The mistake of the coder, made easier to see.
- The same error again after a change: in 15 projects. A note on the retry.
- A correct change rejected on a tester test of behaviour the prompt does not ask for: 21.
  The tester model (Qwen3 1.7B); its tests stay evidence, not a gate.
- The logic of the coder, with every file present and nothing refused: 04, 08, 09, 15, 16, 17,
  18, 19, 20, 22, 23, 24, 25, 26, 27, 28, 29, 30, 37, 48 (a syntax error in its server), 49, and
  the last attempts of 41, 43 and 44 (servers that reset the connection). No agent-side cause found; this is the models.

No coder answer of the 146 was cut short by the answer limit (every code fence closes).

bench9 (775c540b29), causes read from its logs:

- 08-reverse-lines: the model. Three attempts gave the same POSIX `while read` loop, which drops
  a last line that has no newline; the report named the case. The loop asked the same warmth
  each retry; c3f036c93a asks a coder hotter once it repeats a failed change.
- 19-event-emitter: the model, with a loop gap. Its `off()` removed every registration of the
  listener rather than one (count 0, expected 1), the same on all three retries; the note that a
  retry failed the same way never fired, as it read pytest and shell reports but not node TAP
  `not ok` lines; 19eb0705de reads them.
