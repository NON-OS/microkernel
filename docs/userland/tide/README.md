# Tide

Tide is the local inference engine of NØNOS: the `engine.tide` service
that agents ask for tokens. These pages are for someone building on Tide
or changing it.

| Page | What it answers |
|---|---|
| [overview.md](overview.md) | What Tide is, where it runs, and which crates make it |
| [design.md](design.md) | How a wave runs a model, and why results do not depend on the batch, the thread count or the CPU class |
| [measured.md](measured.md) | Speed changes measured against the engine before them and against llama.cpp: those kept and those set aside, with the numbers |
| [interfaces.md](interfaces.md) | What Tide offers callers and what it needs from its host |
| [records.md](records.md) | What a receipt and an inference record bind, and how a second machine re-runs a record |
| [operations.md](operations.md) | How to build, test, run and measure it, with the current figures |

The engine ABI itself, frame by frame, is [docs/abi/engine.md](../../abi/engine.md).
The evidence for each gate (tokens against llama.cpp, receipts, memory per
agent) is in [userland/tide_engine/README.md](../../../userland/tide_engine/README.md).
