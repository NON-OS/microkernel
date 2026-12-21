# nonos-harden: NO-GO, and the checks in the order they run

This page covers what makes a verdict NO-GO and every check the command runs, in order.

## NO-GO

NO-GO means at least one check failed or could not run. The verdict line
names how many checks did not pass and which one was first
([`nonos-harden/src/verdict/decide.rs:37`](../../nonos-harden/src/verdict/decide.rs#L37 "format")). For example:

```
NO-GO: 1 of 13 checks did not pass; first release.sealed
```

The reason of each check names what it found, such as the file whose digest
differs or the verifier check that failed.

These cases are also NO-GO:

- No check ran at all ([`nonos-harden/src/verdict/decide.rs:31`](../../nonos-harden/src/verdict/decide.rs#L31 "into")).
- The kind of image (release or development) was not established
  ([`nonos-harden/src/verdict/decide.rs:42`](../../nonos-harden/src/verdict/decide.rs#L42 "into")).

## The checks, in the order they run

There is no way to skip a check: the command runs every step of one fixed
list ([`nonos-harden/src/plan.rs:30-44`](../../nonos-harden/src/plan.rs#L30-L44 "STEPS")). A check whose input was not established by
an earlier check reports `not-run`.

| id | passes when |
|---|---|
| `release.record` ([`nonos-harden/src/release/load.rs:28`](../../nonos-harden/src/release/load.rs#L28 "ID")) | `nonos-release.json` is a regular file under 16 MiB ([`nonos-harden/src/release/record.rs:27`](../../nonos-harden/src/release/record.rs#L27 "MAX_BYTES")), in the `nonos-release/1` shape the seal writes. Every path is relative and plain (no `..`, no root, no `.`, no empty part, no backslash or control character). Every digest is lowercase SHA-256 hex. |
| `release.sealed` ([`nonos-harden/src/release/sealed.rs:30`](../../nonos-harden/src/release/sealed.rs#L30 "ID")) | Every sealed artifact has the bytes the record names, and no file is over 64 GiB ([`nonos-harden/src/hash.rs:26`](../../nonos-harden/src/hash.rs#L26 "MAX_FILE")). A sealed directory holds exactly the listed files. Links are refused anywhere on the path, and files are read through one handle that does not follow a link ([`nonos-harden/src/release/read.rs:31`](../../nonos-harden/src/release/read.rs#L31 "O_NOFOLLOW")). It carries the limit for what only the record holds. |
| `release.kind` ([`nonos-harden/src/release/kind.rs:25`](../../nonos-harden/src/release/kind.rs#L25 "ID")) | The record says release or development. If the record claims a release but carries `nonos-dev-attest` ([`nonos-harden/src/release/kind.rs:28`](../../nonos-harden/src/release/kind.rs#L28 "DEV_ATTEST")), that is a contradiction and the check fails. |
| `release.receipt` ([`nonos-harden/src/release/receipt_check.rs:28`](../../nonos-harden/src/release/receipt_check.rs#L28 "ID")) | `build-receipt.json` (`nonos.build.receipt.v1`) found its roots embedded. It measured no missing artifact, and everything it measured is among the sealed bytes. |
| `tree.source` ([`nonos-harden/src/tree/source.rs:29`](../../nonos-harden/src/tree/source.rs#L29 "ID")) | As in items 4 and 5 above. |
| `tree.ledger` ([`nonos-harden/src/tree/ledger.rs:28`](../../nonos-harden/src/tree/ledger.rs#L28 "ID")) | `nonos-data/trust/MANIFEST.sha256` names every file under the trust set `capsules/`, `keys/` and `policy/`, each with its digest. No file there is missing from the ledger or added beside it. |
| `release.kernel-signature` ([`nonos-harden/src/release/kernel_check.rs:33`](../../nonos-harden/src/release/kernel_check.rs#L33 "ID")) | As in item 3 above. |
| `tree.build-inputs` ([`nonos-harden/src/tree/inputs.rs:28`](../../nonos-harden/src/tree/inputs.rs#L28 "ID")) | `python3 tools/nix/inputs.py --check` exits 0, within 15 minutes ([`nonos-harden/src/tree/inputs.rs:29`](../../nonos-harden/src/tree/inputs.rs#L29 "LIMIT")). |
| `verify.hygiene` | The tree declared-limits list reads. Then every check in `nonos-verify hygiene` report passes, every gap it states is declared, and the tool exits 0, all within 1 hour ([`nonos-harden/src/tree/verify.rs:31`](../../nonos-harden/src/tree/verify.rs#L31 "LIMIT")). |
| `verify.trust-chain` | The same, for `nonos-verify trust-chain`. |
| `verify.supply-chain` | The same, for `nonos-verify supply-chain`. |
| `matrix.static-checks` | Every step of the verify matrix `static-checks` row exits 0, within 2 hours ([`nonos-harden/src/tree/matrix.rs:37`](../../nonos-harden/src/tree/matrix.rs#L37 "row")). |
| `matrix.proof-crates` | Every step of the `proof-crates` row exits 0, within 10 hours ([`nonos-harden/src/tree/matrix.rs:40`](../../nonos-harden/src/tree/matrix.rs#L40 "row")). |

`nonos-verify` exits 0 even when a check could not run. So nonos-harden
reads the report the tool writes, not its exit status:

| report status | result |
|---|---|
| `fail`, or any status other than `pass`, `gap` or `skip` | the check fails |
| `gap` or `skip` | the check is not run ([`nonos-harden/src/tree/judge.rs:28`](../../nonos-harden/src/tree/judge.rs#L28 "UNRUN")) |
| a report with no checks | the check is not run |

How each verifier is run:

- It runs in its own process group, with no input
  ([`nonos-harden/src/tree/system.rs:42`](../../nonos-harden/src/tree/system.rs#L42 "process_group")).
- Cargo builds into the scratch directory of the run (`CARGO_TARGET_DIR`), and
  Python caches into it too (`PYTHONPYCACHEPREFIX`), never into the tree
  ([`nonos-harden/src/tree/system.rs:40-41`](../../nonos-harden/src/tree/system.rs#L40-L41 "CARGO_TARGET_DIR")).
- If it runs past its time limit, it is stopped, with everything it started.
- One that cannot start counts as not run.

Because cargo builds afresh each run, the matrix rows rebuild their crates
every time.
