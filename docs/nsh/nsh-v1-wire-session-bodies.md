# nsh/1 session frames: frame bodies

This page gives the body of each session frame.

## Frame bodies

| Type | Frame | Sender | Body |
|---|---|---|---|
| `0x30` | `INPUT` | client | 1 to 16 384 terminal bytes ([`nsh_wire/src/session.rs:27-32`](../../userland/nsh_wire/src/session.rs#L27-L32 "data")) |
| `0x31` | `OUTPUT` | server | 1 to 16 384 terminal bytes |
| `0x32` | `WINDOW` | client | `cols: u16`, `rows: u16`, each 1 to 1000 cells ([`nsh_wire/src/session.rs:41-45`](../../userland/nsh_wire/src/session.rs#L41-L45 "window")) |
| `0x33` | `SIGNAL` | client | one byte: 1 `Interrupt`, 2 `End` ([`nsh_wire/src/session_codes.rs:56-59`](../../userland/nsh_wire/src/session_codes.rs#L56-L59 "Signal")) |
| `0x34` | `KEEPALIVE` | both | empty ([nsh-v1-wire-pace.md](nsh-v1-wire-pace.md)) |
| `0x40` | `ESCALATE` | client | `bytes16(1..12 516)`: one `nsh-grant/1` escalation grant ([`nsh_wire/src/escalate.rs:26`](../../userland/nsh_wire/src/escalate.rs#L26 "MAX_GRANT")) |
| `0x41` | `ESCALATE_RESULT` | server | `reason: u16`, `expires_ms: u64` ([`nsh_wire/src/escalate_result.rs:31`](../../userland/nsh_wire/src/escalate_result.rs#L31 "expires_ms")) |
| `0x50` | `EXIT` | server | `status: i32` ([`nsh_wire/src/session_codes.rs:44-47`](../../userland/nsh_wire/src/session_codes.rs#L44-L47 "exit_status")) |
| `0x51` | `RECORD` | server | `last: u8` (0 or 1), then 1 to 16 383 bytes of the record ([`nsh_wire/src/record/part.rs:32-44`](../../userland/nsh_wire/src/record/part.rs#L32-L44 "parse")) |
| `0x52` | `CLOSE` | both | empty ([`nsh_wire/src/session_codes.rs:51-52`](../../userland/nsh_wire/src/session_codes.rs#L51-L52 "empty")) |
| `0x7F` | `ABORT` | both | `reason: u16`, 1 to 5 ([`nsh_wire/src/session_codes.rs:36-37`](../../userland/nsh_wire/src/session_codes.rs#L36-L37 "abort")) |

The type bytes are those of [`nsh_wire/src/kind.rs:31-41`](../../userland/nsh_wire/src/kind.rs#L31-L41 "Input").

- `INPUT` and `OUTPUT` carry at least one byte. The client cuts longer
  input into frames of at most 16 384 bytes ([`nsh_client/src/client/api.rs:30-32`](../../userland/nsh_client/src/client/api.rs#L30-L32 "input")).
- A `WINDOW` with either value outside 1 to 1000 is refused ([`nsh_wire/src/session.rs:49-53`](../../userland/nsh_wire/src/session.rs#L49-L53 "check")).
- A `SIGNAL` with a value other than 1 or 2 is refused, and so is an empty
  one or a longer one ([`nsh_wire/src/session_codes.rs:61-67`](../../userland/nsh_wire/src/session_codes.rs#L61-L67 "signal")).
- `ESCALATE` carries an escalation grant. A base grant is refused
  (`PROTOCOL`) ([`nsh_wire/src/escalate.rs:30`](../../userland/nsh_wire/src/escalate.rs#L30 "Base"),
  [`nsh_wire/src/error.rs:52-56`](../../userland/nsh_wire/src/error.rs#L52-L56 "reason")). Whether it belongs to this session base grant is the
  check of the server ([nsh-v1-roles-checks.md](nsh-v1-roles-checks.md),
  ([`nsh_server/src/server/escalate.rs:40`](../../userland/nsh_server/src/server/escalate.rs#L40 "escalate"))).
- `ESCALATE_RESULT` with `reason` = `OK` (0) must carry `expires_ms` other
  than 0: the time the escalation ends. With any other reason it must carry
  `expires_ms` = 0, and the reason must be one that refuses an escalation
  (16 to 24, 32 to 35) ([`nsh_wire/src/escalate_result.rs:36-41`](../../userland/nsh_wire/src/escalate_result.rs#L36-L41 "check"),
  [`nsh_wire/src/reason_sets.rs:46-47`](../../userland/nsh_wire/src/reason_sets.rs#L46-L47 "refuses_escalation")).
- `EXIT` carries the shell exit status ([`nsh_server/src/server/exit.rs:48`](../../userland/nsh_server/src/server/exit.rs#L48 "Exit")).
- `RECORD` carries one part of the session record. The part flagged
  `last` = 1 ends it ([`nsh_wire/src/record/part.rs:34-37`](../../userland/nsh_wire/src/record/part.rs#L34-L37 "last")). The parts joined in order are one `nsh-record/1`
  ([nsh-v1-record-format.md](nsh-v1-record-format.md)).

- `SIGNAL` reaches the host as it came ([`nsh_server/src/server/session.rs:46`](../../userland/nsh_server/src/server/session.rs#L46 "Signal")). On the
  NONOS host, 1 (`Interrupt`) goes to the shell terminal, and 2 (`End`)
  ends the shell with status 0, so the session ends as any exit does (end
  reason 2) ([`capsule_nsh_front/src/shell.rs:66-68`](../../userland/capsule_nsh_front/src/shell.rs#L66-L68 "Interrupt"),
  [`nsh_server/src/server/exit.rs:32`](../../userland/nsh_server/src/server/exit.rs#L32 "Exit"),
  [`nsh_server/src/end_reason.rs:26`](../../userland/nsh_server/src/end_reason.rs#L26 "Exit")).
- A server that has sent `EXIT` takes no more input: anything the client
  sent before it read `EXIT` is dropped ([`nsh_server/src/server/exit.rs:63`](../../userland/nsh_server/src/server/exit.rs#L63 "end_quietly"),
  [`nsh_server/src/server/feed.rs:29-32`](../../userland/nsh_server/src/server/feed.rs#L29-L32 "dropped")).
- After its own `CLOSE` the client sends nothing more. Any frame but
  `ABORT` after it is out of order ([`nsh_server/src/server/session.rs:36-38`](../../userland/nsh_server/src/server/session.rs#L36-L38 "closing")).
- An `ESCALATE` that arrives while the shell is being stopped is not
  started and not answered; the session `EXIT` follows ([`nsh_server/src/server/escalate.rs:35-36`](../../userland/nsh_server/src/server/escalate.rs#L35-L36 "stopping")).
