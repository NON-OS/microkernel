# SBOM

Get the NONOS bill of materials here, see what it lists and what it leaves out, and find the other records of what the build is made of.

## Get it

```
nix build .#sbom
jq '.components | length' result
```

Not tested in this release.

`nix build .#sbom` writes `nonos.cdx.json`, a CycloneDX 1.5 document (`bom`, [`tools/nix/sbom.nix:120-132`](../../tools/nix/sbom.nix#L120-L132 "bom")). The same file sits in the `result/` of every build (`sbom`, [`tools/nix/artifacts.nix:71`](../../tools/nix/artifacts.nix#L71 "passthru")), is published with every release (`assets`, `.github/workflows/ci-release-artifacts.yml:60-64`), and is kept with the reports of the supply chain workflow, which fails when it is not CycloneDX or lists no component (`jq`, `.github/workflows/ci-supply-chain.yml:37-44`). `make check` ends by printing how many components it lists and how many are pinned by hash (`sbom_out`, `tools/nonos-check-report:92-110`).

It is computed from the pins themselves, the `lockFiles` and the other pin files, not from what one run happened to fetch, so it is the same file on every machine ([`tools/nix/sbom.nix:1-8`](../../tools/nix/sbom.nix#L1-L8 "lockFiles")). No SPDX document is produced.

## What it lists

The component of the document itself is the operating system `nonos`, at the version in [VERSION](../../VERSION) (`metadata`, [`tools/nix/sbom.nix:124-127`](../../tools/nix/sbom.nix#L124-L127 "metadata")). The components are:

| component | type | identified by |
|---|---|---|
| every crate of every lock file the build reads | `library` | name, version and `pkg:cargo` package URL, with the SHA-256 from the lock for a crates.io crate, or the git URL and commit for a git crate (`crate`, [`tools/nix/sbom.nix:27-42`](../../tools/nix/sbom.nix#L27-L42 "crate")) |
| every entry of [sources.txt](../../tools/nix/sources.txt): the sources of the Linux userland, the Zig and CMake releases, llama.cpp | `library`, or `application` for Zig and CMake | name and download URL, with the SHA-256 when the pin is one (`source`, [`tools/nix/sbom.nix:44-50`](../../tools/nix/sbom.nix#L44-L50 "source")) |
| the flake inputs nixpkgs, rust-overlay and starks | `framework` | the locked commit, the repository URL and the NAR hash (`flakeInput`, [`tools/nix/sbom.nix:105-112`](../../tools/nix/sbom.nix#L105-L112 "flakeInput")) |
| the toolchain | `application` | the versions of Rust, CMake, clang and Python (`toolchain`, [`tools/nix/sbom.nix:113-118`](../../tools/nix/sbom.nix#L113-L118 "toolchain")) |

Crates that appear in several locks are listed once for each name, version and source (`crates`, [`tools/nix/sbom.nix:10-12`](../../tools/nix/sbom.nix#L10-L12 "crates")).

The lock files it reads are those of the kernel, the loader, the standard library for `-Zbuild-std`, those of ripgrep and fd, of every [capsule](../overview/glossary-boot-root-record.md#capsule) built from source, of the crates.io tools packaged as capsules, of `nonos-rt`, the startup object of `std` capsules, and of the host tools: the signing and enrollment tools, `embed-trailer`, `sign-kernel`, `nonos-mk`, `nonos-pack` and `nonos-verify` (`lockFiles`, [`tools/nix/default.nix:33-41`](../../tools/nix/default.nix#L33-L41 "lockFiles")).

## What it leaves out

- Test only crates: the locks of the [proof crates](../overview/glossary-peer-list.md#proof-crate) and of the attestation test battery are not in `lockFiles`, so their dependencies are listed only when another lock names them too (`lockFiles`, [`tools/nix/default.nix:33-41`](../../tools/nix/default.nix#L33-L41 "lockFiles")).
- Nix packages other than the four toolchain entries, such as QEMU, swtpm, Go or the image tools. They come from nixpkgs at the commit the `nixpkgs` component names, and the document does not list them one by one.
- A hash for llama.cpp: its pin is a Nix tree hash rather than a SHA-256 hex string, so it is listed with its URL only (`source`, [`tools/nix/sbom.nix:44-50`](../../tools/nix/sbom.nix#L44-L50 "source")).

## The cargo SBOM and the policy checks

The supply chain workflow also runs `nonos-verify supply-chain` in the development shell (`.github/workflows/ci-supply-chain.yml`). From the repository root, it runs (`run`, [`nonos-verify/src/supply_chain.rs:9-76`](../../nonos-verify/src/supply_chain.rs#L9-L76 "run")):

| step | what it does |
|---|---|
| `cargo audit --json` | the RustSec advisory scan |
| `cargo deny check` | the policy in [deny.toml](../../deny.toml) |
| `cargo tree --workspace --duplicates` | records crates present in more than one version |
| `git submodule status --recursive` | fails when a submodule is off its committed pin |
| `cargo cyclonedx --format json` | a second, cargo generated CycloneDX SBOM |

The tools come from the flake shell (`tools/nix/shell.nix`). Each command runs in the folder the tool was started from (`run_logged`, [`nonos-verify/src/sh.rs:8-9`](../../nonos-verify/src/sh.rs#L8-L9 "run_logged")), and the root `Cargo.toml` declares no workspace, so the four cargo steps read the kernel crate and its `Cargo.lock` alone. The loader, the capsules and the host tools keep their own locks, which these steps do not scan; the bill of materials above lists their crates.

The `deny.toml` policy, for the kernel crate:

- licences: only those on the allow list are accepted, among them `AGPL-3.0`, `Apache-2.0`, `MIT`, `BSD-3-Clause`, `ISC`, `MPL-2.0` and `Zlib` (`allow`, `deny.toml:29-50`);
- bans: `openssl`, `openssl-sys` and `time` below 0.3 are refused, and a wildcard version is refused (`deny`, `deny.toml:58-70`);
- sources: crates.io and the STARKs git repository only (`sources`, `deny.toml:74-78`);
- advisories: yanked crates are refused, and on 2026-12-20 no advisory is tolerated: the ignore list is empty ([`deny.toml:29`](../../deny.toml#L29 "ignore")).

The flake check `sbom-licences` holds every licence the bill of materials names to that allow list, crates of every lock included. A part never linked into NONOS code can instead be named in [beside.json](../../tools/nonos_sbom/beside.json): a program the Linux personality runs, data it reads, firmware a card runs, or a tool of the build machine. Each entry gives the exact licence the bill names, why the part may ship beside AGPL code, and where the image carries its licence text and the record of its source (`refused`, [`tools/nonos_sbom/allowed.py:106`](../../tools/nonos_sbom/allowed.py#L106 "refused")). A part named nowhere is refused, and so is a listed part whose licence is no longer the one written for it. Each text and source path must be one the store or the firmware directory carries, and an entry the bill no longer needs fails too (`beside_problems`, [`tools/nonos_sbom/allowed.py:141`](../../tools/nonos_sbom/allowed.py#L141 "beside_problems")). The Linux programs get their licence texts from the pinned tarballs at build time, under `/linux/usr/share/licenses/<source>/` with a `SOURCE` file naming the URL and sha256 of that source ([licences.txt](../../tools/linux-userland/licences.txt)); the MediaTek licence lies beside the firmware at `EFI/nonos/firmware/mediatek/LICENCE.mediatek`.

## The copyleft sources

`make copyleft-sources` writes the source of every copyleft part the image ships into `target/copyleft-sources`, or the directory `SOURCES_OUT` names, to keep beside a release. A part of [beside.json](../../tools/nonos_sbom/beside.json) counts when its licence names the GPL, LGPL or AGPL and the image carries it. Each program it ships in is built by one recipe of `tools/linux-userland`, and every pin of that recipe in [userland.nix](../../tools/nix/userland.nix) is gathered: for `python3` and `sqlite3`, which link readline, that is every library they are built from and the six readline patches (`plan`, [`tools/nonos_sbom/copyleft_sources.py:239`](../../tools/nonos_sbom/copyleft_sources.py#L239 "def plan")).

The directory holds `sources/`, each pinned file held to its sha256 in [sources.txt](../../tools/nix/sources.txt); `build/`, the driver, the recipes, the libraries they call and the files they read, at their paths in the tree; `manifest.json`, each part with its licence and the recipes it reaches; and `SHA256SUMS` for `sha256sum -c`. The tool fetches into the cache the userland build keeps, then checks what it wrote: every source and script with the right bytes and nothing else (`verify`, [`tools/nonos_sbom/copyleft_sources.py:386`](../../tools/nonos_sbom/copyleft_sources.py#L386 "def verify")). `python3 tools/nonos-copyleft-sources --verify DIR` checks a directory again, and `--plan` reads the tree alone; `nonos-ci/local-checks.sh` runs `--plan`, so a copyleft part no recipe pins, or a recipe that fetches a source its pins do not name, fails the change that adds it. Nothing is published.

## The other records

| record | what it pins or lists |
|---|---|
| each crate `Cargo.lock` | every dependency by name, version and sha256; the tree has no workspace, so every crate keeps its own (`Cargo.lock`, `tools/nix/vendor.nix:1-9`) |
| [flake.lock](../../flake.lock) | the three flake inputs by commit and NAR hash |
| [tools/nix/sources.txt](../../tools/nix/sources.txt) | 47 sources and toolchain releases by URL and hash |
| [tools/nix/git-sources.json](../../tools/nix/git-sources.json) | every git dependency other than STARKs by tree hash |
| [tools/nix/dart-sources.json](../../tools/nix/dart-sources.json) | the sources of the Dart VM AOT runtime by commit and tree hash, and the prebuilt Dart SDK zip by sha256; read by [tools/nix/dart-runtime.nix](../../tools/nix/dart-runtime.nix), the build of the Dart runtime and dart-hello ([the Dart page](../proposals/native-runtimes-dart.md)) |
| [tools/nix/dotnet-sources.json](../../tools/nix/dotnet-sources.json) | three NuGet packages of .NET 10.0.16 (ilc of linux-musl-x64, the NativeAOT pack, the reference assemblies) by size, sha256 and sha512, and the Nix store paths that run them by NAR hash; read by [tools/nonos_dotnet](../../tools/nonos_dotnet/__init__.py) for the .NET probe ([the .NET page](../proposals/native-runtimes-dotnet.md)) |
| [tools/nix/inputs.json](../../tools/nix/inputs.json) | the files each cargo build reads |
| [tools/nix/capsules.json](../../tools/nix/capsules.json) and [store.json](../../tools/nix/store.json) | every capsule and every entry of the [package store](../overview/glossary-linux-personality.md#package-store), as make declares them |
| `nonos-build.json` in `result/` | every artifact of one build by sha256, with the resolved configuration |
| [third_party/pqclean/PROVENANCE.md](../../third_party/pqclean/PROVENANCE.md) | the vendored PQClean snapshot and the algorithms compiled from it |
| [third_party/minimp3/LICENSE](../../third_party/minimp3/LICENSE) | the licence of the vendored minimp3 decoder |
| [third_party/redox/IMPORT_MAP.md](../../third_party/redox/IMPORT_MAP.md) | reference material from Redox OS, pinned by commit; it is not compiled into NONOS |

## See also

- [Reproducible builds](reproducible-builds.md)
- [The Nix flake](nix-flake.md)
- [CI](ci.md)
- [Reporting a vulnerability](../security/reporting-a-vulnerability.md)
- [CycloneDX specification](https://cyclonedx.org/specification/overview/)
