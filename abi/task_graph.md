# Task graph ABI, version 1

The contract between the agent that plans a project, the agents that build it,
the kernel box that holds each of them, the flight recorder that keeps what
happened, and the city that draws it. A task graph is a text file a person can
read in one sitting and a planner model can write; its meaning is one canonical
byte string, and its hash is the name every receipt, event and package uses
for it. The reader and the folds below are `userland/agent_graph`; its proofs
are `userland/agent_graph_proofs`.

## 1. The rule it exists for

Tests are the specification. The acceptance tests of a project are written before
any code, hashed into the graph, and approved once by the user. From then on
no coding agent can change them: each task runs in a box whose writable
folders are named in the graph, and the graph is refused if any of those
folders holds a sealed test. A change merges only when every sealed test it
must prove passes, no sealed test that passed before it fails after it, and a
reviewer approved its diff. A project ships only when every sealed test passes.

## Parts

- [2 to 4. The file, its hashes and the task states](task_graph_file.md)
- [5. Events: NTGE v1](task_graph_events.md)

## 6. What this does not claim

The graph is not signed: the approval of the user is the `approved` event, whose
signature is carried by the receipt that ships the project, not by this file.
The counts in `refused` are what the box reported for the attempt.
