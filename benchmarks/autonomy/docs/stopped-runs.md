# The autonomy benchmark: stopped runs

This page lists the runs that stopped before the end and why each stopped.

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
