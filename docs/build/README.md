# Build NONOS

Follow these steps to go from a clean machine to a NONOS image booting under QEMU; the table below maps the build pages.

## The build pages

| page | what it answers |
|---|---|
| [build-your-own.md](build-your-own.md) | from a fresh clone to an image of your own: capsules, drivers, attestation and the machine it boots on |
| [build-output.md](build-output.md) | what `make` leaves in `result/`, and why none of it is an image |
| [api-docs.md](api-docs.md) | the API reference of the kernel and 192 crates, built with rustdoc: one command, 434 s |
| [check-times.md](check-times.md) | how long the kernel and flake checks take, first run and again |
| [configure-by-script.md](configure-by-script.md) | the same choices without the menu: flags, JSON, exit statuses |
| [toolchain.md](toolchain.md) | the pinned Rust nightly, the target files, Nix and the host |
| [nix-flake.md](nix-flake.md) | the flake inputs, packages, apps, dev shell and checks |
| [make-targets.md](make-targets.md) | every `make` target, and the options a QEMU boot takes |
| [profiles.md](profiles.md) | the fourteen build profiles, the keys of `nonos.toml`, and how profiles differ from boot modes |
| [seal.md](seal.md) | what the seal reads, signs and writes, and what to do without the release keys |
| [reproducible-builds.md](reproducible-builds.md) | what is pinned, how to compare two builds, and what is not reproducible yet |
| [reproduce-the-proofs.md](reproduce-the-proofs.md) | the Lean, extraction, Verus and Kani checks: tools, pins, commands, and what a pass means |
| [sbom.md](sbom.md) | the CycloneDX bill of materials and the other supply chain records |
| [ci.md](ci.md) | the GitHub workflows, what runs on a pull request, and the checks in the run of 6 October 2026 |
| [host-tools.md](host-tools.md) | every program under `tools/`: what it does, what runs it, and how to call it by hand |
| [dev-mirror.md](dev-mirror.md) | the development mirror: how a development image installs Linux apps from this machine, and why no release image can |
| [feature-inventory.md](feature-inventory.md) | every kernel feature the default image leaves out, and why |
| [host-tools-market.md](host-tools-market.md) | the second part of the host tools page: keys, coverage, test vectors, assets, benchmarks, security checks and boot tests |
| [host-tools-gates.md](host-tools-gates.md) | the host tools the local gate, the static checks, the flake and the image build call by themselves |
| [host-tools-suites.md](host-tools-suites.md) | the host tools whose suites CI runs, the comparisons against Linux, and the tools a make target calls |

## From clone to boot

Install Nix ([toolchain.md](toolchain.md) says how), then get the source:

```
git clone https://github.com/NON-OS/microkernel
cd microkernel
```

Check that the machine can build:

```
make doctor
```

These two steps were run on 27 December 2026 on Linux x86_64 with Nix 2.34.6, the clone taken from a copy of the repository rather than from GitHub. The `doctor` target says for each target whether this machine can run it and what to do where it cannot, then ends with `This machine can build NONOS: make` when the build can start. When the machine lacks something, such as the free disk of a first build, it names what for each target, and make ends the report with `Error 1`: the report ran, and that line only says a target cannot start yet (`doctor`, [`mk/top/boot.mk:55-56`](../../mk/top/boot.mk#L55-L56 "doctor")). [toolchain.md](toolchain.md#nix) lists what each target needs.

Make an image you can boot, and boot it:

```
make image
make run
```

Not tested in this release.

- `make image` builds the image of the choice `make menu` saved in `.nonos-config`, and without one the Desktop goal of the menu; it says first which it took and why. `FOR=` names another: a goal (`desktop`, `laptop`, `server`, `airgap`, `small`, `everything`), a profile, or a choice saved under a name (`plan`, [`tools/nonos_make_words/choose.py:33`](../../tools/nonos_make_words/choose.py#L33 "plan")). `FOR=everything` is `make full`.
- `make run` starts the newest image, whichever command built it, and says which image it is, how old, from which commit and signed with which keys (`run_plan`, [`tools/nonos_make_words/__main__.py:60`](../../tools/nonos_make_words/__main__.py#L60 "run_plan")). `make status` says the same of every image here, whether each is up to date with the source, and the next step.
- Plain `make` opens the menu in a terminal; with no terminal it prints the words and builds nothing.

The unsigned build of the flake, and the development image, are the older way, and still there:

```
make build
make dev-image
make dev-boot
```

- `make build` runs `nix build` for the profile `nonos.toml` names, then the build receipt (`build`, [`Makefile:118-122`](../../Makefile#L118-L122 "build")). The receipt ends with a verdict, `REPRODUCED` when every artifact has the bytes of the receipt committed for that profile and `CHANGED` when other sources built it (`compare`, `tools/nonos-receipt:167-183`). It is written to `receipts/<profile>.json`, a committed file, so `git status` can show that file changed after a build.
- `make dev-image` builds the qemu profile development twin and seals it with throwaway keys, in a copy of the checkout under `target/dev/tree` (`TREE`, `tools/nonos-dev-image:43`). It runs its own build there through the seal and never reads `result/`, so it does not need the `make` before it (`main`, `tools/nonos-dev-image:146-160`). It prints the image path and `boot it: make dev-boot` when it is done.
- `make dev-boot` boots that image under QEMU with a software [TPM](../overview/glossary-stark-proof.md#tpm); `BOOT_DISK` and `QEMU_ARGS` pass more options ([`Makefile:65`](../../Makefile#L65 "BOOT_DISK")). It opens a QEMU window, GTK on Linux and Cocoa on macOS (`display`, [`tools/nonos_qemu/machine.py:56-60`](../../tools/nonos_qemu/machine.py#L56-L60 "display")), and prints the serial console in the terminal you ran it from (`serial`, [`tools/nonos_qemu/__main__.py:54`](../../tools/nonos_qemu/__main__.py#L54 "serial")). The window shows the NONOS boot menu, which starts `Standard` after a 10 second countdown ([Boot modes](../install/boot-modes.md)); a first boot then runs setup ([First boot](../install/first-boot.md)).

The first build fetches every pinned source. Every [seal](../overview/glossary-rollback-index.md#seal), a development one included, lays the `qwen3-0.6b` Qwen tier on the stick and downloads its pinned files unless they are already in `target/models/files` and match their pins (`STICK_TIER`, [`tools/nonos_seal/media.py:36-42`](../../tools/nonos_seal/media.py#L36-L42 "STICK_TIER")). Both steps need a network the first time ([seal.md](seal.md)).

A [development image](../overview/glossary-claim-epoch.md#development-image) is for testing. Its gates admit a [capsule](../overview/glossary-boot-root-record.md#capsule) on its path alone, without the [STARK proof](../overview/glossary-stark-proof.md#stark-proof), and its loader runs the development policy (`dev`, [`tools/nix/config.nix:124-128`](../../tools/nix/config.nix#L124-L128 "drop")). The seal refuses it for a release (`release`, [`tools/nonos_seal/__main__.py:47-48`](../../tools/nonos_seal/__main__.py#L47-L48 "release")). A release image needs the release keys, which the maintainers hold: see [seal.md](seal.md).

## Build, seal, boot

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    src[source tree] --> build[nix build]
    build --> result[unsigned artifacts]
    result --> seal[seal]
    keys[signing keys] --> seal
    seal --> image[sealed image]
    image --> qemu[QEMU]
    image --> stick[USB stick]
```

The work splits in two, and NONOS keeps the halves apart.

The build turns the source tree into unsigned artifacts with `nix build`: the kernel, every capsule, the Linux userland and the bootloader. It needs no key. The kernel build script signs a legacy manifest section that nothing reads, so the flake hands it a published placeholder that is the same on every machine (`placeholder`, [`tools/nix/image.nix:53-62`](../../tools/nix/image.nix#L53-L62 "placeholder")). The flake is designed so that two builds of one commit and one `nonos.toml` give the same bytes; [reproducible-builds.md](reproducible-builds.md) says how to check that, and what has not been checked.

The seal adds what only signing keys can add. It [enrolls](../overview/glossary-dma-pool.md#enrollment) every capsule, the kernel and the loader under STARK roots, signs the kernel, signs the loader for [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) when the Secure Boot db key is present (`secure_boot`, [`tools/nonos_seal/chain.py:97-105`](../../tools/nonos_seal/chain.py#L97-L105 "secure_boot")), and writes a sealed image: a disk image for a USB stick and an ISO. You boot the sealed image under QEMU or write it to a USB stick. The seal signs with keys the build never sees, so its output sits outside the reproducibility boundary of the build (`BOUNDARY`, [`tools/nix/manifest.py:25-29`](../../tools/nix/manifest.py#L25-L29 "BOUNDARY")); with the same keys and inputs it is deterministic too: ML-DSA-65 and P-256 sign deterministically and the draws of the enrollment are derived under the enroll key ([Deterministic signing and enrollment](../security/signing-determinism.md)), and two clean seals of one commit give the same ESP.

| | the build | the seal |
|---|---|---|
| command | `make build`, or `nix build` | `make release` (once `make seal`), or `nix run .#seal` |
| who runs it | anyone | the maintainers for a release; anyone, with throwaway keys, through `make dev-image` |
| needs a key | no | yes |
| output | `result/` | one folder per profile under `target/release/` |
| same bytes on two machines | yes, by design | yes, with the same keys and inputs |

## Another profile

`nonos.toml` picks the [build profile](../overview/glossary-boot-root-record.md#build-profile), and `standard` is the default (`profile`, [`nonos.toml:23`](../../nonos.toml#L23 "profile")). Name another one for a single build without editing the file:

```
make build PROFILE=hardened
nix build .#hardened
```

Not tested in this release.

Both build the `hardened` profile with the rest of `nonos.toml` unchanged (`ATTR`, [`Makefile:52`](../../Makefile#L52 "ATTR")). [profiles.md](profiles.md) lists the fourteen profiles and what each takes out.

## See also

- [Get an image](../install/get-an-image.md)
- [Write a USB stick](../install/usb-stick.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Reproduce the proofs](reproduce-the-proofs.md)
- [Build evidence](evidence/README.md): screenshots of booted build runs, by date
- [Architecture in one diagram](../overview/architecture.md)
- [flake.nix](../../flake.nix) and [nonos.toml](../../nonos.toml)