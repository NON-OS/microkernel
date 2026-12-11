# city_feed

A host tool that writes NEVL event logs (`abi/event_log.md`) from real work
on a development machine. Until the agents write their own task,
edit and test records, this is where those records come from.

- `city_feed git <repo> <log>`: one `task_open` / `edit`... / `task_close`
  per commit, oldest first.
  - The agent is the ordinal of the author.
  - Each edit carries `git log --numstat` lines and the size of the new blob.
  - Record times are the commit times.
- `city_feed tree <repo> <log> <agents>`: every tracked `.rs` file as one
  edit with its real lines and bytes.
  - Files are grouped one task per folder, and the tasks are dealt in turn
    to the agents.
  - The last task each agent gets is left open.
  - The grouping and the dealing are those of the tool, so the log is a load
    fixture, not a record of who wrote what.
    `userland/city_proofs/vectors/terminal16.nevl` is
    `city_feed tree userland/capsule_terminal <log> 16`.
- `city_feed cargo-test <log> <task> <suite>`: reads `cargo test` output on
  stdin. All `test result:` lines are summed into one `test_run`.

A log that already exists is checked whole and appended to. Each run ends
with a seal, and the file is replaced through a temporary file.

Tests: `tests/producers.rs` builds a two-commit repository and checks every
mode against it.
