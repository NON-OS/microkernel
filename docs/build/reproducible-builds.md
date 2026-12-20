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
| the standard library lock for `-Zbuild-std` | a committed copy, held to the copy in the toolchain by the `rust-src-lock` check (`rustSrcLock`, [`tools/nix/checks.nix:564-569`](../../tools/nix/checks.nix#L564-L569 "rustSrcLock")) |
| the committed BusyBox binary | held to a BusyBox built from source by the `busybox-source` check (`busybox`, [`tools/nix/checks.nix:557-562`](../../tools/nix/checks.nix#L557-L562 "busybox")) |
| GitHub Actions | each action by commit hash, such as `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` |
| the devcontainer | the Debian base image by digest, and Nix 2.34.6 by the sha256 of its installer (`NIX_INSTALLER_SHA256`, `.devcontainer/Dockerfile:6-27`) |

Every `Cargo.lock` that uses STARKs must name the commit `flake.lock` pins, or the `starks-pin` check fails (`starks`, [`tools/nix/checks.nix:516-518`](../../tools/nix/checks.nix#L516-L518 "starks")).

## How the build keeps the host out

- Each cargo build runs in the Nix sandbox, offline and `--frozen`, against a vendor directory that holds exactly the crates of its lock (`setup`, [`tools/nix/vendor.nix:200-214`](../../tools/nix/vendor.nix#L200-L214 "setup")).
- A rustc wrapper rewrites every build path it would write into a binary to `/cargo`, `/rust` or `/nonos`, so the bytes do not depend on where the build ran (`rustcWrapper`, [`tools/nix/vendor.nix:195-202`](../../tools/nix/vendor.nix#L195-L202 "rustcWrapper")).
- Every artifact carries the time of the commit, never that of the clock: `SOURCE_DATE_EPOCH` is the flake `lastModified` (`epoch`, [`tools/nix/image.nix:45-46`](../../tools/nix/image.nix#L45-L46 "epoch")).
- The kernel build script asks git for the commit; in the sandbox a small shim answers with the commit the flake was evaluated at (`gitShim`, [`tools/nix/image.nix:33-42`](../../tools/nix/image.nix#L33-L42 "gitShim")).
- The Nix fixup phase is turned off, so nothing strips or patches a NONOS binary after it is built (`dontFixup`, [`tools/nix/rustbuild.nix:32-35`](../../tools/nix/rustbuild.nix#L32-L35 "dontFixup")).
- Every C file built into the kernel or a capsule goes through the one pinned clang, and the Linux userland through the pinned Zig, so no host compiler reaches an artifact (`llvm`, [`tools/nix/pins.nix:23-30`](../../tools/nix/pins.nix#L23-L30 "zig")).
- The FAT volume serial and every timestamp on the [ESP](../overview/glossary-dma-pool.md#esp), the USB image and the ISO are fixed values (`IMAGE_DATE`, [`tools/nonos_seal/media.py:43-45`](../../tools/nonos_seal/media.py#L43-L45 "IMAGE_DATE")).

## Compare two builds

### Against the committed receipt

`make build` ends with the build receipt: every artifact by sha256, the toolchain, and every pinned input by hash. The receipt is then held to the one committed for the same profile. When none is committed yet, it says so and compares nothing; otherwise it gives one of three verdicts (`compare`, `tools/nonos-receipt:167-183`):

| verdict | meaning |
|---|---|
| `REPRODUCED` | every artifact is byte for byte the committed one |
| `CHANGED` | artifacts differ, and so does the commit, a pinned input or a toolchain store path; commit the new receipt once the change is meant |
| `NOT REPRODUCED` | the same commit and inputs gave different bytes |

Every other outcome writes the new receipt in place of the committed one in your checkout. A `NOT REPRODUCED` build never replaces the receipt it failed: it is written beside it as `<profile>.rejected.json`, and `make` exits with an error (`rejected`, `tools/nonos-receipt:256-263`). The header says `(uncommitted changes)` when the tree is dirty (`tree_clean`, `tools/nonos-receipt:198`); only a receipt written from a clean tree is one to commit.

### Between two machines

Build the same commit on both machines, from a clean checkout, then compare the `artifacts` sections of the two manifests:

```
nix build .#default
nix develop --command jq -S .artifacts result/nonos-build.json > artifacts-this-machine.json
diff artifacts-this-machine.json artifacts-other-machine.json
```

Not tested in this release.

Compare `artifacts`, not the whole file. The `config` section also names each toolchain by its Nix store path, and those paths differ from one host system to another (`toolchain_paths`, [`tools/nix/artifacts.nix:31-39`](../../tools/nix/artifacts.nix#L31-L39 "config")). The kernel embeds the short commit, and Nix gives a tree with uncommitted changes another one, so a dirty checkout does not match a clean one (`rev`, `tools/nix/image.nix:23-26`).

### What CI compares

```mermaid
flowchart LR
    a[Linux x86_64 build] --> cmp[nonos-verify reproducible]
    b[Linux aarch64 build] --> cmp
    c[macOS build] --> cmp
```

The `ci-reproducible` workflow builds the default package on Linux x86_64, Linux aarch64 and macOS, with no binary cache, so no machine can take the output of another (`matrix`, `.github/workflows/ci-reproducible.yml:36-55`). It hands the three `nonos-build.json` files to `nonos-verify reproducible`, which fails unless every manifest names the same files with the same hashes and the same `config` (`compare`, [`nonos-verify/src/reproducible/manifests.rs:26-51`](../../nonos-verify/src/reproducible/manifests.rs#L26-L51 "compare")). `ci.yml` runs it on every pull request and on pushes to `main` and `develop`, and the nightly and release workflows run it too.

### A published release

A release carries `SHA256SUMS` and `BLAKE3SUMS` over its assets, `nonos-build.json` and the bill of materials (`assets`, `.github/workflows/ci-release-artifacts.yml:60-64`), and a signed build provenance statement for every asset, which `gh attestation verify` checks with no key from NONOS (`uses`, `.github/workflows/release.yml:106-112`):

```
gh attestation verify nonos.cdx.json --repo NON-OS/microkernel
```

Not tested in this release.

## What is not reproducible yet

- The sealed image, by design: its signatures, [trailers](../overview/glossary-amnesic-boot.md#trailer) and roots differ from one seal to the next.
- A commit that adds a capsule before its seal is committed: the kernel embeds every shipped capsule certificate, manifest and trailer, so `result/` holds `kernel/README` instead of a kernel (`kernelNote`, [`tools/nix/artifacts.nix:28-30`](../../tools/nix/artifacts.nix#L28-L30 "kernelNote")). The loader likewise needs the kernel public keys committed (`loaderNote`, [`tools/nix/artifacts.nix:27-28`](../../tools/nix/artifacts.nix#L27-L28 "loaderNote")).
- The cross-system comparison in CI as written: `nonos-verify reproducible` also requires the `config` sections to match (`same_config`, [`nonos-verify/src/reproducible/manifests.rs:42-43`](../../nonos-verify/src/reproducible/manifests.rs#L42-L43 "same_config")), and they carry the toolchain store paths of each host, so builds on two host systems are not expected to pass it. No run of it is checked in this release.
- On the check run recorded for this commit, the `inputs` check failed for three crates and one proof check did not evaluate. [ci.md](ci.md) lists the state of every check and what the two results have in common.
- The `busybox-source` check did not run on that check run, because the machine could not download the pinned Zig compiler. The committed BusyBox binary is not compared with a build from source in this release.
- The older make build in `mk/` is outside these guarantees. It takes its time from git (`SOURCE_DATE_EPOCH`, [`mk/00-config.mk:20`](../../mk/00-config.mk#L20 "SOURCE_DATE_EPOCH")) and signs with local keys; its one reproducibility check builds the loader twice on one machine and compares the bytes (`nonos-mk-verify-reproducible-boot`, [`mk/20-build.mk:316-329`](../../mk/20-build.mk#L316-L329 "SOURCE_DATE_EPOCH")).
- A comparison of the artifacts of this commit built on two machines is not tested in this release.

## A development image built twice

A development image (`make dev-image`, [Seal](seal.md)) is sealed too, so it
falls past the boundary, but three of its differences came from the tooling
rather than from signing, and are gone:

- the stick GPT drew a fresh disk and ESP GUID on each run; each is now a
  name-based UUID over the files of the ESP (`tools/nonos_seal/gpt_ids.py`);
- the trust anchor and publisher keys of the copy were made anew on each run; a
  pair already made is now kept (`NONOS_SCRATCH_KEEP` in
  `nonos-ci/scratch-trust-bootstrap.sh`);
- the copy was committed at the time of the clock, and the kernel names that
  commit; it is now dated at `tools/nix/source-date-epoch`.

The draws of the seal itself are gone too. The pad seed and proof
blinding of the enrollment are derived under the enroll key
([Deterministic signing and enrollment](../security/signing-determinism.md#the-draws-of-the-enrollment-derived)),
every ML-DSA-65 signature, release and manifest alike, takes the FIPS 204
deterministic mode, and every P-256 approval takes the RFC 6979 nonce
([P-256 approvals](../security/signing-determinism.md#p-256-approvals-rfc-6979)).
With the same commit, keys and inputs, a sealed image rebuilds to the same
bytes; what no build reproduces is the enrollment of a machine at install
time.
`tools/nonos-image-twice` builds a profile development image twice and,
when the two differ, names each region that does (the GPT, a partition by
name, or the space outside them); `--compare A B` does the same for two
images already built.

Every key the copy signs with must be the same file in both builds. make
makes the kernel ML-DSA-65 seed, `KERNEL_MLDSA65_KEY`, by default
`kernel_mldsa65.seed` under `KEYS_DIR`
([`mk/00-config.mk:86-87`](../../mk/00-config.mk#L86-L87 "KERNEL_MLDSA65_PREFIX")),
whenever it is missing
([`mk/10-qemu.mk:180-183`](../../mk/10-qemu.mk#L180-L183 "KERNEL_MLDSA65_KEY")), so a clean that removes it, `git clean -x` for one,
signs the kernel with a new key, the loader embeds the new public key, and
the loader root changes with it. Keep that seed with `.keys`, or name one
with `KERNEL_MLDSA65_KEY`. `tools/nonos-image-twice` hashes every file under
the `.keys` of the copy and `nonos-bootloader/keys` after each build and names
any that differs.

## See also

- [The seal](seal.md)
- [SBOM](sbom.md)
- [CI](ci.md)
- [Rollback protection](../security/rollback-protection.md)
- [Get an image](../install/get-an-image.md)
