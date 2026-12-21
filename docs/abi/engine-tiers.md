# The engine ABI: tiers and agents

This page covers the model sets the engine serves and the forge asks for on each machine class.

## Tiers

`[tiers_v1]` (added to version 1 with nothing before it changed) is the set
of models the engine serves on each machine class: 4 GB, 8 GB, 16 GB, 32 GB
and 64 GB ([`abi/engine.toml:315-331`](../../abi/engine.toml#L315-L331 "Tiers")). At start the engine reads the machine free memory and takes the
largest class whose `free_mib` it has: what a machine of the class has free
once the system is up, not its size (a 4096 MiB machine has 1831 MiB free
when engine.tide starts; [`abi/engine.toml:317-320`](../../abi/engine.toml#L317-L320 "free_mib")). Each class names its members by
their tier in the model set (`userland/tide_engine/MODELS.md`), the role
each plays, and whether it is held in memory or streamed through the tide
with a window of two of its largest units; it names how many agents it
serves and how many keep their caches resident, the rest sleeping on the
volume between turns ([`abi/engine.toml:321-329`](../../abi/engine.toml#L321-L329 "held models")). A member whose role is `draft` runs no
agents: it is held and proposes tokens for the members whose vocabulary it shares.

| Class | Members | Agents (resident) |
|---|---|---|
| 4 GB | Qwen2.5-Coder-1.5B as every role, held ([`abi/engine.toml:339`](../../abi/engine.toml#L339 "members")) | 4 (3) |
| 8 GB | Qwen2.5-Coder-7B coder held, R1-Distill-Qwen-7B planner streamed ([`abi/engine.toml:346`](../../abi/engine.toml#L346 "members")) | 8 (3) |
| 16 GB | Qwen2.5-Coder-32B coder and R1-Distill-Llama-70B planner, both streamed, and Qwen2.5-Coder-0.5B draft, held ([`abi/engine.toml:353`](../../abi/engine.toml#L353 "members")) | 32 (12) |
| 32 GB | the 32B coder held, the 70B planner and Qwen3-30B-A3B reviewer streamed ([`abi/engine.toml:360`](../../abi/engine.toml#L360 "members")) | 64 (8) |
| 64 GB | the 32B coder and Qwen3-30B-A3B held, the 70B planner streamed ([`abi/engine.toml:367`](../../abi/engine.toml#L367 "members")) | 128 (24) |

The agent counts are the `agents` and `agents_resident` of each `[tier_*]` table
([`abi/engine.toml:334-368`](../../abi/engine.toml#L334-L368 "tier_4g")); the model names are those `MODELS.md` gives each tier
([`userland/tide_engine/MODELS.md:40`](../../userland/tide_engine/MODELS.md#L40 "coder-1.5b")).

A class needs its held models whole, its streamed windows, `kv_mib` for each
resident agent, and `reserve_mib` for the rest of the system, and its
`free_mib` holds all of that ([`abi/engine.toml:321-325`](../../abi/engine.toml#L321-L325 "kv_mib")), and the heap of the engine is sized to it
([`userland/capsule_tide/src/memory.rs:17-19`](../../userland/capsule_tide/src/memory.rs#L17-L19 "sizes")). Below
the smallest class no set is chosen: the heap is a quarter of what is free, between
64 MiB and 4 GiB, models up to half of it are held, and larger ones are streamed
([`userland/capsule_tide/src/memory.rs:20-22`](../../userland/capsule_tide/src/memory.rs#L20-L22 "quarter")). A class
forced on a machine without room for it is refused rather than paged ([`userland/tide_engine/src/tiers/choose.rs:24-30`](../../userland/tide_engine/src/tiers/choose.rs#L24-L30 "NoRoom")), and a
streamed member whose two largest units do not fit its window is refused
when it is opened (`ENOMEM`; [`userland/capsule_tide/src/host/runner.rs:71-74`](../../userland/capsule_tide/src/host/runner.rs#L71-L74 "window_fits")).

## Agents

`[agents_v1]` (added to version 1 with nothing before it changed) is the set
of models the roles of the forge ask on each machine class when its user
names none ([`abi/engine.toml:369-381`](../../abi/engine.toml#L369-L381 "agents_v1"); [`userland/agent_forge/src/cli/shipped.rs:35-40`](../../userland/agent_forge/src/cli/shipped.rs#L35-L40 "AGENTS"), held equal to the
file by `agents_tests.rs` in `userland/agent_forge_proofs`, [`userland/agent_forge_proofs/src/tests/agents_tests.rs:46`](../../userland/agent_forge_proofs/src/tests/agents_tests.rs#L46 "the_table_is_the_abi")). A class is
chosen by the free memory at start against the `free_mib` of the tier of
its name, and a machine above the largest listed class takes that one.

| Class | Every role | A coder that repeats a failure moves to |
|---|---|---|
| 4 GB | Qwen2.5-Coder-1.5B | stays |
| 8 GB | Qwen2.5-Coder-7B | stays |
| 16 GB | Qwen2.5-Coder-7B | Qwen2.5-Coder-14B |
| 32 GB | Qwen2.5-Coder-14B | Qwen2.5-Coder-32B |

The forge holds one model in memory at a time, so a class needs its largest
model whole, `kv_mib` for one session and `reserve_mib` ([`abi/engine.toml:376-378`](../../abi/engine.toml#L376-L378 "one model")). `attempts` is the
most attempts a task gets: 6 ([`abi/engine.toml:381`](../../abi/engine.toml#L381 "attempts")).
