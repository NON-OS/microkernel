# Reproducible builds

Check a NONOS build yourself: what is pinned, where the reproducible boundary runs, how to compare two builds, and what is not reproducible yet.

## The boundary

The artifacts in `result/` are built to be reproducible: the same commit and the same `nonos.toml` should give the same bytes on any machine. [Enrollment](../overview/glossary-dma-pool.md#enrollment) and signing sit outside that tree, because the [seal](../overview/glossary-rollback-index.md#seal) signs and enrolls with keys the build never sees; with the same keys they are deterministic too, each [STARK proof](../overview/glossary-stark-proof.md#stark-proof) blinding derived under the enroll key (`BOUNDARY`, [`tools/nix/manifest.py:25-29`](../../tools/nix/manifest.py#L25-L29 "BOUNDARY")). The boundary is the tree the flake `artifacts` function writes: the kernel ELF, every [capsule](../overview/glossary-boot-root-record.md#capsule) ELF, the Linux userland, the loader EFI binary and the bill of materials (`artifacts`, [`tools/nix/artifacts.nix:1-15`](../../tools/nix/artifacts.nix#L1-L15 "artifacts")).

The sealed image still traces back to the source. The last check of the seal rebuilds the kernel and the loader from the tree with `nix build` and stops unless they are the bytes it sealed (`reproduced`, [`tools/nonos_seal/verify.py:70-86`](../../tools/nonos_seal/verify.py#L70-L86 "reproduced")).

## What is pinned

| what | pinned by |
|---|---|
| nixpkgs, rust-overlay and STARKs | commit and NAR hash in [flake.lock](../../flake.lock) |
| Rust | the nightly in [rust-toolchain.toml](../../rust-toolchain.toml), read by the flake through rust-overlay |
| every crate | the sha256 in the `Cargo.lock` of the crate itself; each crate is a fixed output derivation keyed by it (`vendor.nix`, `tools/nix/vendor.nix:1-14`) |
| git dependencies | STARKs by the flake input, every other one by tree hash in [git-sources.json](../../tools/nix/git-sources.json), the Dart VM sources by tree hash in [dart-sources.json](../../tools/nix/dart-sources.json), and the .NET NativeAOT packages by sha256 in [dotnet-sources.json](../../tools/nix/dotnet-sources.json) |
| C sources and the Zig, CMake and llama.cpp releases | name, URL and hash in [sources.txt](../../tools/nix/sources.txt), 47 entries: a sha256 for each tarball, a commit and Nix tree hash for llama.cpp |
| CMake, Go and clang from nixpkgs | a version asserted when the flake evaluates (`assert`, [`tools/nix/pins.nix:79-82`](../../tools/nix/pins.nix#L79-L82 "assert")) |
| the standard library lock for `-Zbuild-std` | a committed copy, held to the copy in the toolchain by the `rust-src-lock` check (`rustSrcLock`, [`tools/nix/checks.nix:594-599`](../../tools/nix/checks.nix#L594-L599 "rustSrcLock")) |
| the committed BusyBox binary | held to a BusyBox built from source by the `busybox-source` check (`busybox`, [`tools/nix/checks.nix:587-592`](../../tools/nix/checks.nix#L587-L592 "busybox")) |
| GitHub Actions | each action by commit hash, such as `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` |
| the devcontainer | the Debian base image by digest, and Nix 2.34.6 by the sha256 of its installer (`NIX_INSTALLER_SHA256`, `.devcontainer/Dockerfile:6-27`) |

Every `Cargo.lock` that uses STARKs must name the commit `flake.lock` pins, or the `starks-pin` check fails (`starks`, [`tools/nix/checks.nix:547-549`](../../tools/nix/checks.nix#L547-L549 "starks")).

## How the build keeps the host out

- Each cargo build runs in the Nix sandbox, offline and `--frozen`, against a vendor directory that holds exactly the crates of its lock (`setup`, [`tools/nix/vendor.nix:200-214`](../../tools/nix/vendor.nix#L200-L214 "setup")).
- A rustc wrapper rewrites every build path it would write into a binary to `/cargo`, `/rust` or `/nonos`, so the bytes do not depend on where the build ran (`rustcWrapper`, [`tools/nix/vendor.nix:195-202`](../../tools/nix/vendor.nix#L195-L202 "rustcWrapper")).
- Every artifact carries the time of the commit, never that of the clock: `SOURCE_DATE_EPOCH` is the flake `lastModified` (`epoch`, [`tools/nix/image.nix:45-46`](../../tools/nix/image.nix#L45-L46 "epoch")).
- The kernel build script asks git for the commit; in the sandbox a small shim answers with the commit the flake was evaluated at (`gitShim`, [`tools/nix/image.nix:33-42`](../../tools/nix/image.nix#L33-L42 "gitShim")).
- The Nix fixup phase is turned off, so nothing strips or patches a NONOS binary after it is built (`dontFixup`, [`tools/nix/rustbuild.nix:32-35`](../../tools/nix/rustbuild.nix#L32-L35 "dontFixup")).
- Every C file built into the kernel or a capsule goes through the one pinned clang, and the Linux userland through the pinned Zig, so no host compiler reaches an artifact (`llvm`, [`tools/nix/pins.nix:23-30`](../../tools/nix/pins.nix#L23-L30 "zig")).
- The FAT volume serial and every timestamp on the [ESP](../overview/glossary-dma-pool.md#esp), the USB image and the ISO are fixed values (`IMAGE_DATE`, [`tools/nonos_seal/media.py:43-45`](../../tools/nonos_seal/media.py#L43-L45 "IMAGE_DATE")).

## Parts

- [Compare two builds: the committed receipt, two machines, CI, a published release](reproducible-builds-compare.md)
- [A development image built twice](reproducible-builds-dev-image.md)

## What is not reproducible yet

- The sealed image, by design: its signatures, [trailers](../overview/glossary-amnesic-boot.md#trailer) and roots differ from one seal to the next.
- A commit that adds a capsule before its seal is committed: the kernel embeds every shipped capsule certificate, manifest and trailer, so `result/` holds `kernel/README` instead of a kernel (`kernelNote`, [`tools/nix/artifacts.nix:28-30`](../../tools/nix/artifacts.nix#L28-L30 "kernelNote")). The loader likewise needs the kernel public keys committed (`loaderNote`, [`tools/nix/artifacts.nix:27-28`](../../tools/nix/artifacts.nix#L27-L28 "loaderNote")).
- The cross-system comparison in CI as written: `nonos-verify reproducible` also requires the `config` sections to match (`same_config`, [`nonos-verify/src/reproducible/manifests.rs:42-43`](../../nonos-verify/src/reproducible/manifests.rs#L42-L43 "same_config")), and they carry the toolchain store paths of each host, so builds on two host systems are not expected to pass it. No run of it is checked in this release.
- On the check run recorded for this commit, the `inputs` check failed for three crates and one proof check did not evaluate. [ci.md](ci.md) lists the state of every check and what the two results have in common.
- The `busybox-source` check did not run on that check run, because the machine could not download the pinned Zig compiler. The committed BusyBox binary is not compared with a build from source in this release.
- The older make build in `mk/` is outside these guarantees. It takes its time from git, or in a tree without git the time nix pins (`SOURCE_DATE_EPOCH`, [`mk/00-config.mk:41`](../../mk/00-config.mk#L41 "SOURCE_DATE_EPOCH")), and signs with local keys; its one reproducibility check builds the loader twice on one machine and compares the bytes (`nonos-mk-verify-reproducible-boot`, [`mk/20-build.mk:316-329`](../../mk/20-build.mk#L316-L329 "SOURCE_DATE_EPOCH")).
- A comparison of the artifacts of this commit built on two machines is not tested in this release.

## See also

- [The seal](seal.md)
- [SBOM](sbom.md)
- [CI](ci.md)
- [Rollback protection](../security/rollback-protection.md)
- [Get an image](../install/get-an-image.md)
