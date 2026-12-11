# The thought: a running model as a kernel object

A process is code, memory, grants and a place in the scheduler. In other
systems an AI agent is user-space state inside an inference server: the
kernel cannot see it, share its memory, put it to sleep, limit what it
recalls, or say what it did. NØNOS makes that state a kernel object, the
thought.

Built on `tide_abi`, `tide_engine`, `agent_graph`, and the kernel
`src/process`, `src/memory` and `src/capabilities`.

## What a thought holds

| Part | Contents | Where it lives |
|---|---|---|
| Model binding | hash of the model, adapters, drafter, quantisation | a read-only kernel model object, shared by every thought on that model |
| Working memory | the KV cache in 16 KiB pages, 4-bit or 8-bit | kernel pages, copy-on-write, in RAM or on NVMe |
| Sampler | seed, temperature, position in the stream | the control block of the thought |
| Grants | folders, tools, recall scope, network (none by default) | the capability table, as for a process |
| Spend | NOX and compute limits | the keyring, checked by the kernel |
| History | every token, tool call and refusal, as event-log records | the flight recorder |
| Receipt | binding hash, input hash, seed and output hash, signed | sealed on exit or on request |

## System calls

Numbered in `tide_abi`.

| Call | Effect | Target cost |
|---|---|---|
| `thought_create(model, grants, seed)` | a new thought on a model the machine holds | under 1 ms |
| `thought_feed(t, tokens)` | add input; the prefill joins the next wave | prefill at the machine roofline |
| `thought_step(t, n)` | request n tokens; t joins the next Tide waves | one wave per step for all thoughts |
| `thought_fork(t) -> t2` | a child sharing every KV page copy-on-write | under 50 µs, no bytes copied |
| `thought_join(a, b, rule)` | keep the one the rule selects, free the pages of the other | pages freed |
| `thought_sleep(t)` | KV pages and control block to NVMe; RAM freed | drive speed |
| `thought_wake(t)` | resume with the same next token | drive speed |
| `thought_move(t, machine)` | move to another of the machines of the person ([mesh.md](mesh.md)) | KV bytes over the link |
| `thought_seal(t) -> receipt` | the receipt of everything it has done | under 1 ms |
| `thought_replay(receipt)` | recompute and compare byte for byte | as the original run |

## How it works

Pages. Working memory is kernel pages owned by a KV object with a
reference count per page. Fork maps the same pages read-only into the
child, and the first write to a page copies that page only. The
shared prefix of a project (specification, files, sealed tests) is computed once, and
the KV of every agent starts from it.

Scheduling. The scheduler knows thoughts. Each Tide wave takes the ready
thoughts in fixed slots, steps each through one pass of the weights, and
returns their tokens. Interactive thoughts (a person in a chat) have a
reserved slot; background agents fill the rest.

Sleep. A thought idle past a threshold, or displaced by memory pressure,
is written to NVMe. Thousands can exist while a few dozen are resident.

Grants. The tool calls of a thought go through capabilities like any system
call. It cannot open a folder it was not granted, reach the network, or
recall a memory outside its scope ([memory.md](memory.md)). Every refusal
is recorded.

Determinism. Fixed kernels, a fixed reduction order, fixed slots and
seeded sampling: the same receipt inputs on the same machine class give
the same bytes, so `thought_replay` is a check.

## What it makes possible

Forked timelines whose tests pick the survivor; n forks per task with the
tests selecting the winner; agents that persist across reboots; replay of
a receipt by a third party; answering identical work from cache with a
receipt that proves it identical; thoughts that move between machines.

## Release gates

| Row | Gate |
|---|---|
| TH1 | `thought_fork` of a thought with 32k tokens of context: under 50 µs and no bytes copied, measured in an x86-64 KVM guest and on an HP laptop with 8 GB |
| TH2 | 1,000 forked thoughts on one 8k-token project: RAM used is one prefix plus the pages of each thought itself |
| TH3 | sleep and wake 500 thoughts across a reboot: each continues with the identical next token |
| TH4 | a read of an ungranted folder and a recall outside scope are both refused and recorded |
| TH5 | `thought_replay` of 100 recorded receipts on a second machine of the class: all byte-identical |
| TH6 | Lean: fork isolation (the write of a child never changes the view of the parent) and grant monotonicity, proved over the extracted code |
