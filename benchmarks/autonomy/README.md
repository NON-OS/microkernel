# The autonomy benchmark

Fifty offline projects, from a one-function utility to a server with its client, each a
prompt and the sealed tests its approver signed. The agents build each one with no human help;
the **autonomy rate** is the share that ship with every sealed test green.

| Tier | Projects | What it asks for |
|---|---|---|
| 1 | 01–10 | one small function: Python, POSIX shell and JavaScript |
| 2 | 11–20 | a module with a class or several functions and its errors: Python and JavaScript |
| 3 | 21–30 | a command-line tool with exact output and exit codes |
| 4 | 31–40 | a package of several modules used together |
| 5 | 41–50 | a server and its client on the loopback |

Each `<NN>-<name>/` holds `PROMPT`, `GRADE` (its tier) and `tests/sealed/`. `reference/<NN>-<name>/`
is a solution that passes, kept to prove each project fair; the agents never see it.

```sh
forge bench-check benchmarks/autonomy <scratch>     # every reference passes, every bare tree fails, in the box
forge bench benchmarks/autonomy <runs> --approver <key> --models <list> --server <llama-server> \
      --planner <model> --coder <model> --tester <model> --reviewer <model>
```

`forge bench` writes the run of each project (its graph, its NTGE log, every exchange with a model)
and `result.json` under `<runs>/<project>/`, then `results.jsonl`, `summary.json` and
`summary.txt` beside them; on Tide each `result.json` also holds what Tide spent on the project
(`spent`: waves, drafted tokens kept, memo asks and answers, question tokens read from the kept
prompt), summed in the summary. A project counts only when its shipped package, laid out afresh with
the sealed tests as they were sealed, passes every one of them in the box: the word of the forge
that it shipped is not taken for it.

## Runs stopped before the end, and why

Every run so far is on a Linux host (x86_64, 4 cores, 15 GB, no GPU), not a booted NØNOS
image, with DeepSeek-Coder 6.7B planning and reviewing, Qwen2.5-Coder 7B coding and Qwen3 1.7B
testing (Q4_K_M, Q8_0 for Qwen3), through the server of llama.cpp.

- **bench2**, stopped at 6 of 11 autonomous: reading its failures found faults in the forge, not
  only in the models. The test of No tester ever ran (the forge kept only a file named as it
  expected), a review cut off before its verdict counted as a rejection, the planner copy of its
  worked example was refused three times over, and coders wrote bash into POSIX `sh` scripts.
- **bench3**, at commit d3efd5690 with those fixed, stopped at 1 of 7 autonomous: with testers'
  tests now running, Qwen3 1.7B wrote tests that correct code fails (01-roman-numerals: the change
  passed its sealed test, the failed of the tester, and the correct change of the coder was rewound
  until the loop guard ended the task). The sealed tests are the only binding gate
  (`abi/task_graph.md` section 5); the failing test of a tester is now evidence for the reviewer, shown
  to the coder only when the reviewer rejects.

- **bench4**, at commit cf7ff17aa with testers' tests as evidence, stopped at 1 of 3: 02-slugify
  ran out of wall time while a full Lean build loaded the machine beside it (its tester call
  took 1,614 s), a run that measures nothing; and in 03-caesar-cipher the answer of the tester ran
  out mid-file, the forge ran the broken file and handed its collection error to the reviewer
  as evidence, and the reviewer rejected a correct change. A tester file that does not parse
  is now dropped, and testers are asked for at most six short tests. Nothing else runs on the
  machine during a benchmark.

- **bench5**, at b243d088b7, stopped at 1 of 2: in 02-slugify the test of the tester called the
  function without importing it, and the reviewer took the NameError as evidence against a
  correct change. A tester test that never reaches the code, when the sealed tests already
  did, is now dropped as the mistake of the tester.

- **bench6**, at ed7e454384, stopped at 3 of 5: in 05-fizzbuzz the file of the tester held no test
  at all, pytest reported "no tests ran" as a failure, and the reviewer rejected a correct change
  while saying it was correct. The file of a tester with no test is now dropped with the others that
  never reach the code. (04-run-length was a model miss, as in bench2.)

- **bench7**, at d3b9ac4a34, stopped after a minute: rather than meet the tester mistakes
  one at a time, a failing Python or JavaScript tester test is now evidence only when it is an
  assertion that ran against the code; anything else is the failure of the tester.

How often the test of a tester fails on a change whose sealed tests all pass is measured from the
logs with `forge testers <runs>`. On the seven runs of bench3 it was 6 of 7 such attempts (85.7%),
with Qwen3 1.7B as the tester: a weakness of the tester, published as it is, and the reason its
tests are evidence and not a gate.

On bench8 (projects 01 to 14 at 95ca3d9e99, 15 on at c3df865f7c; the same four models; a
4-core Intel Xeon at 2.30 GHz, CPU only), read with `forge testers` at 840cd9b328 over its
first 35 project folders: 12 attempts passed every sealed test with a tester asked. In 7 of
them every tester test was dropped as never reaching the code, so they judge nothing. Of the
5 whose tests ran, the test of a tester failed on 2 (40.0%). In one of those two, 21-todo-cli, the
tests asked for behaviour the prompt does not (several texts to one `add`, an exact file
layout), and the reviewer rejected the correct change on them. The share is measured on 5
attempts and is not a stable rate.

Neither stopped the rate of the run is that of the benchmark: the rate is the one a run to the end publishes.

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

## bench9, stopped at 20 of 50: 11 of 20 autonomous

bench9 ran (every loop change, models.lock, model ids on each
result line, the same-error note matched across indentation, a reviewer given 400 tokens) with
the same models as bench8, on the same machine, and was stopped after project 20 to save usage;
21-todo-cli was in progress and is not counted. The models each result line names:
planner=deepseek-coder-6.7bf coder=qwen2.5-coder-7b
tester=qwen3-1.7be0 reviewer=deepseek-coder-6.7b.

| tier | bench8 | bench9 |
|---|---|---|
| 1 | 7 of 10 | 7 of 10 |
| 2 | 3 of 10 | 4 of 10 |
| 1 and 2 | 10 of 20 | 11 of 20 |

The one project that changed is 12-bank-account: its second attempt hid `history()` behind
`self.history`, the report named it, and the third attempt passed. The same nine
tier 1 and 2 projects that bench8 lost were lost again (04, 08, 09 in
tier 1; 15 to 20 in tier 2), with 08 and 19 read above. Tiers 3 to 5, where the loop changes
were aimed (lost files on a retry, refused writes, plans split in name only), were not reached;
20 projects are not a rate, and this is not one.

## bench10, the 4 GB class: 4 of 50 (8.0%), measured

| tier | bench8 (7B coder, 8 GB class) | bench10 (1.5B, 4 GB class) |
|---|---|---|
| 1 | 7 of 10 | 3 of 10 |
| 2 | 3 of 10 | 1 of 10 |
| 3 | 0 of 10 | 0 of 10 |
| 4 | 0 of 10 | 0 of 10 |
| 5 | 0 of 10 | 0 of 10 |
| all | 10 of 50 (20.0%) | 4 of 50 (8.0%) |

bench10 ran all 50 projects to the end, offline, with one model in every role: Qwen2.5-Coder
1.5B Instruct, Q4_K_M, through Tide in process (no llama.cpp server), on the same 4-core Intel
Xeon at 2.30 GHz with no GPU. The build is 1b3e73e9f4 with the Tide engine `tide_engine`,
`tide_abi`, `tide_bench` and `tide_text` from the first Tide that reads stock Q4_K_M
files. Each result line names the model: planner=q15c2 coder=q15c2
tester=q15c2 reviewer=q15. The plan of the planner was used in 41 of 50
projects; 435,872 tokens in all. Autonomous: 05-fizzbuzz, 06-palindrome, 07-flatten-list,
11-stack-queue. Command:

```
forge bench benchmarks/autonomy <runs> --resume on --approver <key> \
  --models <models file: q15 tide qwen2.5-coder-1.5b-instruct-q4_k_m.gguf> --threads 4 \
  --planner q15 --coder q15 --tester q15 --reviewer q15
```

It is the rate of the smallest machine class, every role on a 1.5B model, and is published as
it is. It is not comparable to bench8 as a measure of the loop: the models differ in every role.

## Tier 5 on the 16 GB class: 2 of 10 (20.0%), measured

Projects 41 to 50 with the 16 GB class preset: Qwen2.5 Coder 7B in every role
(coder-7b@89f120544682) and Qwen2.5 Coder 14B as the larger coder a stuck task moves to
(coder-14b@310a553a856d), Q4_K_M through Tide in process, on a 4-core Intel Xeon at 2.10 GHz with
15 GB and no GPU. Build aef18f71b, `forge` SHA-256
13722be261a22bbde309e017b2977bd9a70668323c0a3bc4d2f18f28ff597fdf; `results.jsonl` SHA-256
74583dbc963f533f1b2bc2f98cdfe36c0afc565215dab20c831f8c8949aa004f. 255,671 tokens in all.

```
forge bench benchmarks/autonomy <runs> --class 16g --models-dir <models> \
  --only 41,42,43,44,45,46,47,48,49,50
```

| Project | Result | Wall s | Attempts | First on 14B | Last told |
|---|---|---|---|---|---|
| 41-kv-store | shipped | 1485 | 4 | 3 | |
| 42-todo-api | time | 2007 | 6 | 3 | store kept on a SimpleNamespace, not the server |
| 43-url-shortener | attempts | 1672 | 6 | 4 | do_POST without end_headers |
| 44-line-server | shipped | 1465 | 6 | 4 | |
| 45-message-board | attempts | 1330 | 6 | 4 | error page and route with its query |
| 46-counter-service | time | 1817 | 6 | 5 | error page in place of JSON |
| 47-calc-rpc | attempts | 1760 | 6 | 4 | 4 of 5 tests; the failure cut from the report |
| 48-notes-api | time | 2096 | 5 | 3 | data on a class of its own, not the server |
| 49-health-retry | attempts | 1300 | 6 | 5 | do_GET never reads the path |
| 50-pubsub | time | 2100 | 5 | 4 | a PUB with no message accepted |

Every failed project reached the larger coder and ended on the 1800 s limit or the cap of six
attempts. The last report each was told came with a note that named its cause, but in 47: there
three pytest warnings filled the end of the report that is kept, and the failed check was cut.
Two changes came from reading this run and are not in this build: pytest warnings told ahead of
the failures (be531e094, for 47) and an import counted only when it binds the name (64e86b861,
for 49, whose note on a variable never set was skipped at attempt three).

A second run on build f6cb81c9d, which holds both, finished 1 of 10 (`forge` SHA-256
45e5ffbf6b22f9af97ceb8ab54c039358382fd4079037c3c5ad889b9a11a25ad; `results.jsonl` SHA-256
b9014e1f15230c4476133ed267e0f07d5053cc0aaed3046d8a7227f2cece96e7; 250,847 tokens). 41 shipped
again. 44 wrote the same answers in both runs, byte for byte, but the host was busier with other
work and it took 1922 s against 1465 s, past the 1800 s limit: the difference is the run.
