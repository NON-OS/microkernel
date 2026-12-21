# nonos-harden: what GO does not mean, and declared limits

This page covers what a GO verdict does not establish, and the declared limits a verdict carries.

## What GO does not mean

- **The image was not booted.** No QEMU run and no device are involved. The
  verdict says so in its `scope` field, every time
  ([`nonos-harden/src/verdict/mod.rs`](../../nonos-harden/src/verdict/mod.rs)). The boot gate is a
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
  The verdict names the commit the receipt names and the tree HEAD. An old
  commit from the history of the tree passes if the tree holds it. The kernel
  rollback index is what protects a device from an older image.
- **The verifiers are only as strong as the tree.** GO is only as good as
  the verifiers in the tree it runs.
- **A declared gap is a limit, not a pass.** A declared gap does not mean
  what it names was checked. Read the limits under the verdict line. A check
  that could not run is never a pass: it makes the verdict NO-GO, and so does
  a verifier that is missing.
- **A development GO exits 5, not 0** ([`nonos-harden/src/exit.rs`](../../nonos-harden/src/exit.rs)). It reads
  `GO (development image, not a release), …` and has
  `"kind": "development"`. Only a release GO exits 0, so a script that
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
`nonos-harden-declared-limits/1`, [`nonos-harden/src/tree/declared.rs`](../../nonos-harden/src/tree/declared.rs), one `<module>: <what>` line each). A
declared gap becomes a limit: it is counted in the verdict line and in the
JSON `limits` field, and listed under the verdict line.

These cases fail the verifier check, and so the verdict is NO-GO:

- A gap that is not on the list, or is declared only for another module.
- A list that is missing or not in its format. The list is read before the
  verifier runs.

[`scripts/check_declared_limits.py`](../../scripts/check_declared_limits.py), run by the static checks, holds the list
to two rules:

- Every line must name a gap that module source still declares, so a line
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
