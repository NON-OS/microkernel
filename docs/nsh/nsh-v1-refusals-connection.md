# nsh/1 refusals: the connection, records and enrolment tool

This page lists the server refusals on the connection, the refusals of the offline record checker, and those of the enrolment tool.

### The connection

What `nsh_server` logs (`Why`) and what it tells the client
([`userland/nsh_server/src/why.rs:25-63`](../../userland/nsh_server/src/why.rs#L25-L63 "Why"), [`server/end.rs:30-35`](../../userland/nsh_server/src/server/end.rs#L30-L35 "refuse")). Before keys
exist the server itself tells only `VERSION`, in plaintext, for a hello of
another version ([`server/hello.rs:38-39`](../../userland/nsh_server/src/server/hello.rs#L38-L39 "plain_abort")); any other refusal then
closes without a frame, since sending needs the sealer ([`server/send.rs:33`](../../userland/nsh_server/src/server/send.rs#L33 "sealer")).

| `Why` | Cause | Told |
|---|---|---|
| `Wire(e)` | A frame broke the wire format or came out of order ([`why.rs:27`](../../userland/nsh_server/src/why.rs#L27 "Wire")). | `ABORT(VERSION)` in plaintext for a hello of another version or suite; otherwise `ABORT(e code)` once keys exist, and nothing before ([`why.rs:57`](../../userland/nsh_server/src/why.rs#L57 "reason")). |
| `Open` | A sealed frame did not open ([`why.rs:29`](../../userland/nsh_server/src/why.rs#L29 "Open")). | nothing |
| `Limit` | A direction is spent ([`why.rs:31`](../../userland/nsh_server/src/why.rs#L31 "Limit")). | nothing |
| `HandshakeTime` | The handshake ran past the deadline of the host ([`why.rs:33`](../../userland/nsh_server/src/why.rs#L33 "HandshakeTime")). | `ABORT(LIMIT)` once keys exist, and nothing before ([`why.rs:58`](../../userland/nsh_server/src/why.rs#L58 "Limit")). |
| `Attest(fault)` | The kernel could not attest, or answered with a document or entries no client could accept ([`host.rs:41-47`](../../userland/nsh_server/src/host.rs#L41-L47 "AttestFault")). | `ABORT(BUSY)` ([`why.rs:59`](../../userland/nsh_server/src/why.rs#L59 "Busy")) |
| `Sign` | The host keys did not sign ([`why.rs:37`](../../userland/nsh_server/src/why.rs#L37 "Sign")). | nothing |
| `Rand` | The entropy source failed ([`why.rs:39`](../../userland/nsh_server/src/why.rs#L39 "Rand")). | nothing |
| `Policy(e)` | The revocation list is not one the table trusts ([`why.rs:42`](../../userland/nsh_server/src/why.rs#L42 "Policy")). | `AUTH_REFUSED(REVOCATION_STALE)` ([`auth_end.rs:30-31`](../../userland/nsh_server/src/server/auth_end.rs#L30-L31 "RevocationStale")), or `ESCALATE_RESULT(REVOCATION_STALE)` ([`escalate.rs:57-58`](../../userland/nsh_server/src/server/escalate.rs#L57-L58 "RevocationStale")) |
| `Login(r)` | The role table refused the login ([`why.rs:44`](../../userland/nsh_server/src/why.rs#L44 "Login")). | `AUTH_REFUSED(r code)` ([`auth_end.rs:36`](../../userland/nsh_server/src/server/auth_end.rs#L36 "AuthRefused")) |
| `Escalation(r)` | The role table refused an escalation. The session goes on ([`why.rs:46`](../../userland/nsh_server/src/why.rs#L46 "Escalation")). | `ESCALATE_RESULT(r code)` ([`escalate.rs:67`](../../userland/nsh_server/src/server/escalate.rs#L67 "EscalateResult")) |
| `Denied` | The host could not start an admitted session or escalation ([`why.rs:48`](../../userland/nsh_server/src/why.rs#L48 "Denied")). | `ABORT(BUSY)` ([`why.rs:59`](../../userland/nsh_server/src/why.rs#L59 "Denied")) |
| `Aborted(code)` | The client sent `ABORT` ([`auth_end.rs:44`](../../userland/nsh_server/src/server/auth_end.rs#L44 "Aborted")). | nothing |

Before the server exists for a connection, the host itself may turn it away
(nsh.front, [`userland/capsule_nsh_front/src/unready.rs:32-46`](../../userland/capsule_nsh_front/src/unready.rs#L32-L46 "Unready")), in plaintext, and says the
whole reason on its serial console as a `[NSH-FRONT] turned away:` line
([`unready.rs:61-78`](../../userland/capsule_nsh_front/src/unready.rs#L61-L78 "line")):

| Host refusal | Cause | Told |
|---|---|---|
| `NoTpm` | The machine has no TPM: no host keys, no attestation ([`unready.rs:34`](../../userland/capsule_nsh_front/src/unready.rs#L34 "NoTpm")). | `ABORT(UNATTESTED)` ([`unready.rs:52`](../../userland/capsule_nsh_front/src/unready.rs#L52 "Unattested")) |
| `NoAnswer` | nsh.attest gave no host keys or records now ([`unready.rs:36`](../../userland/capsule_nsh_front/src/unready.rs#L36 "NoAnswer")). | `ABORT(BUSY)` ([`unready.rs:53`](../../userland/capsule_nsh_front/src/unready.rs#L53 "Busy")) |
| `Missing` | The machine holds no enrolment, role table, anchor or revocation list under /nonos/nsh ([`unready.rs:65-67`](../../userland/capsule_nsh_front/src/unready.rs#L65-L67 "Missing")). | `ABORT(UNENROLLED)` ([`unready.rs:55`](../../userland/capsule_nsh_front/src/unready.rs#L55 "Unenrolled")) |
| `Enrol` | /nonos/nsh/enrol is not an `nsh-enrol/1` certificate ([`unready.rs:74`](../../userland/capsule_nsh_front/src/unready.rs#L74 "Enrol")). | `ABORT(UNENROLLED)` |
| `Table(e)` | The role table or revocation list does not open ([`unready.rs:42`](../../userland/capsule_nsh_front/src/unready.rs#L42 "Table")). | `ABORT(UNENROLLED)` |
| `Older` | The role table or revocation list is older than one this boot already served under ([`unready.rs:45`](../../userland/capsule_nsh_front/src/unready.rs#L45 "Older")). | `ABORT(UNENROLLED)` |

A session that ran is ended with its record signed and handed to the host,
whatever ended it ([`end.rs:41-42`](../../userland/nsh_server/src/server/end.rs#L41-L42 "close_record")); the end reason of the footer is in [nsh-v1-record.md](nsh-v1-record.md).

Implemented in: [`userland/nsh_server/src/why.rs:25`](../../userland/nsh_server/src/why.rs#L25 "Why"), [`userland/nsh_server/src/server/end.rs:30`](../../userland/nsh_server/src/server/end.rs#L30 "refuse").

## Offline record refusals

The record checker has no peer. It reports the refusal and the step
([`userland/nsh_client/src/record/verdict.rs:42-58`](../../userland/nsh_client/src/record/verdict.rs#L42-L58 "RecordRefusal")).

| `RecordRefusal` | Step | Cause |
|---|---|---|
| `Parse(WireError)` | 1 | The record does not parse, and there is no checkpoint to check a footerless record against ([`verdict.rs:45`](../../userland/nsh_client/src/record/verdict.rs#L45 "Parse")). |
| `Unbound(Mismatch)` | 1 | The header names another session, handshake or user than expected ([`verdict.rs:47`](../../userland/nsh_client/src/record/verdict.rs#L47 "Unbound")). |
| `DocHash` | 2 | The document given is not the one the header names ([`verdict.rs:49`](../../userland/nsh_client/src/record/verdict.rs#L49 "DocHash")). |
| `Host(HostRefusal)` | 2 to 4 | The document, the challenge, the enrolment or the firmware PCRs ([`verdict.rs:52`](../../userland/nsh_client/src/record/verdict.rs#L52 "Host")). |
| `Chain` | 5 | The chain does not recompute to the value of the footer ([`verdict.rs:54`](../../userland/nsh_client/src/record/verdict.rs#L54 "Chain")). |
| `Sig(Half)` | 6 | The host keys' signature over the footer ([`verdict.rs:56`](../../userland/nsh_client/src/record/verdict.rs#L56 "Sig")). |
| `Ckpt(CkptRefusal)` | 5 | A checkpoint ([`verdict.rs:57`](../../userland/nsh_client/src/record/verdict.rs#L57 "Ckpt")). |

| `CkptRefusal` | Cause |
|---|---|
| `Parse(WireError)` | The checkpoint does not parse ([`ckpt.rs:41`](../../userland/nsh_client/src/record/ckpt.rs#L41 "Parse")). |
| `Session` | It names another session than those of the record ([`ckpt.rs:43`](../../userland/nsh_client/src/record/ckpt.rs#L43 "Session")). |
| `Sig(Half)` | The host keys' signature over it ([`ckpt.rs:47`](../../userland/nsh_client/src/record/ckpt.rs#L47 "Sig")). |
| `Beyond` | It covers an entry the record does not hold ([`walk.rs:63`](../../userland/nsh_client/src/record/walk.rs#L63 "Beyond")). |
| `Chain` | The chain after its entry is not the value it signs ([`walk.rs:55`](../../userland/nsh_client/src/record/walk.rs#L55 "Chain")). |

Implemented in: [`userland/nsh_client/src/record/verdict.rs:42`](../../userland/nsh_client/src/record/verdict.rs#L42 "RecordRefusal"), [`userland/nsh_client/src/record/ckpt.rs:38`](../../userland/nsh_client/src/record/ckpt.rs#L38 "check"), [`userland/nsh_client/src/record/walk.rs:40`](../../userland/nsh_client/src/record/walk.rs#L40 "walk").

## Enrolment tool refusals

`nsh-enrol` refuses to make or sign a certificate the client would then
refuse ([`tools/nsh-enrol/src/error.rs:17-18`](../../tools/nsh-enrol/src/error.rs#L17-L18 "refusal")). Each refusal is shown to the operator by its line
([`error.rs:58-78`](../../tools/nsh-enrol/src/error.rs#L58-L78 "Display")).

| `Error` | Cause |
|---|---|
| `Doc(<name>)` | The document failed one of the checks of the client; shown by the name of the checker ([`error.rs:25`](../../tools/nsh-enrol/src/error.rs#L25 "Doc"), [`error.rs:61`](../../tools/nsh-enrol/src/error.rs#L61 "Doc")). |
| `Challenge` | The document answers another challenge ([`error.rs:27`](../../tools/nsh-enrol/src/error.rs#L27 "Challenge")). |
| `Ak` | the AK of the document is not the one the registrar activated ([`error.rs:29`](../../tools/nsh-enrol/src/error.rs#L29 "Ak")). |
| `Replay(i)` | The log does not replay to PCR *i* ([`error.rs:30-31`](../../tools/nsh-enrol/src/error.rs#L30-L31 "Replay")). |
| `NoLoader` | No release loader is in PCR 4 ([`error.rs:33`](../../tools/nsh-enrol/src/error.rs#L33 "NoLoader")). |
| `BootApplications(n)` | More than 8 boot applications ([`error.rs:66`](../../tools/nsh-enrol/src/error.rs#L66 "BootApplications")). |
| `Unexpected(digest)` | A PCR 4 application the operator did not expect ([`error.rs:37`](../../tools/nsh-enrol/src/error.rs#L37 "Unexpected")). |
| `Value(what)` | An invalid host name, fleet id, validity or other value ([`error.rs:39`](../../tools/nsh-enrol/src/error.rs#L39 "Value")). |
| `KeyFile` | A key file this tool did not write ([`error.rs:41`](../../tools/nsh-enrol/src/error.rs#L41 "KeyFile")). |
| `Randomness` | No randomness, or signing failed ([`error.rs:43`](../../tools/nsh-enrol/src/error.rs#L43 "Randomness")). |
| `SelfCheck` | The certificate made does not verify; nothing is written ([`error.rs:45`](../../tools/nsh-enrol/src/error.rs#L45 "SelfCheck")). |
| `Ek(e)` | The EK certificate does not lead to a pinned TPM vendor root, or names another key ([`error.rs:48`](../../tools/nsh-enrol/src/error.rs#L48 "Ek")). |
| `Activation` | The answer of the machine is not the credential it was sent ([`error.rs:50`](../../tools/nsh-enrol/src/error.rs#L50 "Activation")). |
| `ClientPolicy(e)` | A client would refuse the client policy made; nothing is written ([`error.rs:53`](../../tools/nsh-enrol/src/error.rs#L53 "ClientPolicy")). |

Implemented in: [`tools/nsh-enrol/src/error.rs:23`](../../tools/nsh-enrol/src/error.rs#L23 "Error").
