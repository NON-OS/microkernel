# nsh/1 checking a record offline

How anyone holding a record, the attestation document and the
keys of the fleet checks the record offline. The format is in
[nsh-v1-record-format.md](nsh-v1-record-format.md); the index is [nsh-v1-record.md](nsh-v1-record.md).

## Checking a record offline

A checker is given the record, the attestation document, the
client policy of the fleet (fleet id, enrolment authorities, withdrawn enrolments, and
the accepted releases its attestation checker holds), any checkpoints,
and optionally the session id, `TH(SERVER_HELLO)` and subject the record
must name.

1. **Parse.** The record parses as `nsh-record/1` with every rule in
   [nsh-v1-record-format.md](nsh-v1-record-format.md).
   If it does not, and no checkpoint is given or it is over 64 MiB, it is
   refused here. If it does not and checkpoints are given, it is checked
   as a record without a footer (below).

   Then the header must name the `session_id`, `transcript`
   (`TH(SERVER_HELLO)`) and `subject` the caller expects, for each one the
   caller names.
2. **The document.** SHA-512 of the document given equals `doc_hash`. The
   document passes steps 1 to 6 of [nsh-v1-attest.md](nsh-v1-attest.md).
   The registry root is bound through the quote, since the
   `extraData` of the quote covers it. A record does not carry the registry entries,
   so the entries of step 7, that of `nsh.front` included, are checked only online.
3. **The challenge.** The challenge is recomputed from the
   `transcript` and `host` of the header, and the document carries it.
4. **The enrolment.** The certificate of the header passes step 4 of
   [nsh-v1-attest.md](nsh-v1-attest.md) against the AK of the document and the
   `host` of the header, and is not revoked. Its host name and expiry are
   checked online only: offline there is no typed host and no clock. PCRs
   0, 1, 2 and 7 in the document equal those of the certificate.
5. **The chain.** Every checkpoint given parses, names the
   `session_id` of the header, and verifies under the `host` of the header. The chain is
   recomputed over the entries. After each entry a checkpoint names, the
   chain equals the `chain` of the checkpoint. Every checkpoint names an entry
   the record holds. The chain after the last entry equals the
   `chain` of the footer.
6. **The signature.** Both halves of the `sig` of the footer verify under the
   `host` of the header.

A record with a footer is complete only if all six steps pass.

### A record without a footer

When the record does not parse whole and checkpoints are given:

- the header must parse, name what the caller expects, and pass steps 2
  to 4;
- every checkpoint must verify;
- entries are read in order while each one parses, has the next `seq`,
  and does not go back in time; the first that does not ends the reading;
- the chain over the entries read must meet every checkpoint, and every
  checkpoint must name an entry that was read.

The record is then reported cut short at the highest `seq` a checkpoint
names. Entries 0 to that `seq` are checked and signed. Nothing after it
is. Such a record is never reported complete.

### The result

A checker reports the `session_id` of the header, `subject` and `start_ms`, and
one verdict:

| Verdict | Meaning |
|---|---|
| complete | All six steps passed. Reports `count`, `end_ms`, `end_reason`, and whether a `BOX` entry is present. |
| cut short at `seq` | No footer. Checked as far as the last checkpoint. Reports whether a `BOX` entry is at or before `seq`. |
| refused | The step that failed. |

It also reports that the registry entries were not checked offline and
that the registry root is bound by the quote.

`nsh-verify-record <file> --doc <doc> --fleet <32 hex> --authority <key>
[--ckpt <file>]... [--revoked <file>]... [--session <32 hex>]
[--subject <128 hex>]` runs this check. An authority key file holds the
raw 1984-byte hybrid key. A revoked file holds 64-byte SHA-512 digests of
withdrawn enrolments.

| Exit code | Meaning |
|---|---|
| 0 | complete |
| 4 | complete, holding a provisional `BOX` entry |
| 3 | cut short |
| 1 | refused |
| 2 | usage |

The live client applies part of this to the record it receives: the
session id, `TH(SERVER_HELLO)`, subject and document hash
([nsh-v1-wire-session.md](nsh-v1-wire-session.md), "The ending order").

Implemented in: `userland/nsh_client/src/record/verify.rs`, `userland/nsh_client/src/record/header.rs`, `userland/nsh_client/src/record/cut.rs`, `userland/nsh_client/src/record/partial.rs`, `userland/nsh_client/src/record/walk.rs`, `userland/nsh_client/src/record/bound.rs`, `userland/nsh_client/src/record/report.rs`, `userland/nsh_client/src/cli/`, `userland/nsh_client/README.md`.
