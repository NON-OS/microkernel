# nsh/1 session frames: what each side may receive

This page covers which frames each side may receive at each stage, what the client sends in the session, and the order in which a session ends.

## What each side may receive

### By stage

| Stage | Receiver | Admits |
|---|---|---|
| `ClientHello` | server | `CLIENT_HELLO` ([`nsh_wire/src/expect.rs:66`](../../userland/nsh_wire/src/expect.rs#L66 "ClientHello")) |
| `ServerHello` | client | `SERVER_HELLO`, plaintext `ABORT` (`VERSION`, `BUSY`, `UNATTESTED`, `UNENROLLED`) ([`nsh_wire/src/expect.rs:67`](../../userland/nsh_wire/src/expect.rs#L67 "ServerHello"), [`nsh_client/src/client/hello.rs:33`](../../userland/nsh_client/src/client/hello.rs#L33 "plain_abort")) |
| `HostProof` | client | `HOST_PROOF`, `ABORT` ([`nsh_wire/src/expect.rs:68`](../../userland/nsh_wire/src/expect.rs#L68 "HostProof")) |
| `UserAuth` | server | `USER_AUTH`, `ABORT` ([`nsh_wire/src/expect.rs:69`](../../userland/nsh_wire/src/expect.rs#L69 "UserAuth")) |
| `AuthResult` | client | `AUTH_OK`, `AUTH_REFUSED`, `ABORT` ([`nsh_wire/src/expect.rs:70`](../../userland/nsh_wire/src/expect.rs#L70 "AuthResult")) |
| `ServerSession` | server | `INPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE`, `ESCALATE`, `CLOSE`, `ABORT` ([`nsh_wire/src/expect.rs:71-72`](../../userland/nsh_wire/src/expect.rs#L71-L72 "ServerSession")) |
| `ClientSession` | client | `OUTPUT`, `KEEPALIVE`, `ESCALATE_RESULT`, `EXIT`, `RECORD`, `CLOSE`, `ABORT` ([`nsh_wire/src/expect.rs:74-75`](../../userland/nsh_wire/src/expect.rs#L74-L75 "ClientSession")) |

A known type outside the set of its stage is refused as out of order and
answered `PROTOCOL` ([`nsh_wire/src/frame.rs:61-62`](../../userland/nsh_wire/src/frame.rs#L61-L62 "admits"),
[`nsh_wire/src/error.rs:56`](../../userland/nsh_wire/src/error.rs#L56 "Protocol")).

### The client in the session

The client keeps three facts while the session runs: how far the ending
has gone (`Running`, `Exited`, `Record`, `RecordDone`), whether an
`ESCALATE` is unanswered, and whether it has sent `CLOSE`
([`nsh_client/src/client/stage.rs:34-48`](../../userland/nsh_client/src/client/stage.rs#L34-L48 "Ending")).

| Frame received | Admitted when | Effect |
|---|---|---|
| `OUTPUT` | ending is `Running` | Output is shown ([`nsh_client/src/client/session.rs:34-35`](../../userland/nsh_client/src/client/session.rs#L34-L35 "Output")). |
| `KEEPALIVE` | ending is `Running` or `Exited` | Nothing ([`nsh_client/src/client/session.rs:59-62`](../../userland/nsh_client/src/client/session.rs#L59-L62 "Keepalive")). |
| `ESCALATE_RESULT` | an `ESCALATE` is unanswered, and ending is `Running` or `Exited` | The escalation is answered ([`nsh_client/src/client/session.rs:37-40`](../../userland/nsh_client/src/client/session.rs#L37-L40 "EscalateResult")). |
| `EXIT` | ending is `Running` | Ending becomes `Exited` ([`nsh_client/src/client/session.rs:42-44`](../../userland/nsh_client/src/client/session.rs#L42-L44 "Exit")). |
| `RECORD` | ending is not `RecordDone` | The part is added. Ending becomes `Record`, or `RecordDone` on the part flagged last ([`nsh_client/src/client/session.rs:46`](../../userland/nsh_client/src/client/session.rs#L46 "Record"), [`nsh_client/src/client/record.rs:37-41`](../../userland/nsh_client/src/client/record.rs#L37-L41 "Record")). |
| `CLOSE` | ending is `RecordDone` | The session ends ([`nsh_client/src/client/session.rs:53-56`](../../userland/nsh_client/src/client/session.rs#L53-L56 "Close")). |
| `ABORT` | always | The session ends ([`nsh_client/src/client/session.rs:64`](../../userland/nsh_client/src/client/session.rs#L64 "Abort")). |

Any other frame in the session is refused as out of order ([`nsh_client/src/client/session.rs:65`](../../userland/nsh_client/src/client/session.rs#L65 "ORDER")).

### What the client sends in the session

| Frame | Allowed when |
|---|---|
| `INPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE` | ending is `Running` and the client has not sent `CLOSE` ([`nsh_client/src/client/api_close.rs:39-43`](../../userland/nsh_client/src/client/api_close.rs#L39-L43 "running")) |
| `ESCALATE` | ending is `Running`, the client has not sent `CLOSE`, and no `ESCALATE` is unanswered ([`nsh_client/src/client/api.rs:59-67`](../../userland/nsh_client/src/client/api.rs#L59-L67 "running")) |
| `CLOSE` | once, at any point of the session ([`nsh_client/src/client/api_close.rs:29-34`](../../userland/nsh_client/src/client/api_close.rs#L29-L34 "Session")) |
| `ABORT` | on a refusal, while a key exists to seal it ([`nsh_client/src/client/end.rs:36-38`](../../userland/nsh_client/src/client/end.rs#L36-L38 "sealer")) |

- Nothing is sent before `AUTH_OK`: every send needs the session stage
  ([`nsh_client/src/client/api_close.rs:41`](../../userland/nsh_client/src/client/api_close.rs#L41 "Session")).
- One escalation at a time: the next `ESCALATE` waits for the answer to
  this one.
- After `CLOSE` the client sends nothing more. The server answers with its
  record and its own `CLOSE`.
- A body the server would refuse (a window out of range, a grant of the
  wrong kind) is not sent, and the session goes on
  ([`nsh_client/src/client/api.rs:47`](../../userland/nsh_client/src/client/api.rs#L47 "Unsendable"),
  [`nsh_client/src/client/api.rs:64`](../../userland/nsh_client/src/client/api.rs#L64 "Unsendable")).

## The ending order

The server ends a session in this order:

1. `EXIT`, when the shell has exited. `OUTPUT` stops at `EXIT`
   ([`nsh_server/src/server/exit.rs:41-48`](../../userland/nsh_server/src/server/exit.rs#L41-L48 "held")).
2. The `RECORD` parts of the record, in order, the last flagged `last` = 1
   ([`nsh_server/src/server/exit.rs:57`](../../userland/nsh_server/src/server/exit.rs#L57 "send_record")).
3. `CLOSE` ([`nsh_server/src/server/exit.rs:59`](../../userland/nsh_server/src/server/exit.rs#L59 "Close")).

- `EXIT` comes before the first `RECORD` part, or not at all. A client
  admits `RECORD` while the ending is `Running`; after the first part it
  admits neither `OUTPUT` nor `EXIT`.
- An `ESCALATE_RESULT` may arrive before `EXIT` or between `EXIT` and the
  first `RECORD` part, never inside the record ([`nsh_client/src/client/session.rs:75-76`](../../userland/nsh_client/src/client/session.rs#L75-L76 "answerable")).
- `CLOSE` is admitted only after the last `RECORD` part. A `CLOSE` before
  it is refused as out of order and answered `ABORT(PROTOCOL)`
  ([`nsh_client/src/client/end.rs:30`](../../userland/nsh_client/src/client/end.rs#L30 "reason")).
- The joined record is held to 64 MiB. A part that would pass it is
  answered `ABORT(LIMIT)` ([`nsh_client/src/client/record.rs:33-34`](../../userland/nsh_client/src/client/record.rs#L33-L34 "MAX_RECORD"),
  [`nsh_wire/src/record/header.rs:28`](../../userland/nsh_wire/src/record/header.rs#L28 "MAX_RECORD"),
  [`nsh_client/src/client/end.rs:33`](../../userland/nsh_client/src/client/end.rs#L33 "RecordLimit")).
- When the last part arrives, the client checks that the record is this
  session: the `session_id` of the header is the one `AUTH_OK` gave, its
  `transcript` is the `TH(SERVER_HELLO)` of this handshake, its `subject` is
  the key digest of the user, and its `doc_hash` is SHA-512 of the document
  `HOST_PROOF` carried. A mismatch is answered `ABORT(PROTOCOL)`
  ([`nsh_client/src/client/record.rs:49-56`](../../userland/nsh_client/src/client/record.rs#L49-L56 "owns"),
  [`nsh_client/src/record/bound.rs:44-55`](../../userland/nsh_client/src/record/bound.rs#L44-L55 "check"),
  [`nsh_client/src/client/end.rs:32`](../../userland/nsh_client/src/client/end.rs#L32 "Record")).
- The client hands the record to its caller
  ([`nsh_client/src/client/record.rs:44`](../../userland/nsh_client/src/client/record.rs#L44 "Record")). It is checked with the
  offline checker ([nsh-v1-record-check.md](nsh-v1-record-check.md), "Checking a record offline").
