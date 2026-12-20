# nonos-harden: NO-GO, and the checks in the order they run

This page covers what makes a verdict NO-GO and every check the command runs, in order.

## NO-GO

NO-GO means at least one check failed or could not run. The verdict line
names how many checks did not pass and which one was first. For example:

```
NO-GO: 1 of 13 checks did not pass; first release.sealed
```

The reason of each check names what it found, such as the file whose digest
differs or the verifier check that failed.

These cases are also NO-GO:

- No check ran at all.
- The kind of image (release or development) was not established.

## The checks, in the order they run

There is no way to skip a check. A check whose input was not established by
an earlier check reports `not-run`.

| id | passes when |
|---|---|
| `release.record` | `nonos-release.json` is a regular file under 16 MiB, in the `nonos-release/1` shape the seal writes. Every path is relative and plain (no `..`, no root, no `.`, no empty part, no backslash or control character). Every digest is lowercase SHA-256 hex. |
| `release.sealed` | Every sealed artifact has the bytes the record names, and no file is over 64 GiB. A sealed directory holds exactly the listed files. Links are refused anywhere on the path, and files are read through one handle that does not follow a link. It carries the limit for what only the record holds. |
| `release.kind` | The record says release or development. If the record claims a release but carries `nonos-dev-attest`, that is a contradiction and the check fails. |
| `release.receipt` | `build-receipt.json` (`nonos.build.receipt.v1`) found its roots embedded. It measured no missing artifact, and everything it measured is among the sealed bytes. |
| `tree.source` | As in items 4 and 5 above. |
| `tree.ledger` | `nonos-data/trust/MANIFEST.sha256` names every file under the trust set `capsules/`, `keys/` and `policy/`, each with its digest. No file there is missing from the ledger or added beside it. |
| `release.kernel-signature` | As in item 3 above. |
| `tree.build-inputs` | `python3 tools/nix/inputs.py --check` exits 0, within 15 minutes. |
| `verify.hygiene` | The tree declared-limits list reads. Then every check in `nonos-verify hygiene` report passes, every gap it states is declared, and the tool exits 0, all within 1 hour. |
| `verify.trust-chain` | The same, for `nonos-verify trust-chain`. |
| `verify.supply-chain` | The same, for `nonos-verify supply-chain`. |
| `matrix.static-checks` | Every step of the verify matrix `static-checks` row exits 0, within 2 hours. |
| `matrix.proof-crates` | Every step of the `proof-crates` row exits 0, within 10 hours. |

`nonos-verify` exits 0 even when a check could not run. So nonos-harden
reads the report the tool writes, not its exit status:

| report status | result |
|---|---|
| `fail`, or any status other than `pass`, `gap` or `skip` | the check fails |
| `gap` or `skip` | the check is not run |
| a report with no checks | the check is not run |

How each verifier is run:

- It runs in its own process group, with no input.
- Cargo builds into the scratch directory of the run (`CARGO_TARGET_DIR`), and
  Python caches into it too (`PYTHONPYCACHEPREFIX`), never into the tree.
- If it runs past its time limit, it is stopped, with everything it started.
- One that cannot start counts as not run.

Because cargo builds afresh each run, the matrix rows rebuild their crates
every time.
