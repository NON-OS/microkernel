# agent_run

The agent loop that runs inside NONOS, for one goal: the person's goal and
a sealed test in, one file written in the run's folder, the sealed test run
in a box, and the run shipped or not, with the reason.

The crate does no I/O. `ports.rs` names what a capsule fills in:

| Port | On NONOS | In the tests |
|---|---|---|
| `Engine` | `tide.rs`: engine.tide over IPC, the `coder-1.5b` model | answers given in order; `tests/tide.rs` holds the client against a scripted engine.tide |
| `Folder` | the run's folder, the capsule's file root | a map |
| `TestBox` | `linux --box` with the store's Python, the sealed test copied in read-only | a judge of the file text |

A run waits for the person's yes on the sealed test before it asks the model
anything. Each try asks for the target file and refuses an answer that names
the sealed test, a path outside the folder, or any other file. It writes the
target and runs the sealed test in the box. A box that ran a sealed test
other than the approved one refuses the ship. Each step is a record of the
run's event log (NEVL, `abi/event_log.md`), written as it happens, so the
City can draw the run live: the sealed test, the approval, the task, each
edit, each test run, the close and the build.

`tests/run.rs` holds the loop with stand-ins.

A box that ends before the sealed test does (killed at its time limit, or
dead) costs the try, not the run: the log keeps a box record with its exit,
and the next ask is told why.

`watch.rs` holds the box to its limits from the parent, with the kernel's own
calls: it waits a slice at a time (MkWait), drains what the box printed
(MkProcOutput), and kills it (MkKill) at its time limit or once it has printed
past its output limit. `tests/watch.rs` holds it against stand-in boxes.

`tide.rs` asks engine.tide through three ports of its own: the IPC call,
the tokenizer of the model, and a clock. Each failure ends the ask with one
line the run keeps: the model is missing, the engine is busy or out of
memory, it stopped half way, the answer ran past its length, a reply cannot
be read, or the answer is not text. A deadline bounds the whole ask, and the
session is closed whatever happened.
