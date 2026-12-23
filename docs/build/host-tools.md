# Host tools

Look up what each program under `tools/` does, what runs it and how to call it yourself: all of them run on the build machine, never on NONOS.

## How to run them

Run every tool from the root of the checkout. The Python tools run as `python3 tools/<name>`, the shell tools as `tools/<name>`. Tools that need the pinned toolchain run inside the flake shell, which `make shell` opens with `nix develop` (`shell`, [`Makefile:144-145`](../../Makefile#L144-L145 "shell")).

The tables below say what runs each tool:

- a make target, such as `make check`. The `nonos-mk-*` targets live in `mk/` and enter `nix develop` on their own when you are outside it (`NONOS_IN_FLAKE`, [`Makefile:164-169`](../../Makefile#L164-L169 "NONOS_IN_FLAKE"));
- a flake app (`nix run .#<app>`) or a flake check (`nix flake check`, or `make check`);
- a GitHub workflow under `.github/workflows`;
- the [seal](../overview/glossary-rollback-index.md#seal), which calls several of them in turn;
- you, by hand, when nothing in the tree calls it.

`tools/` holds 210 entries on 2026-12-20. Some are a launcher and the package it starts, such as `tools/nonos-qemu` and `tools/nonos_qemu`; those share a row. `tools/nix` holds the files of the flake itself, described in [The Nix flake](nix-flake.md).

Where the text says an example was run, it gives the date of the run. Every other example was not tested in this release.

## How the store and boot tools fit together

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    fetch[nonos-linux-fetch] --> sysroot[sysroot]
    sysroot --> lpack[nonos-linux-pack]
    ubuild[nonos-linux-userland-build] --> spack[nonos-store-pack]
    lpack --> spack
    spack --> image[disk image]
    image --> scheck[nonos-store-check]
    image --> qemu[nonos_qemu]
    qemu --> drive[nonos-drive]
    relay[nonos-mirror-relay] --> qemu
```

A Linux program reaches a disk image in one of two ways. The build compiles the programs of the image itself with `nonos-linux-userland-build`, and each one is signed and [enrolled](../overview/glossary-dma-pool.md#enrollment) like a [capsule](../overview/glossary-boot-root-record.md#capsule), with the three files that prove it beside it in the store (`linux_userland_files`, [`userland/linux_userland/Userland.mk:128-155`](../../userland/linux_userland/Userland.mk#L128-L155 "linux_userland_files")). For any other program, `nonos-linux-fetch` unpacks Alpine packages into a sysroot and `nonos-linux-pack` works out which files the program needs; nothing on that path signs it. Both end in `nonos-store-pack`, which writes the [package store](../overview/glossary-linux-personality.md#package-store) into the disk image. `nonos-store-check` reads that store back the way the system will. `tools/nonos_qemu` boots the image, `nonos-drive` operates it, and `nonos-mirror-relay` serves package mirrors to it.

## Parts

- [Boot and drive: QEMU, development images, driving a booted image, package mirrors](host-tools-boot.md)
- [Store and packages: the store, capsule packing, and Linux programs](host-tools-store.md)
- [Market: keys, coverage, vectors, assets and apps](host-tools-market.md)
- [Benchmarks, security checks, and boot tests with no scripts](host-tools-market-checks.md)
- [What the gates run: the helpers the local gate, the static checks and the flake call](host-tools-gates.md)
- [Runtime suites and build steps: the comparisons against Linux, and the tools a make target calls](host-tools-suites.md)

## See also

- [Build NONOS](README.md)
- [Make targets](make-targets.md)
- [The Nix flake](nix-flake.md)
- [The seal](seal.md)
- [CI](ci.md)
- [Reproducible builds](reproducible-builds.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Checking the security claims yourself](../security/checking-the-claims.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [The Linux personality](../userland/linux-personality.md)
- [Storage drivers](../drivers/storage/README.md)
