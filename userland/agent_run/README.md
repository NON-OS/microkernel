# agent_run

The agent loop that runs inside NONOS, for one goal: the person's goal and
a sealed test in, one file written in the run's folder, the sealed test run
in a box, and the run shipped or not, with the reason.

The crate does no I/O. `ports.rs` names what a capsule fills in:

| Port | On NONOS | In the tests |
|---|---|---|
| `Engine` | engine.tide over IPC, the `coder-1.5b` model | answers given in order |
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
