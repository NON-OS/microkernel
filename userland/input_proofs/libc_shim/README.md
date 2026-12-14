# input_proofs_libc_shim

The `nonos_libc` that [`input_proofs`](../README.md) links on the host in
place of the real libc, named `nonos_libc` so the mounted input router files
resolve their `use` lines unchanged ([`Cargo.toml`](Cargo.toml)). It provides
the input event, a send to a pid, whether a pid is alive, and the clock
([`src/lib.rs:17`](src/lib.rs#L17 "nonos_libc")). No capsule and no image
links it.

| Item | What it stands in for |
|---|---|
| [`INPUT_KIND_KEY_DOWN`](src/lib.rs#L26 "INPUT_KIND_KEY_DOWN") and the other kinds | the input event kinds and `INPUT_ABS_MAX`, as libc has them |
| [`mk_ipc_send_to_pid`](src/lib.rs#L63 "mk_ipc_send_to_pid") | a send that lands in a per-thread outbox, read back with `take_sent` |
| [`mk_input_event_post`](src/lib.rs#L78 "mk_input_event_post") | an event post, read back with `take_posted` |
| [`mk_pid_alive`](src/lib.rs#L91 "mk_pid_alive") | liveness; `kill` marks a pid dead and `set_full` gives it a full inbox |
| [`mk_uptime_ms`](src/lib.rs#L95 "mk_uptime_ms") | a clock a test moves with `advance_ms` |

The dead and full cases hold the router to what it does when a send fails.
The shim has no tests of its own.
