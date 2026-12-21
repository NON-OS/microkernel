# nsh/1 keys, labels and sealed frames

The key schedule, the labelled digests and how frames are sealed. Framing and
the hellos are in [nsh-v1-wire.md](nsh-v1-wire.md).

## Keys

HKDF is HKDF-SHA-512. `Extract(salt, ikm)` is `HMAC-SHA-512(salt, ikm)`.
`Expand(prk, info, 32)` gives 32 bytes. The info strings carry no
terminating zero byte ([`schedule.rs:35-36`](../../userland/nsh_crypto/src/schedule.rs#L35-L36 "hkdf512_expand")).

The schedule is [`userland/nsh_crypto/src/schedule.rs:40-49`](../../userland/nsh_crypto/src/schedule.rs#L40-L49 "handshake_keys"):

```
hs        = Extract(salt = TH(SERVER_HELLO), ikm = ss)
c2s_hs    = Expand(hs, "nsh/1 c2s hs",   32)
s2c_hs    = Expand(hs, "nsh/1 s2c hs",   32)

ts        = Extract(salt = TH(AUTH_OK), ikm = hs)
c2s_data  = Expand(ts, "nsh/1 c2s data", 32)
s2c_data  = Expand(ts, "nsh/1 s2c data", 32)
```

| Keys | Seal |
|---|---|
| `s2c_hs` | `HOST_PROOF`, `AUTH_OK`, `AUTH_REFUSED`, and the server `ABORT` before `AUTH_OK` ([`hello.rs:42-44`](../../userland/nsh_client/src/client/hello.rs#L42-L44 "handshake_keys")). |
| `c2s_hs` | `USER_AUTH`, and the client `ABORT` before `AUTH_OK`. |
| `s2c_data` | Every server frame after `AUTH_OK` ([`auth.rs:43-45`](../../userland/nsh_client/src/client/auth.rs#L43-L45 "session_keys")). |
| `c2s_data` | Every client frame after `AUTH_OK`. |

- Each direction has its own key. A frame sealed one way does not open the
  other way ([`schedule.rs:19-21`](../../userland/nsh_crypto/src/schedule.rs#L19-L21 "direction")).
- Taking the session keys consumes `hs`, which is then wiped. The
  handshake keys are dropped when the session keys are made ([`auth.rs:40-45`](../../userland/nsh_client/src/client/auth.rs#L40-L45 "hs"), [`secret.rs:41-44`](../../userland/nsh_crypto/src/secret.rs#L41-L44 "Drop")).
- Each new key starts its own frame and byte counts at zero ([`count.rs:33-34`](../../userland/nsh_crypto/src/count.rs#L33-L34 "new")).

Implemented in: [`userland/nsh_crypto/src/schedule.rs:40`](../../userland/nsh_crypto/src/schedule.rs#L40 "handshake_keys"), [`userland/nsh_client/src/client/hello.rs:42`](../../userland/nsh_client/src/client/hello.rs#L42 "handshake_keys"), [`userland/nsh_client/src/client/auth.rs:43`](../../userland/nsh_client/src/client/auth.rs#L43 "session_keys"). Vectors: [`userland/nsh_crypto_proofs/vectors/schedule.txt:11-14`](../../userland/nsh_crypto_proofs/vectors/schedule.txt#L11-L14 "hskey").

## Labels

Every digest a hybrid key signs is `SHA-512(label || inner)` ([`labels.rs:55-59`](../../userland/nsh_crypto/src/labels.rs#L55-L59 "labelled")). Each label
names one purpose and ends in a zero byte, so a signature made for one
purpose cannot be presented for another ([`labels.rs:39-52`](../../userland/nsh_crypto/src/labels.rs#L39-L52 "bytes")).

| Label | Signed by | `inner` |
|---|---|---|
| `nsh/1 host-sig\0` | host keys | `TH(HOST_PROOF without its signatures)` |
| `nsh/1 user-sig\0` | user key | `TH(USER_AUTH without its signatures)` |
| `nsh/1 record-sig\0` | host keys | `SHA-512(record bytes before the footer signature)` |
| `nsh/1 record-ckpt\0` | host keys | `SHA-512(checkpoint bytes before its signature)` |
| `nsh/1 grant\0` | role authority | the bytes of the grant up to and including `issuer` |
| `nsh/1 approve\0` | approver | `SHA-512("nsh/1 grant\0" || the grant bytes up to and including issuer)` |
| `nsh/1 enrol\0` | enrolment authority | the bytes of the certificate before its signature |
| `nsh/1 policy\0` | role authority | the bytes of the role table before its signature |
| `nsh/1 revoke\0` | role authority | the bytes of the revocation list before its signature |
| `nsh/1 client-policy\0` | fleet authority | the signed bytes of `nsh-client-policy/1` ([`verify.rs:77`](../../userland/nsh_attest/src/policy/file/verify.rs#L77 "ClientPolicy")) |

Other fixed strings:

| String | Use |
|---|---|
| `nsh/1 transcript\0` | Start of the transcript chain ([`transcript.rs:26`](../../userland/nsh_crypto/src/transcript.rs#L26 "START")). |
| `nsh/1 attest\0` | Attestation challenge ([nsh-v1-attest.md](nsh-v1-attest.md), [`challenge.rs:25`](../../userland/nsh_crypto/src/challenge.rs#L25 "attest")). |
| `nsh/1 record\0` | Start of the record chain ([nsh-v1-record-chain.md](nsh-v1-record-chain.md), [`walk.rs:46`](../../userland/nsh_client/src/record/walk.rs#L46 "link")). |
| `nsh-enrol challenge\0` | Challenge for an enrolment document ([nsh-v1-attest.md](nsh-v1-attest.md), [`challenge.rs:26`](../../tools/nsh-enrol/src/challenge.rs#L26 "LABEL")). |

Both halves of a hybrid signature sign the same 64-byte digest ([`hybrid.rs:31`](../../userland/nsh_client/src/hybrid.rs#L31 "verify")).

Implemented in: [`userland/nsh_crypto/src/labels.rs:25`](../../userland/nsh_crypto/src/labels.rs#L25 "Label"), [`userland/nsh_crypto/src/challenge.rs:23`](../../userland/nsh_crypto/src/challenge.rs#L23 "attest_challenge"), [`userland/nsh_client/src/record/walk.rs:46`](../../userland/nsh_client/src/record/walk.rs#L46 "link"), [`tools/nsh-enrol/src/challenge.rs:26`](../../tools/nsh-enrol/src/challenge.rs#L26 "LABEL"). Vectors: [`userland/nsh_crypto_proofs/vectors/schedule.txt:16-22`](../../userland/nsh_crypto_proofs/vectors/schedule.txt#L16-L22 "label") (all labels but `policy`, `revoke` and `client-policy`).

## Sealed frames

The sealing is [`userland/nsh_crypto/src/sealer.rs:17-21`](../../userland/nsh_crypto/src/sealer.rs#L17-L21 "ChaCha20"):

```
len  = u32 LE (1 + body length + 16)
out  = len || ChaCha20-Poly1305(key, nonce, aad = len, type || body) || tag
```

| Nonce byte | Value |
|---|---|
| 0 to 3 | zero |
| 4 to 11 | `seq`, `u64` LE ([`count.rs:44-45`](../../userland/nsh_crypto/src/count.rs#L44-L45 "nonce")) |

- `seq` is the number of frames sealed before this one in this direction
  under this key, from 0. It is never sent. Both sides count ([`count.rs:49-51`](../../userland/nsh_crypto/src/count.rs#L49-L51 "advance")).
- The associated data is the four bytes of the length field ([`sealer.rs:51`](../../userland/nsh_crypto/src/sealer.rs#L51 "len")).
- The length field must equal the number of sealed bytes after it, and
  that number must exceed 16. A mismatch is refused even when the tag is
  good ([`opener.rs:48-52`](../../userland/nsh_crypto/src/opener.rs#L48-L52 "fits")).
- A frame with no type byte is never sealed and never opened ([`sealer.rs:45-47`](../../userland/nsh_crypto/src/sealer.rs#L45-L47 "type")).

### Limits per direction

| Limit | Value |
|---|---|
| Frames | 2^32: the last frame has `seq` = 4 294 967 295 ([`count.rs:23`](../../userland/nsh_crypto/src/count.rs#L23 "MAX_SEALED_FRAMES")). |
| Bytes | 2^32 bytes of type and body, summed over the direction ([`count.rs:24`](../../userland/nsh_crypto/src/count.rs#L24 "MAX_SEALED_BYTES")). |

- A frame that would pass either limit is refused and is not counted ([`count.rs:37-43`](../../userland/nsh_crypto/src/count.rs#L37-L43 "Limit")).
- A spent direction cannot seal even an `ABORT`. The session then closes
  without a frame ([`send.rs:39`](../../userland/nsh_client/src/client/send.rs#L39 "Limit"), [`error.rs:33`](../../userland/nsh_client/src/error.rs#L33 "Limit")).
- Nothing is counted until a frame seals or opens ([`sealer.rs:52`](../../userland/nsh_crypto/src/sealer.rs#L52 "advance"), [`opener.rs:60`](../../userland/nsh_crypto/src/opener.rs#L60 "advance")).

### Failure

- Once a frame fails to open, or arrives past a limit, the receiver opens
  no later frame. Nothing after a forged, dropped or reordered frame is
  trusted ([`opener.rs:17-20`](../../userland/nsh_crypto/src/opener.rs#L17-L20 "Opening")).
- The client does not answer a frame that does not open. It ends the
  session without a frame ([`error.rs:31`](../../userland/nsh_client/src/error.rs#L31 "Open")).

Implemented in: [`userland/nsh_crypto/src/sealer.rs:39`](../../userland/nsh_crypto/src/sealer.rs#L39 "seal"), [`userland/nsh_crypto/src/opener.rs:42`](../../userland/nsh_crypto/src/opener.rs#L42 "open"), [`userland/nsh_crypto/src/count.rs:39`](../../userland/nsh_crypto/src/count.rs#L39 "nonce"), [`userland/nsh_client/src/client/send.rs:30`](../../userland/nsh_client/src/client/send.rs#L30 "send"). Vectors: [`userland/nsh_crypto_proofs/vectors/frames.txt:3-8`](../../userland/nsh_crypto_proofs/vectors/frames.txt#L3-L8 "key") (key `00..1f`, `seq` 0, 1, 300 and 4 294 967 295).
