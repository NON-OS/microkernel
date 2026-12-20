# NEVL v1: the event log and its replay format

NEVL is the record of what happened on one machine: what agents wrote, which
tests passed, what the kernel refused, how hard the model engine worked,
what was built, what the wallet moved, what the user approved, and who
visited. Three readers share it. The city draws it, the flight recorder
rewinds and replays it, and the jury checks claims against it. Nothing on
the screen of the city comes from anywhere else.

The byte layout and the kind registry are in [event_log.toml](event_log.toml).
`userland/nonos_eventlog` writes and reads the format. Its tests
(`tests/spec.rs`) fail when the code and the table disagree.

## Parts

- [Shape, chain and seals, kinds and where each comes from](event_log_format.md)
- [Replay, rewind and fork, and what a jury checks](event_log_replay.md)
