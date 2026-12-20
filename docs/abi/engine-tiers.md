# The engine ABI: tiers and agents

This page covers the model sets the engine serves and the forge asks for on each machine class.

## Tiers

`[tiers_v1]` (added to version 1 with nothing before it changed) is the set
of models the engine serves on each machine class: 4 GB, 8 GB, 16 GB, 32 GB
and 64 GB. At start the engine reads the machine free memory and takes the
largest class whose `free_mib` it has: what a machine of the class has free
once the system is up, not its size (a 4096 MiB machine has 1831 MiB free
when engine.tide starts). Each class names its members by
their tier in the model set (`userland/tide_engine/MODELS.md`), the role
each plays, and whether it is held in memory or streamed through the tide
with a window of two of its largest units; it names how many agents it
serves and how many keep their caches resident, the rest sleeping on the
volume between turns.

| Class | Members | Agents (resident) |
|---|---|---|
| 4 GB | Qwen2.5-Coder-1.5B as every role, held | 4 (3) |
| 8 GB | Qwen2.5-Coder-7B coder held, R1-Distill-Qwen-7B planner streamed | 8 (3) |
| 16 GB | Qwen2.5-Coder-32B coder and R1-Distill-Llama-70B planner, both streamed | 32 (12) |
| 32 GB | the 32B coder held, the 70B planner and Qwen3-30B-A3B reviewer streamed | 64 (8) |
| 64 GB | the 32B coder and Qwen3-30B-A3B held, the 70B planner streamed | 128 (24) |

A class needs its held models whole, its streamed windows, `kv_mib` for each
resident agent, and `reserve_mib` for the rest of the system, and its
`free_mib` holds all of that, and the heap of the engine is sized to it. Below
the smallest class no set is chosen: a model a client opens is held only
within a heap of a quarter of what is free, and otherwise streamed. A class
forced on a machine without room for it is refused rather than paged, and a
streamed member whose two largest units do not fit its window is refused
when it is opened (`ENOMEM`).

## Agents

`[agents_v1]` (added to version 1 with nothing before it changed) is the set
of models the roles of the forge ask on each machine class when its user
names none (`userland/agent_forge/src/cli/shipped.rs`, held equal to the
file by `agents_tests.rs` in `userland/agent_forge_proofs`). A class is
chosen by the free memory at start against the `free_mib` of the tier of
its name, and a machine above the largest listed class takes that one.

| Class | Every role | A coder that repeats a failure moves to |
|---|---|---|
| 4 GB | Qwen2.5-Coder-1.5B | stays |
| 8 GB | Qwen2.5-Coder-7B | stays |
| 16 GB | Qwen2.5-Coder-7B | Qwen2.5-Coder-14B |

The forge holds one model in memory at a time, so a class needs its largest
model whole, `kv_mib` for one session and `reserve_mib`. `attempts` is the
most attempts a task gets when its user sets no limit.
