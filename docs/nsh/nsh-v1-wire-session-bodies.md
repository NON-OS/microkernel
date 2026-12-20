# nsh/1 session frames: frame bodies

This page gives the body of each session frame.

## Frame bodies

| Type | Frame | Sender | Body |
|---|---|---|---|
| `0x30` | `INPUT` | client | 1 to 16 384 terminal bytes |
| `0x31` | `OUTPUT` | server | 1 to 16 384 terminal bytes |
| `0x32` | `WINDOW` | client | `cols: u16`, `rows: u16`, each 1 to 1000 |
| `0x33` | `SIGNAL` | client | one byte: 1 `Interrupt`, 2 `End` |
| `0x34` | `KEEPALIVE` | both | empty ([nsh-v1-wire-pace.md](nsh-v1-wire-pace.md)) |
| `0x40` | `ESCALATE` | client | `bytes16(1..11 756)`: one `nsh-grant/1` escalation grant |
| `0x41` | `ESCALATE_RESULT` | server | `reason: u16`, `expires_ms: u64` |
| `0x50` | `EXIT` | server | `status: i32` |
| `0x51` | `RECORD` | server | `last: u8` (0 or 1), then 1 to 16 383 bytes of the record |
| `0x52` | `CLOSE` | both | empty |
| `0x7F` | `ABORT` | both | `reason: u16`, 1 to 5 |

- `INPUT` and `OUTPUT` carry at least one byte. The client cuts longer
  input into frames of at most 16 384 bytes.
- A `WINDOW` with either value outside 1 to 1000 is refused.
- A `SIGNAL` with a value other than 1 or 2 is refused, and so is an empty
  one or a longer one.
- `ESCALATE` carries an escalation grant. A base grant is refused
  (`PROTOCOL`). Whether it belongs to this session base grant is the
  check of the server ([nsh-v1-roles-checks.md](nsh-v1-roles-checks.md)).
- `ESCALATE_RESULT` with `reason` = `OK` (0) must carry `expires_ms` other
  than 0: the time the escalation ends. With any other reason it must carry
  `expires_ms` = 0, and the reason must be one that refuses an escalation
  (16 to 24, 32 to 35).
- `EXIT` carries the shell exit status.
- `RECORD` carries one part of the session record. The part flagged
  `last` = 1 ends it. The parts joined in order are one `nsh-record/1`
  ([nsh-v1-record-format.md](nsh-v1-record-format.md)).

- `SIGNAL` reaches the host as it came. 1 (`Interrupt`) is delivered to
  the shell foreground program. 2 (`End`) asks the shell to end; when it
  exits, the session ends as any exit does (end reason 2).
- A server that has sent `EXIT` takes no more input: anything the client
  sent before it read `EXIT` is dropped.
- After its own `CLOSE` the client sends nothing more. Any frame but
  `ABORT` after it is out of order.
- An `ESCALATE` that arrives while the shell is being stopped is not
  started and not answered; the session `EXIT` follows.

Implemented in: `userland/nsh_wire/src/session.rs`, `userland/nsh_wire/src/session_codes.rs`, `userland/nsh_wire/src/escalate.rs`, `userland/nsh_wire/src/escalate_result.rs`, `userland/nsh_wire/src/record/part.rs`, `userland/nsh_client/src/client/api.rs`.
