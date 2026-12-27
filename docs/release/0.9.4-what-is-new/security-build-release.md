# Security, build and release

This area covers how NONOS is checked before a change lands and before an image ships: the attack suite and `nonos-selftest`, the static and CI gates in `nonos-ci`, supply chain scanning, reproducible builds and build receipts, the Nix build, and the release seal. 0.9.4 adds a one-command release gate for a commit, a local CI gate and landing lane, boot lanes that fail a black screen or a missing service, a supply-chain scan over every lock, signed receipts with no host data, and a seal that enrols exactly the shipped set. The proofs behind the attestation are in [formal-and-proofs.md](formal-and-proofs.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    UNIT[a change]
    LOCAL[local-checks.sh]
    CIL[ci-local.sh]
    LAND[land.sh]
    GATE[kvm-host/gate.sh]
    SELF[nonos-selftest lanes]:::ring3
    ATT[attack suite judge]
    BAD[NO: escape, dark frame, lost service]:::refused
    NIX[Nix build and checks]
    SC[nonos-verify supply-chain]
    RCP[nonos-receipt]:::trusted
    SEAL[nix run .#seal, owner only]:::trusted
    IMG[image and IMAGE-SUMS]:::trusted
    UNIT -->|"diff against origin/main"| LOCAL
    LOCAL -->|"then every Linux CI job"| CIL
    CIL -->|"exit status alone"| LAND
    LAND -->|"fast-forward of gated main"| GATE
    GATE -->|"dev image, selftest"| SELF
    SELF -->|"serial log, screendump"| ATT
    ATT -->|"failed row"| BAD
    NIX -->|"lock list"| SC
    NIX -->|"artifacts"| RCP
    RCP -->|"commit, digests"| SEAL
    SEAL -->|"enrolled, signed, packed"| IMG
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Gates and CI

- **The release gate for one commit.** `tools/kvm-host/gate.sh <commit>` runs the static checks, `make dev-image`, `make selftest` and the city image booted under KVM with screendumps at 1920x1080 and 3840x2160, each with its own log; it exits 0 only when every step passed, and stops when the disk holding the checkout has less than 70 GB free. [`tools/kvm-host/gate.sh:14`](../../../tools/kvm-host/gate.sh#L14 "selftest"), [`tools/kvm-host/gate.sh:34`](../../../tools/kvm-host/gate.sh#L34 "min_free_gb")
- **Local checks before review.** `nonos-ci/local-checks.sh` refuses an added `todo!`, `unimplemented!`, `sorry` or `admit`, an unsafe block without a SAFETY reason in a touched file, a lock that names another STARKs commit than `flake.lock`, and a stale extraction; it changes nothing. [`nonos-ci/local-checks.sh:32`](../../../nonos-ci/local-checks.sh#L32 "stubs")
- **The STARKs red team on a pin change.** A unit that moves the `starks` input runs `tools/starks-redteam`: every bit flip of the pinned proof, the forgery families, verifier fuzz, forged transactions on a local chain and the four-verifier cross-test (PF-2, PF-3). [`nonos-ci/local-checks.sh:98`](../../../nonos-ci/local-checks.sh#L98 "redteam"), [`tools/starks-redteam:88`](../../../tools/starks-redteam#L88 "main")
- **CI on one machine, and a landing lane.** `ci-local.sh` runs the local checks, then every Linux job of the workflow files; `land.sh` pushes a unit to main only as a plain fast-forward of the main it was gated on, rebasing and gating again when main moved. [`nonos-ci/ci-local.sh:8`](../../../nonos-ci/ci-local.sh#L8 "ci"), [`nonos-ci/land.sh:6`](../../../nonos-ci/land.sh#L6 "main")

### Attack suite and nonos-selftest

- **A boot that lost a service fails.** The capsule boot fails when an endpoint was refused at spawn or init never printed that it spawned every capsule; before this, every attack could be refused on an image that went black after the splash. [`nonos-ci/attack_suite/base.py:44`](../../../nonos-ci/attack_suite/base.py#L44 "base_failures"), [`tools/nonos_selftest/startup.py:58`](../../../tools/nonos_selftest/startup.py#L58 "failed")
- **A dark frame fails.** A screendump where one colour covers more than 98% of the sampled pixels is dark. [`tools/nonos_selftest/frame.py:27`](../../../tools/nonos_selftest/frame.py#L27 "UNIFORM"), [`tools/nonos_selftest/frame.py:88`](../../../tools/nonos_selftest/frame.py#L88 "dark")
- **Kill-on-deny and table lifetime judged.** Each out-of-manifest call is made by its own process and judged by the `[CAP-KILL]` line for that pid; the capability table of a process of eight threads must close and free its pid on exit-group, worker fault and kill. [`nonos-ci/attack_suite/gates.py:28`](../../../nonos-ci/attack_suite/gates.py#L28 "KILL"), [`nonos-ci/attack_suite/life.py:27`](../../../nonos-ci/attack_suite/life.py#L27 "CASES")
- **Capsule and Linux lanes.** The capsule lane names why a boot ended before its patterns; the Linux lane builds its image under the build bound so the boot bound covers the three personality attacks alone. [`tools/nonos_selftest/capsule_lane.py:32`](../../../tools/nonos_selftest/capsule_lane.py#L32 "attack_cut_short"), [`tools/nonos_selftest/linux_lane.py:29`](../../../tools/nonos_selftest/linux_lane.py#L29 "ATTACKS")

### Hardening

- **A release kernel needs a restricting capability ceiling.** A `nonos-release` build with a ceiling missing, zero or naming every capability does not compile (NKA-2026-023). [`src/security/image_ceiling/value.rs:91`](../../../src/security/image_ceiling/value.rs#L91 "is_restricted")
- **No unconfined DMA without consent.** With no remapping unit in service the boot stops on a refusal card; the consent is a boot-menu entry the loader hands over, which nothing a running system does can grant (NKA-2026-030). [`src/memory/iommu/no_iommu_rule.rs:54`](../../../src/memory/iommu/no_iommu_rule.rs#L54 "enters")
- **A holes ledger.** One row per finding in what the standard image runs, closed only by a fix and a test that fails on the code before it: [holes.md](../../security/holes.md).

### Supply chain

- **Every lock scanned.** `nonos-verify supply-chain` runs `cargo audit` over each lock named in `NONOS_LOCK_FILES` (the list `nix build .#lock-files` writes) and denies unsound and yanked crates; with no list it reports a gap. [`nonos-verify/src/supply_chain.rs:45`](../../../nonos-verify/src/supply_chain.rs#L45 "unsound")
- **Advisory floors and bans over every tracked lock.** cargo deny reads the root lock alone, so a check holds every `Cargo.lock` git tracks to the advisory floors and the bans of `deny.toml`. [`nonos-ci/lock_floor_check.py:36`](../../../nonos-ci/lock_floor_check.py#L36 "BANNED")

### Reproducible builds and receipts

- **Two builds compared.** `tools/nonos-image-twice` builds a development image twice and names each GPT region or partition that differs. [`tools/nonos-image-twice:77`](../../../tools/nonos-image-twice#L77 "differing")
- **Receipts with no host data.** `nonos-receipt` format 2 records the full commit, `dirty=false` and a source date from the commit time; a changed tracked file or a host path in a value stops the writer, and `--show-only` prints without writing. Receipts verify only under the release signers, in the `nonos-receipt` namespace. [`tools/nonos_receipt_kit/pin.py:54`](../../../tools/nonos_receipt_kit/pin.py#L54 "source"), [`tools/nonos_receipt_kit/verify.py:44`](../../../tools/nonos_receipt_kit/verify.py#L44 "NAMESPACE")
- **`nonos-verify <file>`.** Given a receipt or proof bundle, it checks each step offline and exits 0, 1, or 3 on an error. [`nonos-verify/src/main.rs:17`](../../../nonos-verify/src/main.rs#L17 "receipt")

### Nix build

- **Proof toolchain shell.** `nix develop .#proofs` pins Charon, Aeneas, the nightly Charon builds against and both Lean releases by hash, on x86_64 Linux. [`tools/nix/proof-tools.nix:17`](../../../tools/nix/proof-tools.nix#L17 "charonRust")
- **Release and dev-scope checks.** Release checks moved to `release-checks.nix`; `dev-scope.nix` holds every non-release output to the capsules its store groups name and every release output to none. [`tools/nix/release-checks.nix:5`](../../../tools/nix/release-checks.nix#L5 "release_names"), [`tools/nix/dev-scope.nix:3`](../../../tools/nix/dev-scope.nix#L3 "check_dev_scope")

### The release seal (owner only, described here, not run)

`nix run .#seal` runs `tools/nonos-seal` with the release keys, which only the release owner holds. It enrols capsules, kernel and loader, signs and packs the image. New in the seal: a release stops on a trust record of a development-only capsule; the GPT GUIDs are name-based over the ESP files, so the same inputs give the same GUIDs; and `IMAGE-SHA256SUMS` and `IMAGE-BLAKE3SUMS` are written beside the image. `tools/nonos-preflight` lists each capsule whose grant changed as `PENDING` and fails on any other drift (REL-9). [`tools/nix/apps.nix:41`](../../../tools/nix/apps.nix#L41 "seal"), [`tools/nonos_seal/dev_scope.py:95`](../../../tools/nonos_seal/dev_scope.py#L95 "release_clean"), [`tools/nonos_seal/gpt_ids.py:29`](../../../tools/nonos_seal/gpt_ids.py#L29 "NAMESPACE"), [`tools/nonos_seal/sums.py:38`](../../../tools/nonos_seal/sums.py#L38 "write"), [`tools/nonos_preflight/__main__.py:35`](../../../tools/nonos_preflight/__main__.py#L35 "PENDING")

## Changed

- `deny.toml` is read by `nonos-verify supply-chain` and allows the shielded-pool repository as a second git source. [`deny.toml:23`](../../../deny.toml#L23 "yanked")
- Policy tools sign P-256 deterministically (RFC 6979). [`tools/nonos_release_tests/test_p256.py:16`](../../../tools/nonos_release_tests/test_p256.py#L16 "RFC")

## Status and limits

| Row | Status | Row | Status | Row | Status |
|---|---|---|---|---|---|
| S1 | passed | SEC-1 | open | SC-1 | open |
| S2 | failing | SEC-2 | built | SC-2 to SC-9 | open |
| S3 | passed | SEC-3 to SEC-7 | open | REL-1 to REL-9 | open |
| S4 | partial | BOOT | open | | |

- S2: every attack row proven except the Linux personality escape, which hit its time bound; the attest lane exited 2, fixed in dcba856969, rerun pending. BOOT: main 12ace95192 booted to a black screen.
- SEC-5: `tools/nonos-selftest --only attest` passed on KVM; kernel-replay (needs a TPM counter) and chainload are not proven booted.
- SC-4: two builds of cb91f77aab differ in 136 bytes (GPT GUIDs from `nonos-mk-usb-img`, FAT timestamps).
- SC-9: the kernel and loader slots are enrolled in format 8, 100.39 provable bits with the rounds summed (at least 100 in Lean), at pin d3997a7; the gates also accept format 7, 78.0 to 78.3 summed, so a gate stands at that figure, below the 100 set.
- The release receipts and the signed release image do not exist yet (REL-5, REL-6).

## Check it yourself

```sh
nonos-ci/local-checks.sh origin/main
nonos-ci/run-static-checks.sh
make dev-image && make selftest
tools/nonos-image-twice --profile city
cargo run --release --manifest-path nonos-verify/Cargo.toml -- supply-chain
python3 -m unittest discover -s tools/nonos_selftest -p 'test_*.py'
```
