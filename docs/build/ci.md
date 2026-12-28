# CI

See what GitHub runs for a pull request, a push, a schedule and a tag, what `make check` covers on your machine, what `[skip ci]` does, and how the checks stood in the run of 6 October 2026.

## On a pull request

Four workflows start on a pull request: `ci`, `verify`, `ci-boot-smoke` and `lean` (`pull_request`, `.github/workflows/ci.yml:7-10`). A newer push to the same pull request cancels the older run; a run on `main` always finishes (`concurrency`, `.github/workflows/ci.yml:19-23`).

### ci

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    build --> attestation
    ledger[trust-ledger] --> attestation
    reproducible --> attestation
    supply[supply-chain] --> attestation
    chain[trust-chain] --> attestation
    adversarial --> attestation
    evidence --> attestation
    benchmark --> attestation
```

`ci.yml` composes reusable workflows, and its `attestation` job fuses their reports and fails when a blocking one failed (`attestation`, [`.github/workflows/ci.yml:147-152`](../../.github/workflows/ci.yml#L147-L152 "attestation")):

| job | what it does |
|---|---|
| `build` | `nix build .#default` on Linux x86_64, Linux aarch64 and macOS; `make check` inside WSL2 on Windows, reading the project cache, since it builds the derivations the Linux shards of `verify` build; `nix build` inside the devcontainer, reading the project cache, and once a week without it, as a new contributor builds (`devcontainer-fresh.yml`, `.github/workflows/ci-devcontainer.yml`); and the `nonos-verify build` checks (`platforms`, [`.github/workflows/ci-build.yml:56-64`](../../.github/workflows/ci-build.yml#L56-L64 "platforms")) |
| `build-aarch64`, `boot-aarch64` | the aarch64 kernel through `make nonos-mk-arm`, checked as a loadable ELF, then booted under QEMU with each serial log held to its expected lines (`.github/workflows/ci-build-aarch64.yml`) |
| `trust-ledger` | `sha256sum -c MANIFEST.sha256` over the committed [trust set](../overview/glossary-stark-proof.md#trust-set) (`run`, [`.github/workflows/ci.yml:68-77`](../../.github/workflows/ci.yml#L68-L77 "sha256sum")) |
| `production-build` | the `nonos-verify build` lane a release tag runs, against the committed trust set; skipped for Dependabot. The platform, Windows and devcontainer builds do not read the trust mode, so they run once, under `build` (`platforms: false`, [`.github/workflows/ci.yml:122-128`](../../.github/workflows/ci.yml#L122-L128 "production")) |
| `supply-chain` | the bill of materials and the policy checks of [sbom.md](sbom.md) |
| `trust-chain` | `nonos-verify trust-chain`: the certificate and manifest of every embedded [capsule](../overview/glossary-boot-root-record.md#capsule) checked against the [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) policy, through `nonos_capsule_sign`, as the kernel checks it at spawn (`nonos_capsule_sign`, `.github/workflows/ci-trust-chain.yml:3-6`) |
| `adversarial` | `nonos-verify adversarial`: a valid signed capsule tampered with in many ways, each of which must be refused (`adversarial`, `.github/workflows/ci-adversarial.yml:3-7`) |
| `evidence`, `benchmark` | the evidence and benchmark reports |

### verify

`verify.yml` evaluates the whole flake once per host (`nix flake check --no-build`) and builds the checks in shards: ten on Linux beside the `flake-eval` job ([`verify.yml:82-122`](../../.github/workflows/verify.yml#L82-L122 "SHARDS")). `nonos-ci/flake-shard.sh` hands each check to exactly one shard, and its `--cover` step, in the evaluation job of each host, prints every shard's checks and fails unless each check is in exactly one, longest first by the minutes its build took in CI (`tools/nonos_ci_shards`, the weight files beside it), so the long builds run on different machines. The upstream suites a release capsule copies are each searched by a check of their own, `release-names-<slug>`, for the same reason (`tools/nix/release_names.nix`). On macOS the upstream builds that run programs of an x86_64 Linux build machine on the way are left out, each with its reason beside it (`linuxBuilt`, `tools/nix/release_names.nix`); the Linux shards search them all. The seven macOS shards, whose first also runs the evaluation, run in `long.yml` (below). Every [proof crate](../overview/glossary-peer-list.md#proof-crate) and static check of [nix-flake.md](nix-flake.md) runs on both hosts. Beside it run the checkers that pin their own toolchains:

| job | what it checks |
|---|---|
| `kani` | Kani 0.67.0 over `userland/fs_proofs` (`kani`, [`.github/workflows/verify.yml:124-134`](../../.github/workflows/verify.yml#L124-L134 "kani")) |
| `verus` | the capability theorems in `verification/verus` (`verus`, [`.github/workflows/verify.yml:128-146`](../../.github/workflows/verify.yml#L128-L146 "verus")) |
| `proof-crates-kani` | Kani over twenty userland crates, the trailer parser and the loader [rollback floor](../overview/glossary-peer-list.md#rollback-floor), one job per crate (`crate`, [`.github/workflows/verify.yml:141-203`](../../.github/workflows/verify.yml#L141-L203 "crate")) |
| `lean` | the Lean specification theorems (`lean`, [`.github/workflows/verify.yml:205-230`](../../.github/workflows/verify.yml#L205-L230 "lean")) |
| `extraction` | the Charon and Aeneas extraction, checked for drift, and its refinement theorems; the Lean build of the last run is restored first, and lake rebuilds every module whose source, imports or toolchain changed (`extraction`, [`.github/workflows/verify.yml:236-294`](../../.github/workflows/verify.yml#L236-L294 "extraction")) |

### long

`long.yml` holds the jobs that run past an hour even when the project cache holds all it can, in a concurrency group of their own, so the runs of `ci.yml` and `verify.yml` on `main` end within the hour and a push that follows does not wait behind them. A run of it on `main` or `develop` is never cancelled; the newest push waiting runs next (`cancel-in-progress`, `.github/workflows/long.yml`).

| job | what it does |
|---|---|
| `flake-check-macos` | `nix flake check` on macOS in seven shards, the first of which evaluates the flake and shows each check is in exactly one shard |
| `reproducible` | the three-machine comparison of [reproducible-builds.md](reproducible-builds.md), its report fused by the job `attestation` of this workflow |
| `windows-build` | `make build` inside WSL2 on Windows on a Nix no one configured (`.github/workflows/ci-windows.yml`) |

A release and the nightly run still build on Windows and compare the three machines in their own runs.

### ci-boot-smoke

The boot test of every pull request; its header calls it the blocking boot check. It makes scratch keys that exist only on the runner, runs the release seal of the qemu profile and requires it to refuse media without `floor.approval` ([`.github/workflows/ci-boot-smoke.yml:113-137`](../../.github/workflows/ci-boot-smoke.yml#L113-L137 "The release seal refuses")), then [seals](../overview/glossary-rollback-index.md#seal) the development twin of the profile with throwaway keys (`tools/nonos-dev-image`, the command behind `make dev-image`, [`.github/workflows/ci-boot-smoke.yml:152-153`](../../.github/workflows/ci-boot-smoke.yml#L152-L153 "Seal the development twin")) and boots that image headless with a software [TPM](../overview/glossary-stark-proof.md#tpm) and no network. The boot passes when the [serial console](../overview/glossary-rollback-index.md#serial-console) shows `Handoff OK`, `Capsules spawned`, the [package store](../overview/glossary-linux-personality.md#package-store) being served, and `[BOOT-ATTEST] bootloader measured and enrolled`, and the measured log must then pass `nonos-ci/boot_attest_check.py`. A boot whose log says `[INIT] capsule spawn incomplete` fails at once, whatever else it showed (`watch`, `tools/nonos_qemu/__main__.py`); init prints `Capsules spawned` only when no capsule failed to spawn. A second boot plugs the same image into the xHCI controller as a USB stick and expects the first three lines again, then the start of the USB mass storage driver; the store loads from the stick through the loader, and the kernel is not asked to bind the stick in this boot (`expect`, [`.github/workflows/ci-boot-smoke.yml:153-166`](../../.github/workflows/ci-boot-smoke.yml#L153-L166 "usb_msc0")). With KVM the deadline is 300 seconds; on a runner without KVM the boot runs under TCG with 900 seconds ([`.github/workflows/ci-boot-smoke.yml:86-92`](../../.github/workflows/ci-boot-smoke.yml#L86-L92 "BOOT_TIMEOUT")). A third boot walks first-boot setup by the keyboard alone, each key sent once its screen has said its line, so a screen that takes no key stops the walk; it opens the desktop from its lock screen with the passphrase setup was given, runs `log Handoff` in the Terminal, which says the kernel's handoff line again on serial as `[LOG] [NONOS] Handoff OK`, and powers off from the Power key of the desktop, whose confirmation the shell says on serial, and which QEMU must hold off. Nothing on serial says the Terminal came forward, so its steps are taken again, at most four times, until that line comes (`tools/nonos_boot_walk/terminal.steps`). Without KVM every wait is three times as long. A walk that stops writes in `stuck.txt` the step, the screen the serial log last named, the last key sent and the last serial line, above the registers of each CPU. A fourth boots the stick that boot left, on the same TPM, and must run setup again and show no desktop, since Amnesic keeps nothing on the stick (`tools/nonos-boot-walk`, `tools/nonos_boot_walk/first.steps`, `off.steps`, `again.steps`). Its host tests drive the same steps against a screen that ignores keys, which must fail the walk (`tools/nonos_boot_walk/test_walk.py`).

Each verdict of a walk prints `ok`, `FAIL` or `not run`. A verdict is not run when there was nothing to check: the boot it reads never printed the kernel's first line, `[NONOS] Handoff OK`, or the walk stopped at an earlier step of the same boot. Not run fails the walk as a FAIL does, so a boot that never started never reads as a pass (`tools/nonos_boot_walk/verdict.py`).

The other profiles 0.9.4 ships have walks of their own, run by hand and not by this workflow: `tools/nonos-boot-walk --profile P --out DIR` boots the development twin of profile `P`, which `tools/nonos-dev-image --profile P --offline` builds (with `P` full, the image `make full` builds), and holds its log to what the profile promises (`tools/nonos_boot_walk/profiles.py`, `profile_verdicts.py`). Every walk first checks that the `[IMAGE]` line names exactly the features of that profile, as `tools/nix/profiles.json` resolves its twin, then:

| Profile | What the walk proves | Powered off by |
|---|---|---|
| `core` | init spawns the RAM file system and the keyring and prints `Capsules spawned`, and no desktop capsule starts | the machine's power button: the kernel says it has no desktop to ask |
| `airgapped` | QEMU gives the machine a network card, nothing drives it, and no network stack, network driver or Bluetooth capsule starts, through setup to the desktop | the desktop's Power key |
| `hardened` | the IOMMU enforces with no unconfined grant and no Bluetooth driver starts, through setup to the desktop; a second boot on a machine with no IOMMU says `built=0` on its posture line and stops before any process with `No IOMMU is confining device DMA. Enable it in firmware to boot this image.` | the desktop's Power key |
| `server` | setup chooses the Direct route, the host reaches nsh.front on TCP 2222 and it answers, and on a stick with no enrolment it turns the client away as not enrolled | the desktop's Power key |
| `full` | the image `make full` seals: its features are those of the twin of standard with the features of every app of `tools/nonos_config/full.py`; through setup to the desktop, each app init starts at boot (the City, the clock, the drives service, the image viewer, the meter of the Marketplace and Tide) spawns under its name, no capsule starts that the image does not carry, and the Terminal runs its command. The Linux box and the WebAssembly runtime start on demand and no step starts them, so their lines read not run and the walk does not pass until one does | the desktop's Power key |

The twin keeps the kernel features of its profile but boots with the development policy of the loader, so a walk does not show what the loader of a release image refuses, such as a hardened image without Secure Boot.

The scratch keys of the release seal leave the market operator key the one in the tree (`NONOS_SCRATCH_OPERATOR=0`, [`.github/workflows/ci-boot-smoke.yml:105-114`](../../.github/workflows/ci-boot-smoke.yml#L105-L114 "NONOS_SCRATCH_OPERATOR")). A seal with no operator seed signs nothing and keeps the index and model catalogue the operator signed, when both still verify under that key ([`tools/nonos_seal/market.py:49-56`](../../tools/nonos_seal/market.py#L49-L56 "kept")); only when they do not does it refuse an image for use ([`tools/nonos_seal/market.py:58-60`](../../tools/nonos_seal/market.py#L58-L60 "required")). The tree records no run of this workflow. On GitHub, the last run that passed was on 30 November 2026, at ecf7b41895; of the latest 100 runs to finish before 23:00 UTC on 2026-12-20, 74 were cancelled and 26 failed. [The seal](seal.md#without-the-release-keys) has the detail. Neither boot passes `--smp`, so the guest has 8 CPUs, or the cores of the runner when fewer (`cpus`, [`tools/nonos_qemu/machine.py:41-48`](../../tools/nonos_qemu/machine.py#L41-L48 "cpus")), and no expected line checks how many of them came up.

### lean

`lean.yml` builds the Lean 4 specification in `verification/lean` and fails when a profiled theorem depends on `sorryAx` (`sorryAx`, [`.github/workflows/lean.yml:11-12`](../../.github/workflows/lean.yml#L11-L12 "sorryAx")), since the axiom profile may name only `propext`, `Classical.choice` and `Quot.sound` ([`.github/workflows/lean.yml:52-63`](../../.github/workflows/lean.yml#L52-L63 "propext")).

## On a push, a schedule or a tag

GitHub Actions is not enabled on this repository: no workflow here has run,
on any event, and only the runs of Dependabot itself appear. Until it is, every
scheduled row below is done on a runner by hand. For the nightly proof run
that is `tools/nonos-proofs-all`, the same steps as `ci-proofs-all.yml`.

| workflow | when | what it does |
|---|---|---|
| `ci`, `verify`, `lean` | push to `main` or `develop` | the same as on a pull request |
| `ci-boot-smoke` | push to `main` | the same as on a pull request |
| `ci-proof-verify-web` | push to `main`, or by hand | builds `.#proof-verify-web` twice from source, the second a forced rebuild nix compares, and prints the sha256 of the page module and of `flake.lock`; fails if the builds differ (`.github/workflows/ci-proof-verify-web.yml`) |
| `nightly` | daily, 06:00 UTC | build, trust chain, adversarial, supply chain, evidence, the QEMU runtime checks, the reproducibility comparison and every proof crate (`ci-proofs-all`) (`cron`, `.github/workflows/nightly.yml:7-10`) |
| `ci-boot-matrix` | daily, 06:00 UTC | boots every cell of the machine matrix; its header says it is not a merge check and that the [SMP](../overview/glossary-rollback-index.md#smp) cells are known to fail (`schedule`, `.github/workflows/ci-boot-matrix.yml:3-14`) |
| `ci-test-rows` | after each run of verify that passed on a push to main, on the commit verify built, or by hand | builds the test image once, its runtimes from the binary cache verify filled, then walks every row of `tools/nonos_test_image/rows.toml` in seven shares at once on runners with KVM, one machine at a time in each, and writes one table of every row: passed, failed, not run, or left out with why. Run by hand with `images: split`, it builds the desktop rows and the language-runner rows on two images, so one half walks when the other does not build. Not a merge check (`images`, `.github/workflows/ci-test-rows.yml:36`) |
| `ci-recon-lab` | daily, 05:40 UTC, or by hand | seals the `recon-lab` profile, serves a page on the runner at 127.0.0.1:18082 and boots it; the lab run of the recon probe must reach that server through the QEMU host address 10.0.2.2 and print a 200 on the serial line. Not a merge check (`on`, `.github/workflows/ci-recon-lab.yml:1-18`) |
| `fuzz` | daily, 01:00 UTC | 8 minutes per fuzz target over the parsers of untrusted input; a crash fails the run and keeps its input (`cron`, [`.github/workflows/fuzz.yml:17-27`](../../.github/workflows/fuzz.yml#L17-L27 "cron")) |
| `benchmark` | daily, 06:30 UTC | the benchmark suite (`cron`, `.github/workflows/benchmark.yml:27`) |
| `starks-bump` | daily, 05:17 UTC | moves the `starks` input to STARKs main, syncs every lock, runs `nix flake check` and opens a pull request; it never merges (`cron`, `.github/workflows/starks-bump.yml:3-14`) |
| `fetch-reach` | weekly, Monday 04:23 UTC, or by hand | asks every URL a device or a build fetches, with HEAD or for its first byte, four at a time, and names each that is gone, moved for good or not its pinned size; a server that only answers busy exits 2, not 1. It never runs on a pull request, so a mirror that is down does not stop a change (`cron`, [`.github/workflows/fetch-reach.yml:10`](../../.github/workflows/fetch-reach.yml#L10 "cron"); `judged`, [`nonos_fetch_reach/main.py:30`](../../tools/nonos_fetch_reach/main.py#L30 "judged")) |
| `release` | a tag `v*` | every blocking module in production mode, the release bundle, one attestation, then a pre-release with signed build provenance (`tags`, `.github/workflows/release.yml:9-14`) |
| `cut-release` | by hand | points a version tag at a commit and starts `release` on it (`version`, `.github/workflows/cut-release.yml:9-20`) |
| `build-for-enrollment` | by hand | builds the capsule set with `nix build .#capsules` and publishes the ELFs with a `BLAKE3` manifest; it signs nothing (`BLAKE3`, `.github/workflows/build-for-enrollment.yml:3-9`) |
| `ci-windows-virtualbox` | by hand | boots a released ISO under VirtualBox on a Windows runner and keeps its serial log (`VirtualBox`, `.github/workflows/ci-windows-virtualbox.yml:1-7`) |

Dependabot looks for cargo and GitHub Actions updates once a week, for the root directory only, and keeps at most five of its pull requests open for each (`updates`, `.github/dependabot.yml:1-13`).

Only a push to the repository may write the binary cache; a pull request reads it and never writes it ([The Nix flake](nix-flake.md#the-binary-cache)).

## Parts

- [On your machine, `[skip ci]`, and the checks on 6 October 2026](ci-state.md)

## See also

- [The Nix flake](nix-flake.md)
- [Reproducible builds](reproducible-builds.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Commits](../contributing/commits.md)
- [Review](../contributing/review.md)
