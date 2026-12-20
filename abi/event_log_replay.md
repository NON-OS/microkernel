# NEVL v1: replay and the jury

This page covers replaying, rewinding and forking a log, and what a jury
checks in one.

## 5. Replay, rewind and fork

The state of the city is a pure function of the records of a log, folded in order.
Replaying a log through record `n` always draws the same city. Rewind is
replay to an earlier `seq`.

The recorder may cache folded states to make seeking fast. A cached state
is derived from the log and never written into it.

A fork is a new log with its own `log_id`. Its first record is `fork`
(0x0002) and names three things:

- the parent `log_id`;
- `parent_seq`, the last parent record the fork keeps;
- `parent_chain`, the chain of the parent just after that record.

To replay a fork:

1. Read the parent through `parent_seq`.
2. Check that its chain equals `parent_chain`.
3. Continue with the records of the fork.

A fork can appear only as record 0. A fork whose parent is not at hand is
still a valid log. It just cannot be replayed from the start.

## 6. What a jury checks

A claim such as "the tests of this city passed at seq 812" is checked like this:

1. Take the log through a seal at or after 812.
2. Read it with a v1 reader. Every check in sections 1 and 2 must hold.
3. Read record 812.
4. Ask for anything the record names by hash and compare its SHA-256.

A log shows what its writer recorded and in what order. It does not prove
that the writer recorded everything. Where the facts of each kind come from is
section 4.
