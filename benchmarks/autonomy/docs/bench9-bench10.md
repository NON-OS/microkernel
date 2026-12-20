# The autonomy benchmark: bench9 and bench10

This page gives the bench9 run, stopped at 20 of 50, and the bench10 run on the 4 GB class.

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
tier 1; 15 to 20 in tier 2), with 08 and 19 read in [bench8](bench8.md). Tiers 3 to 5, where the loop changes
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
