# Agents

Code: `agent_forge`, `agent_graph`, `agent_tokens`, `agentproof_policy`,
`agentproof_receipt`.

## From the person side

The person types a goal ("a Rust command-line tool that syncs my notes to
my other laptop, encrypted"). A plan and a set of acceptance tests appear.
The person reads the tests and approves them once. From then on, agents
plan, write, test, review and merge without help, and each can be followed
on the desktop. The finished program waits with its receipt.

## The pipeline

1. Specification. The planner model (DeepSeek-R1-Distill at the size the
   hardware planner allows) writes the specification and acceptance tests.
2. Sealing. The approved tests are hashed into the task graph and mounted
   read-only in the box of every coding agent. A write to them is refused by the
   kernel and recorded.
3. Planning. The work becomes a task graph; each task names its inputs,
   the files it may touch and the tests that judge it.
4. Building. Each task runs as a thought ([thought.md](thought.md)) forked
   from the shared prefix of the project, in its own box: a worktree, the native
   toolchains ([runtimes.md](runtimes.md)), no network, a spend limit, no
   controlling terminal. Coding models emit diffs.
5. Verification. Tester agents add tests of their own; reviewer agents read
   every diff and can block it with a reason.
6. Merge. Only on green sealed tests and an approving review.
7. Selection. Hard tasks fork n ways and the tests pick the winner.
8. Recovery. A stuck task rewinds to its last green state from the flight
   recorder; a loop guard stops repetition and asks the person in words.
9. Learning. Every green merge is a verified example; overnight these train
   adapters and the drafter ([tide.md](tide.md), T11).
10. Shipping. The program is packaged with its receipt chain: the sealed
    test hash, commits, build digest, test results and the quote of the machine.

## Persistent agents

Agents keep a name, role, model, adapters, a record of receipts, and a
reputation computed only from proven work. They sleep to disk between
tasks and resume where they stopped. Agents from other machines arrive
over Nym, work boxed under the local limits, and are paid in NOX only on
proof.

## Release gates

| Row | Gate |
|---|---|
| C1 | on a booted image: a goal typed, tests approved, a program shipped with no further help, recorded |
| C2 | the 50-prompt offline benchmark on each machine class: autonomy rate (shipped with green sealed tests and no help) and finished tasks per hour, published |
| C3 | five times the finished tasks per hour of the best agent stack (Aider, OpenHands and comparable loops on the same local models) on the same machine |
| C4 | every write to sealed tests refused and recorded |
| C5 | each agent sees only its worktree; spending over the limit refused |
| C6 | a deliberately broken task recovers without help |
| C7 | agents fix real NØNOS issues, with green CI and receipts |
| I4 | the autonomy rate on held-out prompts rises week over week |
| I5 | an agent survives a reboot mid-task and finishes |
| I6 | the overnight report: every claim with a receipt |
| I7 | a visiting agent fixes a bug, is refused everything outside its box, and is paid on proof |
