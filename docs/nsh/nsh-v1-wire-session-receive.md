# nsh/1 session frames: what each side may receive

This page covers which frames each side may receive at each stage, what the client sends in the session, and the order in which a session ends.

## What each side may receive

### By stage

| Stage | Receiver | Admits |
|---|---|---|
| `ClientHello` | server | `CLIENT_HELLO` |
| `ServerHello` | client | `SERVER_HELLO`, plaintext `ABORT` (`VERSION`, `BUSY`, `UNATTESTED`, `UNENROLLED`) |
| `HostProof` | client | `HOST_PROOF`, `ABORT` |
| `UserAuth` | server | `USER_AUTH`, `ABORT` |
| `AuthResult` | client | `AUTH_OK`, `AUTH_REFUSED`, `ABORT` |
| `ServerSession` | server | `INPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE`, `ESCALATE`, `CLOSE`, `ABORT` |
| `ClientSession` | client | `OUTPUT`, `KEEPALIVE`, `ESCALATE_RESULT`, `EXIT`, `RECORD`, `CLOSE`, `ABORT` |

A known type outside the set of its stage is refused as out of order and
answered `PROTOCOL`.

Implemented in: `userland/nsh_wire/src/expect.rs`.

### The client in the session

The client keeps three facts while the session runs: how far the ending
has gone (`Running`, `Exited`, `Record`, `RecordDone`), whether an
`ESCALATE` is unanswered, and whether it has sent `CLOSE`.

| Frame received | Admitted when | Effect |
|---|---|---|
| `OUTPUT` | ending is `Running` | Output is shown. |
| `KEEPALIVE` | ending is `Running` or `Exited` | Nothing. |
| `ESCALATE_RESULT` | an `ESCALATE` is unanswered, and ending is `Running` or `Exited` | The escalation is answered. |
| `EXIT` | ending is `Running` | Ending becomes `Exited`. |
| `RECORD` | ending is not `RecordDone` | The part is added. Ending becomes `Record`, or `RecordDone` on the part flagged last. |
| `CLOSE` | ending is `RecordDone` | The session ends. |
| `ABORT` | always | The session ends. |

Any other frame in the session is refused as out of order.

Implemented in: `userland/nsh_client/src/client/stage.rs`, `userland/nsh_client/src/client/session.rs`.

### What the client sends in the session

| Frame | Allowed when |
|---|---|
| `INPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE` | ending is `Running` and the client has not sent `CLOSE` |
| `ESCALATE` | ending is `Running`, the client has not sent `CLOSE`, and no `ESCALATE` is unanswered |
| `CLOSE` | once, at any point of the session |
| `ABORT` | on a refusal, while a key exists to seal it |

- Nothing is sent before `AUTH_OK`.
- One escalation at a time: the next `ESCALATE` waits for the answer to
  this one.
- After `CLOSE` the client sends nothing more. The server answers with its
  record and its own `CLOSE`.
- A body the server would refuse (a window out of range, a grant of the
  wrong kind) is not sent, and the session goes on.

Implemented in: `userland/nsh_client/src/client/api.rs`, `userland/nsh_client/src/client/api_close.rs`.

## The ending order

The server ends a session in this order:

1. `EXIT`, when the shell has exited. `OUTPUT` stops at `EXIT`.
2. The `RECORD` parts of the record, in order, the last flagged `last` = 1.
3. `CLOSE`.

- `EXIT` comes before the first `RECORD` part, or not at all. A client
  admits `RECORD` while the ending is `Running`; after the first part it
  admits neither `OUTPUT` nor `EXIT`.
- An `ESCALATE_RESULT` may arrive before `EXIT` or between `EXIT` and the
  first `RECORD` part, never inside the record.
- `CLOSE` is admitted only after the last `RECORD` part. A `CLOSE` before
  it is refused as out of order and answered `ABORT(PROTOCOL)`.
- The joined record is held to 64 MiB. A part that would pass it is
  answered `ABORT(LIMIT)`.
- When the last part arrives, the client checks that the record is this
  session: the `session_id` of the header is the one `AUTH_OK` gave, its
  `transcript` is the `TH(SERVER_HELLO)` of this handshake, its `subject` is
  the key digest of the user, and its `doc_hash` is SHA-512 of the document
  `HOST_PROOF` carried. A mismatch is answered `ABORT(PROTOCOL)`.
- The client hands the record to its caller. It is checked with the
  offline checker ([nsh-v1-record-check.md](nsh-v1-record-check.md), "Checking a record offline").

Implemented in: `userland/nsh_client/src/client/session.rs`, `userland/nsh_client/src/client/record.rs`, `userland/nsh_client/src/record/bound.rs`.
