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
   program is `ReceiptOtherElf`.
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
gate measures the image (src/security/capsule_attest/measure.rs).

`Checked` carries what the enrol op needs: the measurement, the capability
word, the root and the trailer, and the id (L7) of the admitted receipt
for the install record. `Refused::step` gives the check, 1 to 5, and
`sentence` the plain sentence the window shows.

## Tests

```sh
cd userland/nonos_dev_release_check
cargo test
```

The release in every test is built through the code a build uses: the
Rust template manifest, `nonos_dev_root::app_proof_of` for the trailer and
root, and `nonos_dev_listing` for the release, with anchor 3 added. The
receipt is encoded with `nonos_receipt`; its quote is a real NONOSATT v5
document over its own L6, signed by the builders of `nsh_attest_proofs`
(mounted by path) with their scratch test keys.

- `tests/passes.rs`: the release passes and hands back exactly what the
  build made; the phrases read strictly; the slot, epoch and measurement
  are pinned to the kernel source.
- `tests/refused.rs`: one byte of each artifact, a wrong or missing
  receipt anchor, a receipt of another ELF, and a receipt with a failed
  step, each at its check.
- `tests/fold.rs`: a wrong or missing root anchor, a trailer for another
  root, other caps or a trailer for other caps, and a trailer at another
  slot.
- `tests/say.rs`: every refusal has its own sentence.

## Open

`nonos dev build` writes no receipt yet, and `nonos_dev_listing` lists
three anchors and refuses a fourth, so no published release names a
receipt today: until both do, every release is refused at check 3.
