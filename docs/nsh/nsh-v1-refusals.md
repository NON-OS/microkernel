# nsh/1 refusals

Every refusal is typed on the side that makes it, so that side can log or
show exactly which check failed. The peer is told at most one reason code
([nsh-v1-wire-session.md](nsh-v1-wire-session.md), "Reason codes"), and
only when a key exists to seal it, except the plaintext `VERSION`, `BUSY`,
`UNATTESTED` and `UNENROLLED` before keys.

| Side | Logged or shown locally | Told to the peer |
|---|---|---|
| Client, host refused | The typed refusal: `HostRefusal`, with the `EnrolRefusal`, `AttestRefusal` or failed signature half inside it; `POLICY (<name>)` from the attestation checker. | `ABORT(POLICY)` only. |
| Client, other refusals | The typed `Refusal`. | One code by the table below, or nothing. |
| Server, login | The typed `nsh_roles::Refusal`. | `AUTH_REFUSED(<code>)`. |
| Server, escalation | The typed `nsh_roles::Refusal`. | `ESCALATE_RESULT(<code>, 0)`. |
| Server, table or list | The typed `PolicyError`. | Nothing. |
| Offline checker | The typed `RecordRefusal` or `CkptRefusal`. | No peer. |

Implemented in: [`userland/nsh_client/src/error.rs:20`](../../userland/nsh_client/src/error.rs#L20 "POLICY"), [`userland/nsh_roles/src/refusal.rs:20`](../../userland/nsh_roles/src/refusal.rs#L20 "USER_SIG"), [`userland/nsh_attest/src/refusal.rs:19-20`](../../userland/nsh_attest/src/refusal.rs#L19-L20 "POLICY"). The plaintext codes before keys are those of [`userland/nsh_wire/src/reason_sets.rs:29-30`](../../userland/nsh_wire/src/reason_sets.rs#L29-L30 "before_keys").

## Parts

- [Wire refusals, and the host and enrolment refusals of the client](nsh-v1-refusals-client.md)
- [Attestation refusals and the checker names](nsh-v1-refusals-attest.md)
- [Server refusals: login, escalation, the role table and the revocation list](nsh-v1-refusals-server.md)
- [Server refusals on the connection, offline record refusals and enrolment tool refusals](nsh-v1-refusals-connection.md)
