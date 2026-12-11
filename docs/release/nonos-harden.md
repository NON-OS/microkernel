# nonos-harden: one GO or NO-GO before an image touches a machine

`nonos-harden` is a host command. It runs the verifiers this tree holds over
one sealed release and prints one verdict: **GO** or **NO-GO**, with every
check behind it and the reason each one gives. You can sign the verdict with
your own Ed25519 key. It is never signed with a NONOS key.

```
nonos-harden check --release DIR [--tree DIR] [--format text|json]
                   [--out FILE [--sign-key KEY]]
nonos-harden verify-signature --verdict FILE --signature FILE --public-key KEY
nonos-harden --help | --version
```

Build it with `cargo build --release --manifest-path nonos-harden/Cargo.toml`.
Run it from the checkout that built the release, or pass `--tree`. A
development image from `tools/nonos-dev-image` is built in
`target/dev/tree`, a git repository with throwaway keys, so check it with
`--tree target/dev/tree`.

## What is trusted, and what is not

- **The release directory is untrusted.** That covers everything in it: the
  record (`nonos-release.json`), the receipt, the kernel, the ESP and the
  images. Nothing in it signs the record.
- **The tree is the checkout of the operator.** Its git store (`.git`) is
  trusted to hold the commits it holds. `tree.source` then shows the files on
  disk are those of that commit, except where the seal stages what it writes.
- **The tree is never taken from inside the release.** A tree at or inside
  the release directory is refused (exit 2), whether it was given with
  `--tree` or found from where the command runs. A release cannot bring the
  verifiers that judge it.

## What GO means

GO means all of these were true when the command ran:

1. **Every check passed.** All 13 checks below ran, and every one passed.
2. **The sealed bytes match the record.** Every artifact the release record
   seals has exactly the bytes the record names. A sealed directory holds
   exactly the files listed, no more and no fewer. Links, FIFOs and other
   special files are refused, and every file is opened once, without
   following a link.
3. **The kernel that boots is signed.** The kernel carries the release
   signature the loader checks, and both halves of it, Ed25519 and
   ML-DSA-65, verify under the kernel public keys in the tree, read as the
   seal writes them: `kernel_signing_ed25519.pub` is the raw 32-byte key (the
   the build of loader takes its last 32 bytes), and `kernel_mldsa65.pub` is a
   nonos-sign NONOSPK1 file. The bytes
   verified are the bytes the record seals as `kernel`. The ESP
   `kernel.bin` is those same bytes. The rollback index is the one the record
   names, and a record that names none fails. The NONOSIMG footer is exactly
   what embed-trailer writes, reserved bytes included, and the attestation
   trailer is not empty.
4. **The kernel keys are those of the commit.** For a release, the tree kernel
   public keys (`nonos-data/trust/keys/kernel_*.pub`) are the ones in the
   the commit of receipt. The throwaway of a development image keys pass only as a
   stated limit.
5. **The tree is the release source.** HEAD is the receipt commit or a
   later one. Every tracked file on disk has the bytes, kind and executable
   bit that commit records, and no file it lacks is present. Differences are
   allowed only under `nonos-data/trust/`, `nonos-data/market/` and
   `nonos-data/models/`, which is where the seal stages what it writes.
   - The files are hashed by nonos-harden itself, as git hashes a blob, so
     git filters, index flags and rename detection cannot hide a change.
     Git runs with no system or global configuration.
   - Two kinds of directory are not walked: those named `target` (cargo build
     output) and those named `__pycache__`. The verifiers nonos-harden starts
     never read them: cargo builds into the scratch space of the run, and
     Python caches its bytecode there.
6. **The verifiers pass of the tree.** These are:
   - `nonos-verify` hygiene, trust-chain and supply-chain (built with
     `--locked`)
   - `tools/nix/inputs.py --check`
   - the verify matrix static-checks and proof-crates rows

A GO always carries at least one limit, so it reads with a count. For a
release, exiting 0:

```
GO, 1 declared limit
  limit: release.sealed: does not cover the loader, the ESP other files and the USB and ISO images, past being the bytes the release record names: the record is not signed
```

A development image that passes exits 5, not 0, and reads `GO (development
image, not a release)`, followed by its count of limits:

```
GO (development image, not a release), 4 declared limits
  limit: release.sealed: does not cover the loader, the ESP other files and the USB and ISO images, past being the bytes the release record names: the record is not signed
  limit: release.receipt: does not cover the sealing tree held changes beyond <commit> (the seal stages its trust set first)
  limit: tree.source: does not cover the public keys of the kernel are this development tree, not commit <commit>'s
  limit: verify.trust-chain: does not cover per-capsule field assertions (it needs: expose DecodedManifest fields …)
```

The count is what makes a limited GO impossible to mistake for a plain one.
Each limit is listed right under the verdict line.

## What GO does not mean

- **The image was not booted.** No QEMU run and no device are involved. The
  verdict says so in its `scope` field, every time. The boot gate is a
  separate step.
- **The loader and the images are not tied to the tree.** The loader
  (`BOOTX64.EFI`), the ESP other files, and the USB and ISO images are
  checked only against the record, and the record is not signed. Only the
  kernel is tied to something trusted, through its signature. Every GO says
  this in its first limit.

  What someone who can write the release directory could do with this:
  - replace the loader, the other files of the ESP (its trailer, approvals and
    `boot.cfg`), or the USB or ISO image;
  - rewrite the record and the receipt to match;
  - and still get GO.

  The kernel cannot be replaced this way. The kernel of the ESP must be the signed
  kernel. A substituted loader, however, runs before any check the kernel
  makes: it decides what it loads and what it measures, and on a machine
  without Secure Boot, nothing stops it. So treat a GO as saying nothing
  about the loader or the images, and use media whose provenance you control
  in some other way.

  The planned fix is for the seal to sign the record and for this command to
  verify that signature. It is on the seal list for 0.9.4; until then this
  limit stands.
- **The source is the commit of the receipt, not necessarily the newest one.**
  The verdict names the commit the receipt names and the HEAD of the tree. An old
  commit from the history of the tree passes if the tree holds it. The kernel
  rollback index is what protects a device from an older image.
- **The verifiers are only as strong as the tree.** GO is only as good as
  the verifiers in the tree it runs.
- **A declared gap is a limit, not a pass.** A declared gap does not mean
  what it names was checked. Read the limits under the verdict line. A check
  that could not run is never a pass: it makes the verdict NO-GO, and so does
  a verifier that is missing.
- **A development GO exits 5, not 0.** It reads
  `GO (development image, not a release), …` and has
  `"kind": "development"`. The GO of Only a release exits 0, so a script that
  deploys on exit status 0 alone can never deploy a development image.
  Whether the record says development or release is taken from the record,
  but `release.kind` fails a record that claims a release while carrying
  `nonos-dev-attest`.
- **A signature says who signed which bytes.** It does not make NO-GO into
  GO, and `verify-signature` does not report the verdict.

## Declared limits

A `nonos-verify` module may report parts it does not cover, called *gaps*. A
gap is allowed with GO only if the tree being checked declares it in
`scripts/baselines/declared-limits.txt` (format
`nonos-harden-declared-limits/1`, one `<module>: <what>` line each). A
declared gap becomes a limit: it is counted in the verdict line and in the
JSON `limits` field, and listed under the verdict line.

These cases fail the check of the verifier, and so the verdict is NO-GO:

- A gap that is not on the list, or is declared only for another module.
- A list that is missing or not in its format. The list is read before the
  verifier runs.

`scripts/check_declared_limits.py`, run by the static checks, holds the list
to two rules:

- Every line must name a gap the source of that module still declares, so a line
  goes once its gap is closed.
- No line may be added compared with the previous commit, or with the
  merge-base against `NONOS_BASELINE_BASE` when that is set. The list only
  shrinks.

Today it holds one line, `trust-chain: per-capsule field assertions`. The
other gaps nonos-verify can declare always come with a check that did not
pass, which is NO-GO on its own.

nonos-harden also states three limits of its own, fixed in its code:

- `release.sealed`: the parts only the unsigned record holds. This one is on
  every GO.
- `release.receipt`: a sealing tree that was dirty, or a receipt that
  measured no kernel attestation root. Real seals are always dirty, because
  the seal stages its trust set before it writes the receipt.
- `tree.source`: the kernel keys of a development tree.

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

## The verdict, signing and proofs

[nonos-harden-verdict.md](nonos-harden-verdict.md) gives the verdict format, how a verdict is signed and checked, the exit status, and how the crate is proved, with every mutant and the proof that catches it.
