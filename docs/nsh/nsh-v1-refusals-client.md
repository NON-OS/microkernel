# nsh/1 refusals: wire and client

This page lists the wire refusals both sides use and the host and enrolment refusals of the client.

## Wire refusals (both sides)

A frame that breaks the wire format is refused with a `WireError`, and each
`WireError` maps to the one reason code the peer is told
([`userland/nsh_wire/src/error.rs:17-18`](../../userland/nsh_wire/src/error.rs#L17-L18 "refusal"), [`error.rs:52-57`](../../userland/nsh_wire/src/error.rs#L52-L57 "reason")).

| `WireError` | Cause | Told |
|---|---|---|
| `Short` | The bytes end before a field ([`error.rs:25`](../../userland/nsh_wire/src/error.rs#L25 "Short")). | `PROTOCOL` |
| `Trailing` | Bytes left after the last field ([`error.rs:27`](../../userland/nsh_wire/src/error.rs#L27 "Trailing")). | `PROTOCOL` |
| `Oversize` | A length over its cap ([`error.rs:29`](../../userland/nsh_wire/src/error.rs#L29 "Oversize")). | `PROTOCOL` |
| `Reserved` | A reserved field or flag is not zero ([`error.rs:31`](../../userland/nsh_wire/src/error.rs#L31 "Reserved")). | `PROTOCOL` |
| `Magic` | Wrong `NSH1` or body magic ([`error.rs:33`](../../userland/nsh_wire/src/error.rs#L33 "Magic")). | `PROTOCOL` |
| `Version` | A hello version or suite ([`error.rs:35`](../../userland/nsh_wire/src/error.rs#L35 "Version")). | `VERSION` ([`error.rs:54`](../../userland/nsh_wire/src/error.rs#L54 "Version")) |
| `BodyVersion` | A body version the reader does not read ([`error.rs:37-39`](../../userland/nsh_wire/src/error.rs#L37-L39 "version")). | `PROTOCOL` |
| `UnknownType` | A frame type no version defines ([`error.rs:41`](../../userland/nsh_wire/src/error.rs#L41 "UnknownType")). | `PROTOCOL` |
| `Order` | A known type that may not arrive now, or not from this side ([`error.rs:43`](../../userland/nsh_wire/src/error.rs#L43 "Order")). | `PROTOCOL` |
| `Value` | A field outside its range, including a reason outside the set of its frame ([`error.rs:45`](../../userland/nsh_wire/src/error.rs#L45 "Value"), [`reason_sets.rs:17-19`](../../userland/nsh_wire/src/reason_sets.rs#L17-L19 "reasons")). | `PROTOCOL` |
| `NoRoom` | the buffer of an encoder is too small for the frame ([`error.rs:47`](../../userland/nsh_wire/src/error.rs#L47 "NoRoom")). | `LIMIT` ([`error.rs:55`](../../userland/nsh_wire/src/error.rs#L55 "Limit")) |

Implemented in: [`userland/nsh_wire/src/error.rs:23`](../../userland/nsh_wire/src/error.rs#L23 "WireError").

## Client refusals

`nsh_client::Refusal` ends the session, except where the table says the
session goes on ([`userland/nsh_client/src/error.rs:26-56`](../../userland/nsh_client/src/error.rs#L26-L56 "Refusal"), [`client/end.rs:28-41`](../../userland/nsh_client/src/client/end.rs#L28-L41 "refuse")).
A code is told only once keys exist to seal it ([`end.rs:36`](../../userland/nsh_client/src/client/end.rs#L36 "sealer")).

| Refusal | Cause | Told to the server |
|---|---|---|
| `Wire(WireError)` | A frame broke the wire format or arrived out of order. | the code of the error, once keys exist; nothing before ([`end.rs:30`](../../userland/nsh_client/src/client/end.rs#L30 "Wire")). |
| `Open` | A sealed frame did not open ([`error.rs:31`](../../userland/nsh_client/src/error.rs#L31 "Open")). | Nothing. |
| `Limit` | A direction is spent ([`error.rs:33`](../../userland/nsh_client/src/error.rs#L33 "Limit")). | Nothing: no frame can be sealed. |
| `Host(HostRefusal)` | The host was refused. | `POLICY` ([`end.rs:31`](../../userland/nsh_client/src/client/end.rs#L31 "Policy")) |
| `AuthRefused(Reason)` | The server refused the login for this reason ([`error.rs:37`](../../userland/nsh_client/src/error.rs#L37 "AuthRefused")). | Nothing. |
| `Aborted(Reason)` | The server ended the session for this reason ([`error.rs:39`](../../userland/nsh_client/src/error.rs#L39 "Aborted")). | Nothing. |
| `Record(Mismatch)` | The record received is not that of this session. | `PROTOCOL` ([`end.rs:32`](../../userland/nsh_client/src/client/end.rs#L32 "Protocol")) |
| `RecordLimit` | The record would pass 64 MiB. | `LIMIT` ([`end.rs:33`](../../userland/nsh_client/src/client/end.rs#L33 "RecordLimit")) |
| `Sign` | the key of the user did not sign ([`error.rs:45`](../../userland/nsh_client/src/error.rs#L45 "Sign")). | Nothing. |
| `Unsendable(WireError)` | The caller asked to send a body the server would refuse. Nothing is sent and the session goes on ([`error.rs:49`](../../userland/nsh_client/src/error.rs#L49 "Unsendable")). | Nothing. |
| `GrantSubject` | The grant is not for the user key the client holds. Found before connecting ([`error.rs:51`](../../userland/nsh_client/src/error.rs#L51 "GrantSubject")). | Nothing. |
| `NotNow` | The call is not one the session allows now. Nothing is sent ([`error.rs:53`](../../userland/nsh_client/src/error.rs#L53 "NotNow")). | Nothing. |
| `Ended` | The session is over ([`error.rs:55`](../../userland/nsh_client/src/error.rs#L55 "Ended")). | Nothing. |

`Mismatch` names the field: `SessionId`, `Transcript`, `Subject`,
`Document` ([`record/bound.rs:35-42`](../../userland/nsh_client/src/record/bound.rs#L35-L42 "Mismatch")).

Implemented in: [`userland/nsh_client/src/error.rs:26`](../../userland/nsh_client/src/error.rs#L26 "Refusal"), [`userland/nsh_client/src/client/end.rs:28`](../../userland/nsh_client/src/client/end.rs#L28 "refuse"), [`userland/nsh_client/src/record/bound.rs:44`](../../userland/nsh_client/src/record/bound.rs#L44 "check").

### HostRefusal

Every `HostRefusal` is told `ABORT(POLICY)`. No credential has been sent
([`userland/nsh_client/src/host_error.rs:22-23`](../../userland/nsh_client/src/host_error.rs#L22-L23 "POLICY")).

| `HostRefusal` | Cause |
|---|---|
| `HostSig(Half)` | The host keys' signature over the transcript; names the half that failed (`Ed25519` or `MlDsa65`) ([`host_error.rs:27`](../../userland/nsh_client/src/host_error.rs#L27 "HostSig"), [`hybrid.rs:26-28`](../../userland/nsh_client/src/hybrid.rs#L26-L28 "Half")). |
| `Attest(AttestRefusal)` | The attestation checker refused the document ([`host_check.rs:44-45`](../../userland/nsh_client/src/host_check.rs#L44-L45 "quoted")). |
| `Challenge` | the challenge of the document, read by the client at the offset the checker gave, is not that of this handshake ([`host_check.rs:47-50`](../../userland/nsh_client/src/host_check.rs#L47-L50 "challenge_at")). |
| `Enrol(EnrolRefusal)` | The enrolment certificate ([`host_check.rs:53`](../../userland/nsh_client/src/host_check.rs#L53 "Enrol")). |
| `FirmwarePcrs` | PCRs 0, 1, 2 and 7 are not the enrolled values ([`host_error.rs:35`](../../userland/nsh_client/src/host_error.rs#L35 "FirmwarePcrs"), [`host_check.rs:57-58`](../../userland/nsh_client/src/host_check.rs#L57-L58 "FirmwarePcrs")). |

Implemented in: [`userland/nsh_client/src/host_error.rs:25`](../../userland/nsh_client/src/host_error.rs#L25 "HostRefusal"), [`userland/nsh_client/src/host_check.rs:37`](../../userland/nsh_client/src/host_check.rs#L37 "check").

### EnrolRefusal

The checks run in this order ([`userland/nsh_client/src/enrol_check.rs:41-66`](../../userland/nsh_client/src/enrol_check.rs#L41-L66 "check")).

| `EnrolRefusal` | Cause |
|---|---|
| `Authority` | The certificate names an authority the policy does not hold ([`enrol_check.rs:42`](../../userland/nsh_client/src/enrol_check.rs#L42 "Authority")). |
| `Sig(Half)` | the signature of the authority; names the half that failed ([`enrol_check.rs:44`](../../userland/nsh_client/src/enrol_check.rs#L44 "Sig")). |
| `Fleet` | Another fleet ([`enrol_check.rs:45-46`](../../userland/nsh_client/src/enrol_check.rs#L45-L46 "fleet_id")). |
| `Ak` | Another AK than those of the quote ([`enrol_check.rs:48-49`](../../userland/nsh_client/src/enrol_check.rs#L48-L49 "ak_public")). |
| `HostKeys` | Other host keys than `HOST_PROOF` ([`enrol_check.rs:51-52`](../../userland/nsh_client/src/enrol_check.rs#L51-L52 "host_keys")). |
| `Revoked` | the SHA-512 of the certificate is in the revoked list of the policy ([`enrol_check.rs:54-56`](../../userland/nsh_client/src/enrol_check.rs#L54-L56 "certificate_digest"), [`enrol_check.rs:70-74`](../../userland/nsh_client/src/enrol_check.rs#L70-L74 "Sha512")). |
| `HostName` | Another host than the one the user typed. Online only ([`enrol_check.rs:58-60`](../../userland/nsh_client/src/enrol_check.rs#L58-L60 "online")). |
| `Expired` | `now_ms >= not_after_ms`. Online only ([`enrol_check.rs:62-63`](../../userland/nsh_client/src/enrol_check.rs#L62-L63 "not_after_ms")). |

Implemented in: [`userland/nsh_client/src/host_error.rs:39`](../../userland/nsh_client/src/host_error.rs#L39 "EnrolRefusal"), [`userland/nsh_client/src/enrol_check.rs:41`](../../userland/nsh_client/src/enrol_check.rs#L41 "check").
