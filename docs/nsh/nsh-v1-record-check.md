# nsh/1 checking a record offline

How anyone holding a record, the attestation document and the
keys of the fleet checks the record offline. The format is in
[nsh-v1-record-format.md](nsh-v1-record-format.md); the index is [nsh-v1-record.md](nsh-v1-record.md).

## Checking a record offline

A checker is given the record, the attestation document, the
client policy of the fleet (fleet id, enrolment authorities, withdrawn enrolments, and
the accepted releases its attestation checker holds), any checkpoints,
and optionally the session id, `TH(SERVER_HELLO)` and subject the record
must name ([`userland/nsh_client/src/record/verify.rs:35`](../../userland/nsh_client/src/record/verify.rs#L35 "verify_record")).

1. **Parse.** The record parses as `nsh-record/1` with every rule in
   [nsh-v1-record-format.md](nsh-v1-record-format.md).
   If it does not, and no checkpoint is given or it is over 64 MiB
   ([`userland/nsh_wire/src/record/header.rs:28`](../../userland/nsh_wire/src/record/header.rs#L28 "MAX_RECORD")), it is
   refused here. If it does not and checkpoints are given, it is checked
   as a record without a footer (below, [`userland/nsh_client/src/record/verify.rs:45`](../../userland/nsh_client/src/record/verify.rs#L45 "record")).

   Then the header must name the `session_id`, `transcript`
   (`TH(SERVER_HELLO)`) and `subject` the caller expects, for each one the
   caller names ([`userland/nsh_client/src/record/bound.rs:44`](../../userland/nsh_client/src/record/bound.rs#L44 "check")).
2. **The document.** SHA-512 of the document given equals `doc_hash`
   ([`userland/nsh_client/src/record/header.rs:35`](../../userland/nsh_client/src/record/header.rs#L35 "doc_hash")). The
   document passes steps 1 to 6 of [nsh-v1-attest.md](nsh-v1-attest.md).
   The registry root is bound through the quote, since the
   `extraData` of the quote covers it. A record does not carry the registry entries,
   so the entries of step 7, that of `nsh.front` included, are checked only online
   ([`userland/nsh_client/src/record/header.rs:39`](../../userland/nsh_client/src/record/header.rs#L39 "entries")).
3. **The challenge.** The challenge is recomputed from the
   `transcript` and `host` of the header, and the document carries it
   ([`userland/nsh_client/src/host_check.rs:43`](../../userland/nsh_client/src/host_check.rs#L43 "attest_challenge")).
4. **The enrolment.** The certificate of the header passes step 4 of
   [nsh-v1-attest.md](nsh-v1-attest.md) against the AK of the document and the
   `host` of the header, and is not revoked. Its host name and expiry are
   checked online only: offline there is no typed host and no clock
   ([`userland/nsh_client/src/record/header.rs:40`](../../userland/nsh_client/src/record/header.rs#L40 "host_check")). PCRs
   0, 1, 2 and 7 in the document equal those of the certificate
   ([`userland/nsh_client/src/host_check.rs:57`](../../userland/nsh_client/src/host_check.rs#L57 "FirmwarePcrs")).
5. **The chain.** Every checkpoint given parses, names the
   `session_id` of the header, and verifies under the `host` of the header
   ([`userland/nsh_client/src/record/cut.rs:49`](../../userland/nsh_client/src/record/cut.rs#L49 "marks")). The chain is
   recomputed over the entries. After each entry a checkpoint names, the
   chain equals the `chain` of the checkpoint. Every checkpoint names an entry
   the record holds ([`userland/nsh_client/src/record/walk.rs:63`](../../userland/nsh_client/src/record/walk.rs#L63 "Beyond")). The chain after the last entry equals the
   `chain` of the footer ([`userland/nsh_client/src/record/verify.rs:55`](../../userland/nsh_client/src/record/verify.rs#L55 "chain")).
6. **The signature.** Both halves of the `sig` of the footer verify under the
   `host` of the header ([`userland/nsh_client/src/record/verify.rs:58`](../../userland/nsh_client/src/record/verify.rs#L58 "RecordSig")).

A record with a footer is complete only if all six steps pass.

### A record without a footer

When the record does not parse whole and checkpoints are given
([`userland/nsh_client/src/record/cut.rs:29`](../../userland/nsh_client/src/record/cut.rs#L29 "cut_short")):

- the header must parse, name what the caller expects, and pass steps 2
  to 4;
- every checkpoint must verify;
- entries are read in order while each one parses, has the next `seq`,
  and does not go back in time; the first that does not ends the reading
  ([`userland/nsh_client/src/record/partial.rs:46`](../../userland/nsh_client/src/record/partial.rs#L46 "next"));
- the chain over the entries read must meet every checkpoint, and every
  checkpoint must name an entry that was read.

The record is then reported cut short at the highest `seq` a checkpoint
names ([`userland/nsh_client/src/record/cut.rs:43`](../../userland/nsh_client/src/record/cut.rs#L43 "seq")). Entries 0 to that `seq` are checked and signed. Nothing after it
is. Such a record is never reported complete ([`userland/nsh_client/src/record/verdict.rs:38`](../../userland/nsh_client/src/record/verdict.rs#L38 "CutShort")).

### The result

A checker reports the `session_id` of the header, `subject` and `start_ms`, and
one verdict ([`userland/nsh_client/src/record/cut.rs:53`](../../userland/nsh_client/src/record/cut.rs#L53 "report"), [`userland/nsh_client/src/record/verdict.rs:25`](../../userland/nsh_client/src/record/verdict.rs#L25 "Verdict")):

| Verdict | Meaning |
|---|---|
| complete | All six steps passed. Reports `count`, `end_ms`, `end_reason`, and whether a `BOX` entry is present. |
| cut short at `seq` | No footer. Checked as far as the last checkpoint. Reports whether a `BOX` entry is at or before `seq`. |
| refused | The step that failed. |

It also reports that the registry entries were not checked offline and
that the registry root is bound by the quote
([`userland/nsh_client/src/record/cut.rs:55`](../../userland/nsh_client/src/record/cut.rs#L55 "RootThroughQuote"), [`userland/nsh_client/src/cli/out.rs:29`](../../userland/nsh_client/src/cli/out.rs#L29 "registry")).

`nsh-verify-record <file> --doc <doc> --fleet <32 hex> --authority <key>
[--ckpt <file>]... [--revoked <file>]... [--session <32 hex>]
[--subject <128 hex>]` runs this check ([`userland/nsh_client/src/cli/args.rs:41`](../../userland/nsh_client/src/cli/args.rs#L41 "doc")). An authority key file holds the
raw 1984-byte hybrid key ([`userland/nsh_client/src/cli/mod.rs:48`](../../userland/nsh_client/src/cli/mod.rs#L48 "authority")). A revoked file holds 64-byte SHA-512 digests of
withdrawn enrolments ([`userland/nsh_client/src/cli/mod.rs:59`](../../userland/nsh_client/src/cli/mod.rs#L59 "digests")).

Exit codes ([`userland/nsh_client/src/cli/out.rs:31`](../../userland/nsh_client/src/cli/out.rs#L31 "show"), usage
[`userland/nsh_client/src/cli/mod.rs:39`](../../userland/nsh_client/src/cli/mod.rs#L39 "USAGE")):

| Exit code | Meaning |
|---|---|
| 0 | complete |
| 4 | complete, holding a provisional `BOX` entry |
| 3 | cut short |
| 1 | refused |
| 2 | usage |

The live client applies part of this to the record it receives: the
session id, `TH(SERVER_HELLO)`, subject and document hash
([nsh-v1-wire-session.md](nsh-v1-wire-session.md), "The ending order";
[`userland/nsh_client/src/client/record.rs:51`](../../userland/nsh_client/src/client/record.rs#L51 "bound")).
