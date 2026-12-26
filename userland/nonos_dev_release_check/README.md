# nonos_dev_release_check

The check another machine runs on a release of an app built with
`nonos dev` before it enrols the developer root the release names. The
Marketplace fetches the package, the v5 trailer and the receipt of the
build by content hash and hands them here with the release fields; only a
release that passes every check reaches the enrol op. Pure, `no_std` with
`alloc`: no IPC, no fetch, no window.

## What a release names

For an app built with `nonos dev build` and listed with `nonos dev
publish` (`nonos_dev_listing`):

- `package_hash`: BLAKE3-256 of the package, which is the bare ELF the
  build wrote to `out/NAME`.
- `zk_trailer_hash`: BLAKE3-256 of the v5 trailer beside it,
  `out/NAME.trailer` (`nonos_dev_root`).
- `proof_anchors`: the recipe digest (0), BLAKE3-256 of the start tag (1,
  meaningful only on the building machine), the developer root (2), and
  BLAKE3-256 of the receipt of the build (3, abi/receipt_chain.md).
- `required_capabilities`: the manifest phrases the program requires.

## The checks, in order

`check(release, package, trailer, receipt)` returns `Checked` or the
first `Refused`:

1. BLAKE3 of the package is the package hash (`Package`).
2. BLAKE3 of the trailer is the trailer hash (`Trailer`).
3. Anchor 3 names the receipt (`NoReceiptNamed` when absent or zero) and
   BLAKE3 of the receipt is that anchor (`ReceiptHash`).
4. The install gate of `nonos_receipt_check` admits the receipt for the
   package: every step of the receipt check passes, or the refusal carries
   the failed link, field and reason (`ReceiptStep`); a receipt of another
   program is `ReceiptOtherElf`; SHA-256 of the trailer must be the trailer
   digest of link 5 (`ReceiptOtherTrailer`); and link 7 must be a publish
   document (ADR 0003) for the publisher key of the listing
   (`ReceiptOtherPublisher`, also for a machine document, which names no
   developer key).
5. The trailer folds to the developer root, as the build made it and as
   the kernel folds a release at start: the phrases read as a build writes
   them, in table order and none twice (`Capabilities`); anchor 2 names
   the root (`NoRootNamed`); the trailer opens the app slot, 0
   (`NotAppSlot`); and `verify_v5` with the capsule context of the
   measurement, the capability word and epoch 1 reaches the root
   (`NoFold`).

The ELF digest the receipt is admitted for and the measurement the trailer
folds under are the same value: BLAKE3-256 of the whole package, which is
how `nonos_dev_root::app_proof_of` measured it at build and how the spawn
gate measures the image (src/security/capsule_attest/image/measured.rs).

`Checked` carries what the enrol op needs: the measurement, the capability
word, the root and the trailer, and the id (L7) of the admitted receipt
for the install record. `Refused::step` gives the check, 1 to 5, and
`sentence` the plain sentence the window shows.

## Before a publish

The same proof is held on the building machine before `nonos dev publish`
asks the keyring for anything: the manifest must name its folder
([`publish_manifest`](src/publish.rs#L32 "publish_manifest")), and the
recipe, receipt and root the build left must read, with a program its
trailer proves ([`publishable`](src/publish.rs#L59 "publishable")). Each
refusal is the line the Terminal prints.

## Tests

```sh
cd userland/nonos_dev_release_check
cargo test
```

The release in every test is built through the code a build uses: the
Rust template manifest, `nonos_dev_root::app_proof_of` for the trailer and
root, and `nonos_dev_listing` for the release, with anchor 3 added. The
receipt is the one `nonos dev build` writes (`build_shape` of
`nonos_receipt`), quoted at publish by the `NONOSPUB` builder of
`nsh_attest_proofs` (mounted by path) with its scratch test keys.

- `tests/passes.rs`: the release passes and hands back exactly what the
  build made; the phrases read strictly; the slot, epoch and measurement
  are pinned to the kernel source.
- `tests/refused.rs`: one byte of each artifact, a wrong or missing
  receipt anchor, a receipt of another ELF, a receipt with a failed step,
  a machine document, a quote for another developer key and a quoted
  receipt of another trailer, each at its check.
- `tests/fold.rs`: a wrong or missing root anchor, a trailer for another
  root, other caps or a trailer for other caps, and a trailer at another
  slot.
- `tests/say.rs`: every refusal has its own sentence.
- `tests/publish.rs`: a quoted receipt reads back as the one of the build,
  a program its trailer does not prove is refused, and each file that does
  not read has its own line.

## Callers

The Terminal runs the check on a folder another machine published: at
`nonos dev import`, before the market lists anything
([`userland/capsule_terminal/src/command/builtin/dev/import.rs:51`](../capsule_terminal/src/command/builtin/dev/import.rs#L51 "checked")),
and again before each start
([`imported.rs:77`](../capsule_terminal/src/command/builtin/dev/imported.rs#L77 "check")).
Before a publish it runs `publishable` on the build it is about to list
([`publish_read.rs:72`](../capsule_terminal/src/command/builtin/dev/publish_read.rs#L72 "publishable")).

## Limits

A receipt as `nonos dev build` writes it has an empty link 7; only a
publish on a machine with a TPM quotes it, so a release published without
one is refused at check 4, link 7, `document`.
