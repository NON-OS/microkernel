# nsh/1 refusals: wire and client

This page lists the wire refusals both sides use and the host and enrolment refusals of the client.

## Wire refusals (both sides)

A frame that breaks the wire format is refused before any check of who
sent it.

| `WireError` | Cause | Told |
|---|---|---|
| `Short` | The bytes end before a field. | `PROTOCOL` |
| `Trailing` | Bytes left after the last field. | `PROTOCOL` |
| `Oversize` | A length over its cap. | `PROTOCOL` |
| `Reserved` | A reserved field or flag is not zero. | `PROTOCOL` |
| `Magic` | Wrong `NSH1` or body magic. | `PROTOCOL` |
| `Version` | A hello version or suite. | `VERSION` |
| `BodyVersion` | A body version the reader does not read. | `PROTOCOL` |
| `UnknownType` | A frame type no version defines. | `PROTOCOL` |
| `Order` | A known type that may not arrive now, or not from this side. | `PROTOCOL` |
| `Value` | A field outside its range, including a reason outside the set of its frame. | `PROTOCOL` |
| `NoRoom` | the buffer of an encoder is too small for the frame. | `LIMIT` |

Implemented in: `userland/nsh_wire/src/error.rs`.

## Client refusals

`nsh_client::Refusal` ends the session, except where the table says the
session goes on.

| Refusal | Cause | Told to the server |
|---|---|---|
| `Wire(WireError)` | A frame broke the wire format or arrived out of order. | the code of the error, once keys exist; nothing before. |
| `Open` | A sealed frame did not open. | Nothing. |
| `Limit` | A direction is spent. | Nothing: no frame can be sealed. |
| `Host(HostRefusal)` | The host was refused. | `POLICY` |
| `AuthRefused(Reason)` | The server refused the login for this reason. | Nothing. |
| `Aborted(Reason)` | The server ended the session for this reason. | Nothing. |
| `Record(Mismatch)` | The record received is not that of this session. | `PROTOCOL` |
| `RecordLimit` | The record would pass 64 MiB. | `LIMIT` |
| `Sign` | the key of the user did not sign. | Nothing. |
| `Unsendable(WireError)` | The caller asked to send a body the server would refuse. Nothing is sent and the session goes on. | Nothing. |
| `GrantSubject` | The grant is not for the user key the client holds. Found before connecting. | Nothing. |
| `NotNow` | The call is not one the session allows now. Nothing is sent. | Nothing. |
| `Ended` | The session is over. | Nothing. |

`Mismatch` names the field: `SessionId`, `Transcript`, `Subject`,
`Document`.

Implemented in: `userland/nsh_client/src/error.rs`, `userland/nsh_client/src/client/end.rs`, `userland/nsh_client/src/record/bound.rs`.

### HostRefusal

Every `HostRefusal` is told `ABORT(POLICY)`. No credential has been sent.

| `HostRefusal` | Cause |
|---|---|
| `HostSig(Half)` | The host keys' signature over the transcript; names the half that failed (`Ed25519` or `MlDsa65`). |
| `Attest(AttestRefusal)` | The attestation checker refused the document. |
| `Challenge` | the challenge of the document, read by the client at the offset the checker gave, is not that of this handshake. |
| `Enrol(EnrolRefusal)` | The enrolment certificate. |
| `FirmwarePcrs` | PCRs 0, 1, 2 and 7 are not the enrolled values. |

Implemented in: `userland/nsh_client/src/host_error.rs`, `userland/nsh_client/src/host_check.rs`.

### EnrolRefusal

| `EnrolRefusal` | Cause |
|---|---|
| `Authority` | The certificate names an authority the policy does not hold. |
| `Sig(Half)` | the signature of the authority; names the half that failed. |
| `Fleet` | Another fleet. |
| `Ak` | Another AK than those of the quote. |
| `HostKeys` | Other host keys than `HOST_PROOF`. |
| `HostName` | Another host than the one the user typed. Online only. |
| `Expired` | `now_ms >= not_after_ms`. Online only. |
| `Revoked` | the SHA-512 of the certificate is in the revoked list of the policy. |

Implemented in: `userland/nsh_client/src/host_error.rs`, `userland/nsh_client/src/enrol_check.rs`.
