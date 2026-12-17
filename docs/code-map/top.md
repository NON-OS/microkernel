# Code map: top-level directories

Every top-level directory of the repository, 46 of them, with what it holds, its size and its README. Back to the [code map](README.md).

Sizes are tracked files and newline counts from `git ls-files`, every file included, binary files too, taken on 2026-12-14. A cite in the second column is the line that says what the directory is; where there is a README, its third line.

| Directory | What it is | Files | Lines | README |
|---|---|--:|--:|---|
| `.cargo/` | Rust flags for the kernel targets: frame pointers and a pinned curve25519 backend [`.cargo/config.toml:1`](../../.cargo/config.toml#L1 "target") | 1 | 40 | none |
| `.devcontainer/` | The development container image, pinned by digest [`.devcontainer/Dockerfile:6`](../../.devcontainer/Dockerfile#L6 "FROM") | 2 | 45 | none |
| `.github/` | CI workflows, issue templates, code owners and dependabot [`.github/workflows/ci-attestation.yml:9`](../../.github/workflows/ci-attestation.yml#L9 "workflow_call") | 41 | 3,664 | none |
| `.keys/` | Committed public keys; seeds and private keys are ignored [`.keys/.gitignore:2`](../../.keys/.gitignore#L2 "seed") | 2 | 6 | none |
| `abi/` | The published ABI: syscalls, capability bits, manifests, schemas, wire and NOX formats [`abi/syscalls.toml:1`](../../abi/syscalls.toml#L1 "desc") | 32 | 5,823 | none |
| `adr/` | Architecture decision records, each with its status and date [`adr/0001-toolkit-design-system.md:3`](../../adr/0001-toolkit-design-system.md#L3 "Status") | 68 | 7,287 | none |
| `assets/` | The badges the top README shows [`README.md:9`](../../README.md#L9 "badges"), and the banner image | 6 | 3,253 | none |
| `audit/` | The draft security bug bounty policy [`audit/bug-bounty.md:1`](../../audit/bug-bounty.md#L1 "bounty") | 1 | 248 | none |
| `benchmarks/` | The public benchmark evidence root [`benchmarks/README.md:3`](../../benchmarks/README.md#L3 "This") | 284 | 7,318 | [README](../../benchmarks/README.md) |
| `docs/` | The documentation tree [`docs/README.md:3`](../../docs/README.md#nønos-documentation "private") | 1,258 | 499,979 | [README](../../docs/README.md) |
| `formal/` | One Lean 4 state machine of the security-critical core, with five properties proven over every reachable state [`formal/README.md:3`](../../formal/README.md#L3 "eKisNonos") | 225 | 132,411 | [README](../../formal/README.md) |
| `fuzz/` | The list of fuzz targets CI runs; the targets live beside their crates [`fuzz/README.md:3`](../../fuzz/README.md#L3 "fuzz") | 2 | 962 | [README](../../fuzz/README.md) |
| `mk/` | The make fragments the top Makefile includes: build, image, run, CI [`Makefile:87`](../../Makefile#L87 "include") | 22 | 3,861 | none |
| `nonos-apple-stage1/` | The first stage for Apple silicon that iBoot loads [`nonos-apple-stage1/README.md:3`](../../nonos-apple-stage1/README.md#L3 "NONOS") | 78 | 7,234 | [README](../../nonos-apple-stage1/README.md) |
| `nonos-attest-path/` | The trailer format and Merkle path check every attestation gate shares [`nonos-attest-path/README.md:3`](../../nonos-attest-path/README.md#L3 "trailer") | 43 | 2,875 | [README](../../nonos-attest-path/README.md) |
| `nonos-bench/` | The cycle-counter reduction the kernel and the terminal capsule share [`nonos-bench/README.md:3`](../../nonos-bench/README.md#L3 "nonos_bench_core") | 8 | 347 | [README](../../nonos-bench/README.md) |
| `nonos-boot-measure/` | The kernel check of the bootloader that started it [`nonos-boot-measure/README.md:3`](../../nonos-boot-measure/README.md#L3 "kernel") | 64 | 4,695 | [README](../../nonos-boot-measure/README.md) |
| `nonos-boot-scene/` | The boot scene, drawn by a software ray marcher [`nonos-boot-scene/README.md:3`](../../nonos-boot-scene/README.md#L3 "boot") | 40 | 3,223 | [README](../../nonos-boot-scene/README.md) |
| `nonos-bootloader/` | The UEFI loader for the signed kernel image [`nonos-bootloader/README.md:3`](../../nonos-bootloader/README.md#L3 "NONOS") | 1,107 | 275,031 | [README](../../nonos-bootloader/README.md) |
| `nonos-brand-spec/` | The brand as data for the loader, setup, installer and desktop [`nonos-brand-spec/README.md:3`](../../nonos-brand-spec/README.md#L3 "brand") | 19 | 1,140 | [README](../../nonos-brand-spec/README.md) |
| `nonos-ci/` | The scripts CI lanes call between checkout and verdict [`nonos-ci/README.md:3`](../../nonos-ci/README.md#L3 "scripts") | 136 | 15,113 | [README](../../nonos-ci/README.md) |
| `nonos-data/` | The trust keystore: the public half of the trust chain [`nonos-data/README.md:3`](../../nonos-data/README.md#L3 "NONOS") | 956 | 95,083 | [README](../../nonos-data/README.md) |
| `nonos-device-attest/` | The anonymous device statement [`nonos-device-attest/README.md:3`](../../nonos-device-attest/README.md#L3 "anonymous") | 33 | 2,751 | [README](../../nonos-device-attest/README.md) |
| `nonos-harden/` | A host GO or NO-GO check of a sealed release [`nonos-harden/README.md:3`](../../nonos-harden/README.md#L3 "host") | 120 | 8,291 | [README](../../nonos-harden/README.md) |
| `nonos-mk/` | The shared build machinery for capsules [`nonos-mk/README.md:3`](../../nonos-mk/README.md#L3 "shared") | 84 | 4,778 | [README](../../nonos-mk/README.md) |
| `nonos-mldsa65/` | ML-DSA-65 (FIPS 204) for userland and the host [`nonos-mldsa65/README.md:3`](../../nonos-mldsa65/README.md#L3 "FIPS") | 16 | 723 | [README](../../nonos-mldsa65/README.md) |
| `nonos-proof-bundle/` | NPSB1, the proof bundle format [`nonos-proof-bundle/README.md:3`](../../nonos-proof-bundle/README.md#L3 "NPSB1") | 18 | 1,094 | [README](../../nonos-proof-bundle/README.md) |
| `nonos-proof-verify/` | The proof verifier anyone can run [`nonos-proof-verify/README.md:3`](../../nonos-proof-verify/README.md#L3 "proof") | 73 | 7,213 | [README](../../nonos-proof-verify/README.md) |
| `nonos-shield-prove/` | The NOX Shield spend prover [`nonos-shield-prove/README.md:3`](../../nonos-shield-prove/README.md#L3 "Shield") | 10 | 1,203 | [README](../../nonos-shield-prove/README.md) |
| `nonos-sign/` | The trust-chain toolchain that mints and signs identities [`nonos-sign/README.md:3`](../../nonos-sign/README.md#L3 "NONOS") | 149 | 9,525 | [README](../../nonos-sign/README.md) |
| `nonos-stark-enroll/` | The enrolment tool that builds attestation trees and writes trailers [`nonos-stark-enroll/README.md:3`](../../nonos-stark-enroll/README.md#L3 "enrolment") | 31 | 2,295 | [README](../../nonos-stark-enroll/README.md) |
| `nonos-utils/` | Small host utilities that feed build inputs [`nonos-utils/README.md:3`](../../nonos-utils/README.md#L3 "Small") | 7 | 1,247 | [README](../../nonos-utils/README.md) |
| `nonos-verify/` | The verification engine CI workflows call [`nonos-verify/README.md:3`](../../nonos-verify/README.md#L3 "verification") | 33 | 4,655 | [README](../../nonos-verify/README.md) |
| `nox/` | The NOX contracts: the Vyper set, not deployed and not audited, and a Solidity reference never deployed [`nox/vyper/README.md:8`](../../nox/vyper/README.md#L8 "deployed") | 510 | 61,867 | [vyper](../../nox/vyper/README.md), [package](../../nox/package/README.md) |
| `paper/` | LaTeX source and figures of the 0.9.3 whitepaper [`paper/Makefile:1`](../../paper/Makefile#L1 "whitepaper") | 76 | 33,296 | none |
| `screenshots/` | Two desktop screenshots [desktop.png](../../screenshots/desktop.png) | 2 | 10,251 | none |
| `scripts/` | Python and shell checks the make and CI targets call [`mk/50-ci.mk:8`](../../mk/50-ci.mk#L8 "audit_release_profile") | 280 | 25,388 | none |
| `security/` | Offensive and defensive tooling for the attestation [`security/README.md:3`](../../security/README.md#L3 "This") | 19 | 1,156 | [README](../../security/README.md) |
| `src/` | The kernel crate: 26 modules declared in `lib.rs`; see [kernel](kernel.md) [`src/lib.rs:80`](../../src/lib.rs#L80 "arch") | 7,558 | 410,849 | none |
| `stark-attest/` | One 32-byte statement over a set of artifacts, verifiable anywhere [`stark-attest/README.md:3`](../../stark-attest/README.md#L3 "Attest") | 219 | 22,333 | [README](../../stark-attest/README.md) |
| `third_party/` | Vendored sources: PQClean, minimp3 and a Redox import map [`build.rs:37`](../../build.rs#L37 "pqclean") | 3,036 | 735,966 | [pqclean](../../third_party/pqclean/README.md) |
| `toolchain/` | The `std` platform layer, start object and sysroot for unmodified Rust programs [`toolchain/nonos-std/README.md:3`](../../toolchain/nonos-std/README.md#L3 "std") | 123 | 9,014 | [nonos-std](../../toolchain/nonos-std/README.md) |
| `tools/` | The host programs that build, seal, boot, measure and check [`tools/README.md:3`](../../tools/README.md#L3 "host") | 1,646 | 168,953 | [README](../../tools/README.md) |
| `userland/` | Everything that runs in ring 3; see [userland](userland.md) [`userland/README.md:3`](../../userland/README.md#L3 "Everything") | 46,695 | 3,614,869 | [README](../../userland/README.md) |
| `verification/` | Runnable proofs, Kani, Verus and Lean checks of the code [`verification/README.md:3`](../../verification/README.md#L3 "What") | 8,042 | 439,915 | [README](../../verification/README.md) |
| `wallpapers/` | The desktop wallpapers and their catalogue [`wallpapers/README.md:3`](../../wallpapers/README.md#L3 "wallpapers") | 74 | 101,512 | [README](../../wallpapers/README.md) |
| All directories | | 73,244 | 6,748,777 | |
| Files at the root | `Cargo.toml`, `Makefile`, `build*.rs`, linker scripts, target specs, changelogs | 40 | 6,397 | [README](../../README.md) |

## Limits

- Lines are newline counts, so a binary file adds whatever newline bytes it holds: `assets/` is one PNG and counts 3,248 lines. `third_party/` and `userland/upstream-src/` are vendored code, not NONOS code.
- 16 directories have no README at their top: `.cargo`, `.devcontainer`, `.github`, `.keys`, `abi`, `adr`, `assets`, `audit`, `mk`, `nox`, `paper`, `screenshots`, `scripts`, `src`, `third_party`, `toolchain`. Three of them have one a level down, linked above.

## Check it yourself

```sh
git ls-files | cut -d/ -f1 | sort -u
git ls-files -z src | xargs -0 cat | wc -l
```
