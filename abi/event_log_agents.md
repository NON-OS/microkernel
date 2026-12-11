# NEVL kinds for agents at work

The city draws agents thinking and working as it happens. It reads them from
NEVL v1 (`abi/event_log.md`, the City event log), the same log the flight recorder and the jury
read. The agent loop (`userland/agent_forge`) writes `task_open`,
`task_close`, `test_sealed`, `test_run`, `box_run`, `build_done`, `wallet` and
`sealed_approval` there. The kinds below add what a live view needs. The byte layout is in
[event_log_agents.toml](event_log_agents.toml).

They are new kinds under the rule of v1 for new kinds: the next numbers in the agent
(`0x01xx`) and test (`0x02xx`) sources' ranges. A v1 reader that does not know
them keeps each one whole, folds it into the chain, and skips it. An older city
is never broken by a newer agent loop.

| Kind | Number | What it tells the city |
|---|---|---|
| `agent` | 0x0104 | An agent of the run and what it is: its role, the engine it runs on, its model and adapter by the SHA-256 the models lock pins, its box by its policy hash, and the most it may pay for one task in the smallest unit of NOX (0 for a role that never pays, or when the user lets no one be paid). Written once per agent when the run starts. |
| `plan` | 0x0105 | The plan the planner returned for the goal of the user: how many tasks, whether the planner made it or the loop fell back to one task, the hash of the graph, and the seal root of the tests the user is asked to approve. |
| `attempt` | 0x0106 | A coder starts an attempt at a task from a base tree. |
| `tokens` | 0x0107 | What a model is saying, in batches of at most 1024 bytes, so the city can show it being written. `first` and `last` mark where one answer begins and ends. `session` is the engine.tide session that wrote it, as `open_session` numbered it (the `Handle.id` it returned) and the Tide engine `engine_agent` (0x0404) names it; the city joins an agent to its engine records by it. It is 0 when no engine.tide session wrote it: llama.cpp, a script, or Tide run inside the process of the forge on a host, whose engine is made for one question and writes no `engine_agent` records. |
| `writing` | 0x0108 | The file an agent is writing now. |
| `landed` | 0x0109 | the change of a task merged: how many files, the lines it adds and removes over all of them, the hash of its diff, and the green tree it makes. |
| `review` | 0x010A | the verdict of the reviewer on an attempt and its one line of reason. |
| `spend` | 0x010B | What a task has cost so far: tokens, wall time, and NOX paid. |
| `agent_refused` | 0x010C | A write an agent was refused, with the path and why. The refusals of the kernel stay `refusal` (0x0301). |
| `plan_task` | 0x010D | One task of the plan, written with the plan before any task begins: its number, the task it follows (`u32::MAX` for none), the role that works it and its title, so the city can draw the blueprint before the user approves. |
| `test_case` | 0x0203 | One test run in the box, red or green, with its name. Sealed tests and testers' tests alike, each named. |

## How the loop writes them

- The agents of a run are its four roles, numbered as `role` is: 0 planner, 1 coder, 2 tester, 3
  reviewer. The four `agent` records, the `plan` record and its `plan_task` records come first in the log of a fresh run,
  before `test_sealed`; a resumed run goes on in the same log and does not write them again.
- `model` and `adapter` are the SHA-256s the run `models.lock` pins for that role, and all
  zero when the run has none (a run driven by a script in the tests). `box` is all zero: the
  coder and tester work in a box per task, which each task `task_open` names.
- The loop asks each question in a session of its own, so a session belongs to one answer:
  it is named on that answer `tokens` records, not on the agent `agent` record, and the
  engine never learns the agent numbers of the loop. The process that opens the session is the one
  that writes the log, as engine.tide answers a session only to the pid that opened it.
- The planner answers before the log exists, so its words are not in `tokens` records; the
  `plan` record stands for them. Every later answer is, cut on a character boundary.
- `attempt`, `writing`, `landed` and `spend` carry the agent number of the coder; `spend` counts
  what every role spent on the task. `review` carries those of the reviewer, with `verdict` 2 when the
  sealed tests are the only judge. `files` in `landed` counts at most 65535, `added` and `removed` at most 4294967295.
- `test_case` is written for every file run in the box, as it was run: a tester test the
  loop then drops as never reaching the code is still fed, as it ran.
- `agent_refused` has `what` 1 when the path is a sealed test, 0 otherwise.

The encoder and decoder are `userland/nonos_agentfeed` (no_std with alloc): the loop writes with it and a city capsule reads with it, one layout for both. `agent_forge_proofs`' `feed_tests` hold it to the table above and `feed_loop_tests` run the loop and read these records back.

## What these do not carry

The whole answer of a model is in the run `talk/` folder, named by the tokens
records' task and attempt. The tokens records show it as it comes, but they are
not the record a juror checks. The report of a box stays `box_run`.
