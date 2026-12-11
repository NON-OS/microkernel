# Agents

The agent forge builds a project from its sealed tests, offline, with
local models on Tide. These pages are for someone running the forge,
changing it, or checking what a run claims.

| Page | What it answers |
|---|---|
| [overview.md](overview.md) | What the forge is, which crates make it, and what a run produces |
| [design.md](design.md) | How a run moves a task from plan to merge, and what stops it |
| [interfaces.md](interfaces.md) | The `forge` commands, the files of a project, the engine trait and the logs |
| [operations.md](operations.md) | How to build, run, replay and benchmark it, and what is measured so far |

The guide of the person is [docs/using/agents.md](../../using/agents.md). The
the bytes of task graph are [abi/task_graph.md](../../../abi/task_graph.md).
The rows the forge is measured by are in
[docs/roadmap/agents.md](../../roadmap/agents.md).
