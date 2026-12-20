# CI: local checks, skip ci, and the checks on 6 October 2026

What `make check` covers on your machine, what `[skip ci]` does, and how the flake checks stood in the run of 6 October 2026; part of [CI](ci.md).

## On your machine

`make check` builds every flake check for your host, the same set `verify.yml` builds, and prints what each one proved; [nix-flake.md](nix-flake.md) lists them and shows how to run one. It does not run Kani, Verus, Lean, the extraction, the fuzzers or the boot smoke test; [make-targets.md](make-targets.md) lists the boot targets you can run yourself, and [host-tools.md](host-tools.md) the programs under `tools/` that no workflow runs.

## `[skip ci]`

GitHub documents that it starts no `push` or `pull_request` workflow for a commit whose message contains `[skip ci]`; scheduled and manual workflows still run. Count how many recent commits on your branch carry it:

```
git log -300 --format=%s | grep -c '\[skip ci\]'
```

On this release history the command prints 300: every one of the latest 300 commits carries it, so by the GitHub rule no push workflow ran on them. For those commits the record of the checks is a local run of the flake checks, and the run below is that record for this commit.

`cut-release` refuses to tag a commit when one of its check runs, other than those of its own run, has not finished or ended other than success, skipped or neutral. A commit on which no workflow ran has no check runs, so it passes that test ([`.github/workflows/cut-release.yml:71-83`](../../.github/workflows/cut-release.yml#L71-L83 "skipped")).

## State of the checks on 6 October 2026

The flake checks were built on 6 October 2026 on one x86_64-linux machine, the same set `make check` builds. Of the 143 checks the flake defined then (457 on 2026-12-20), 142 evaluated, 133 passed, 9 failed, and 1 did not evaluate. The 110 proof crates that passed ran 6,932 tests.

| check | state | why |
|---|---|---|
| `proofs-rtl8169_proofs` | failed | its tests passed; clippy then refused a hand-written `div_ceil` near `leading_zeros` in [`userland/capsule_driver_rtl8169/src/log/line.rs:41`](../../userland/capsule_driver_rtl8169/src/log/line.rs#L41 "leading_zeros") |
| `proofs-usb_msc_proofs` | failed | clippy asks for a `Default` beside the `new` in [`userland/capsule_driver_usb_msc/src/state/types.rs:49`](../../userland/capsule_driver_usb_msc/src/state/types.rs#L49 "default") |
| `proofs-xhci_proofs` | failed | clippy refuses two assertions in its tests, in the silicon conformance tests under `userland/xhci_proofs/src/conformance/silicon/` and `userland/xhci_proofs/src/event_ring/address_tests.rs` |
| `static-hygiene` | failed | `scripts/check_stubs.py` counts 15 new admissions of unsupported work against its baseline |
| `static-abi` | failed | `scripts/check_prebuilt.py` finds two binaries it cannot classify: the market index and the model catalogue under `nonos-data/` |
| `static-tree` | failed | `nonos-ci/run-static-checks.sh` refuses the `read` and `write` imports in [`userland/capsule_driver_ahci/src/server/handlers/mod.rs:27`](../../userland/capsule_driver_ahci/src/server/handlers/mod.rs#L27 "write") |
| `inputs` | failed | `tools/nix/inputs.json` did not match what the checked tree reads for `userland/capsule_market`, `userland/capsule_model_fetch` and `userland/model_fetch_proofs` |
| `nonos-verify` | failed | `nonos-verify hygiene` failed, and the end of its log does not say why |
| `busybox-source` | failed | it did not run: the machine running the checks could not download the pinned Zig compiler |
| `proofs-model_fetch_proofs` | did not evaluate | its derivation did not evaluate; `crate` computes its source from its entry in `tools/nix/inputs.json` (`crate`, [`tools/nix/src.nix:35-47`](../../tools/nix/src.nix#L35-L47 "crate")) |

The `inputs` failure and the missing proof check concern the same three crates, and the committed entry of each names `.keys/marketplace_operator_ed25519.pub`, the public key of the market operator. In a tree without that file, `crate` cannot build the source of these crates and the regenerated table no longer matches, which gives exactly these two results. They may therefore come from the tree the checks ran on rather than from the commit; a run on a full checkout is not tested in this release.

Every other check passed, among them all six `kernel-profile-*` and all six `kernel-features-*` checks, both live TPM suites, and the `starks-pin`, `git-pins`, `catalogues` and `rust-src-lock` drift checks. No workflow run of this commit on GitHub is recorded here.
