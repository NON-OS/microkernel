# nsh/1 refusals: the connection, records and enrolment tool

This page lists the server refusals on the connection, the refusals of the offline record checker, and those of the enrolment tool.

### The connection

What `nsh_server` logs (`Why`) and what it tells the client. A refusal
before keys exist is told only as `VERSION`; everything else then is closed
without a frame.

| `Why` | Cause | Told |
|---|---|---|
| `Wire(e)` | A frame broke the wire format or came out of order. | `ABORT(VERSION)` in plaintext for a hello of another version or suite; otherwise `ABORT(e code)` once keys exist, and nothing before. |
| `Open` | A sealed frame did not open. | nothing |
| `Limit` | A direction is spent. | nothing |
| `HandshakeTime` | The handshake ran past the deadline of the host. | `ABORT(LIMIT)` once keys exist, and nothing before. |
| `Attest(fault)` | The kernel could not attest, or answered with a document or entries no client could accept. | `ABORT(BUSY)` |
| `Sign` | The host keys did not sign. | nothing |
| `Rand` | The entropy source failed. | nothing |
| `Policy(e)` | The revocation list is not one the table trusts. | `AUTH_REFUSED(REVOCATION_STALE)`, or `ESCALATE_RESULT(REVOCATION_STALE)` |
| `Login(r)` | The role table refused the login. | `AUTH_REFUSED(r code)` |
| `Escalation(r)` | The role table refused an escalation. The session goes on. | `ESCALATE_RESULT(r code)` |
| `Denied` | The host could not start an admitted session or escalation. | `ABORT(BUSY)` |
| `Aborted(code)` | The client sent `ABORT`. | nothing |

Before the server exists for a connection, the host itself may turn it away
(nsh.front, `capsule_nsh_front/src/unready.rs`), in plaintext, and says the
whole reason on its serial console:

| Host refusal | Cause | Told |
|---|---|---|
| `NoTpm` | The machine has no TPM: no host keys, no attestation. | `ABORT(UNATTESTED)` |
| `NoAnswer` | nsh.attest gave no host keys or records now. | `ABORT(BUSY)` |
| `Missing` | The machine holds no enrolment, role table, anchor or revocation list under /nonos/nsh. | `ABORT(UNENROLLED)` |
| `Enrol` | /nonos/nsh/enrol is not an `nsh-enrol/1` certificate. | `ABORT(UNENROLLED)` |
| `Table(e)` | The role table or revocation list does not open. | `ABORT(UNENROLLED)` |
| `Older` | The role table or revocation list is older than one this boot already served under. | `ABORT(UNENROLLED)` |

A session that ran is ended with its record signed and kept, whatever
ended it; the end reason of the footer is in [nsh-v1-record.md](nsh-v1-record.md).

Implemented in: `userland/nsh_server/src/why.rs`, `userland/nsh_server/src/server/end.rs`.

## Offline record refusals

The record checker has no peer. It reports the refusal and the step.

| `RecordRefusal` | Step | Cause |
|---|---|---|
| `Parse(WireError)` | 1 | The record does not parse, and there is no checkpoint to check a footerless record against. |
| `Unbound(Mismatch)` | 1 | The header names another session, handshake or user than expected. |
| `DocHash` | 2 | The document given is not the one the header names. |
| `Host(HostRefusal)` | 2 to 4 | The document, the challenge, the enrolment or the firmware PCRs. |
| `Chain` | 5 | The chain does not recompute to the value of the footer. |
| `Sig(Half)` | 6 | The host keys' signature over the footer. |
| `Ckpt(CkptRefusal)` | 5 | A checkpoint. |

| `CkptRefusal` | Cause |
|---|---|
| `Parse(WireError)` | The checkpoint does not parse. |
| `Session` | It names another session than those of the record. |
| `Sig(Half)` | The host keys' signature over it. |
| `Beyond` | It covers an entry the record does not hold. |
| `Chain` | The chain after its entry is not the value it signs. |

Implemented in: `userland/nsh_client/src/record/verdict.rs`, `userland/nsh_client/src/record/ckpt.rs`, `userland/nsh_client/src/record/walk.rs`.

## Enrolment tool refusals

`nsh-enrol` refuses to make or sign a certificate the client would then
refuse. Each refusal is shown to the operator and nothing is written.

| `Error` | Cause |
|---|---|
| `Doc(<name>)` | The document failed one of the checks of the client; shown by the name of the checker. |
| `Challenge` | The document answers another challenge. |
| `Ak` | the AK of the document is not the one the registrar activated. |
| `Replay(i)` | The log does not replay to PCR *i*. |
| `NoLoader` | No release loader is in PCR 4. |
| `BootApplications(n)` | More than 8 boot applications. |
| `Unexpected(digest)` | A PCR 4 application the operator did not expect. |
| `Value(what)` | An invalid host name, fleet id, validity, body or other value. |
| `KeyFile` | A key file this tool did not write. |
| `Randomness` | No randomness, or signing failed. |
| `SelfCheck` | The certificate made does not verify. |

Implemented in: `tools/nsh-enrol/src/error.rs`.
