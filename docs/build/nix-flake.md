# The Nix flake

Use the flake directly: what it takes in, the packages and apps it gives out, and how to run its checks one at a time or all together.

## Inputs

[flake.nix](../../flake.nix) has three inputs, and [flake.lock](../../flake.lock) pins each to one commit and one NAR hash (`inputs`, `flake.nix:18-33`):

| input | follows | locked commit |
|---|---|---|
| `nixpkgs` | `github:NixOS/nixpkgs/nixos-unstable` | `c59305bab2065cfecc4944690d9eedbb56f3a9fa` at `flake.lock:9` |
| `rust-overlay` | `github:oxalica/rust-overlay`, with its own nixpkgs replaced by that of this flake | `dcee1adabb61484343af863501d2e3d91ef51f72` at `flake.lock:37` |
| `starks` | `github:NON-OS/STARKs/main`, read as source and not as a flake | `a41bb8bb0dacfea614acc6fb500d0b96abd78d2b` at `flake.lock:53` |

`starks` is the STARK prover and verifier the kernel, the loader and the enroll tool are built with, and the flake is the only place it is pinned (`starks`, `flake.nix:24-32`). Every `Cargo.lock` that uses it must name the same commit, and the `starks-pin` check fails when one does not (`starks-pin`, [`tools/nix/checks.nix:304-306`](../../tools/nix/checks.nix#L304-L306 "static-hygiene")). The `starks-bump` workflow moves the input when STARKs main moves and opens a pull request; it never merges (`cron`, `.github/workflows/starks-bump.yml:3-14`).

## Outputs

The flake gives `packages`, `checks`, `apps`, `devShells` and `formatter` for each host in `systems` (`flake.nix:38-50`). [tools/nix/default.nix](../../tools/nix/default.nix) wires one file per job together for each host.

### Packages

List them:

```
nix eval --json .#packages.x86_64-linux --apply builtins.attrNames
```

On x86_64-linux this lists 175 packages:

| package | what it is |
|---|---|
| `default` | the build `nonos.toml` describes: every artifact and `nonos-build.json` (`default`, [`tools/nix/default.nix:82-84`](../../tools/nix/default.nix#L82-L84 "default")) |
| `standard`, `hardened`, `airgapped`, `qemu`, `dev`, `core` | the same for each [build profile](../overview/glossary-boot-root-record.md#build-profile), the rest of `nonos.toml` unchanged (`profiles`, [`tools/nix/default.nix:142`](../../tools/nix/default.nix#L142 "profiles")) |
| `standard-dev`, `hardened-dev`, `airgapped-dev`, `qemu-dev`, `core-dev` | each profile development twin, with path-only [attestation](../overview/glossary-amnesic-boot.md#attestation) (`nameValuePair`, [`tools/nix/default.nix:86-88`](../../tools/nix/default.nix#L86-L88 "nameValuePair")) |
| `kernel`, `bootloader` | the kernel and the loader of the configured build alone (`kernel`, [`tools/nix/default.nix:90-91`](../../tools/nix/default.nix#L90-L91 "kernel")) |
| `capsules` and `capsule-<slug>` | the entries of the build catalogue `tools/nix/capsules.json` that are not development tools, together and each alone: 170 of 205 on 2026-12-20, the 151 [capsules](../overview/glossary-boot-root-record.md#capsule) and the 19 signed Linux userland programs ([`tools/nix/default.nix:28-29`](../../tools/nix/default.nix#L28-L29 "devOnlySlugs")) (`capsules`, [`tools/nix/default.nix:100`](../../tools/nix/default.nix#L100 "capsules")) |
| `linux-userland` and `linux-<program>` | the Linux userland together, and its 17 programs alone; `qwenchat` builds three of the 19 signed binaries, one per x86-64 level (`userland`, [`tools/nix/default.nix:15`](../../tools/nix/default.nix#L15 "userland")) |
| `busybox` | BusyBox built from source (`busybox`, [`tools/nix/default.nix:76`](../../tools/nix/default.nix#L76 "busybox")) |
| `upstream-<tool>` | the 10 crates.io tools packaged as capsules (`upstream`, [`tools/nix/default.nix:156`](../../tools/nix/default.nix#L156 "upstream")) |
| `host-tools` and `host-<tool>` | the 7 host programs the [seal](../overview/glossary-rollback-index.md#seal) and the checks run, such as `capsule-sign` and `nonos-stark-enroll` (`hostTools`, [`tools/nix/default.nix:68`](../../tools/nix/default.nix#L68 "hostTools")) |
| `sbom` | the CycloneDX bill of materials (`sbom`, [`tools/nix/default.nix:68`](../../tools/nix/default.nix#L68 "hostTools")) |
| `lock-files` | every lock the bill of materials reads, one repository-relative path a line; `nonos-verify supply-chain` runs the advisory scan over each (`lockFileList`, [`tools/nix/default.nix:49`](../../tools/nix/default.nix#L49 "lockFileList")) |
| `profiles` | the text `make profiles` prints (`profiles`, [`tools/nix/default.nix:142`](../../tools/nix/default.nix#L142 "profiles")) |
| `toolchain`, `rust-nonos-std`, `nonos-rt` | the pinned Rust, the standard library with the NONOS layer, and the startup object of `std` capsules (`toolchain`, [`tools/nix/default.nix:147-149`](../../tools/nix/default.nix#L147-L149 "toolchain")) |
| `verifier-wasm` | the STARK verifier from the `starks` input, built for the web (`verifier`, [`tools/nix/default.nix:97-112`](../../tools/nix/default.nix#L97-L112 "verifier")) |
| `periodic-cache` | the periodic cache `nonos.shield` embeds (`periodic`, [`tools/nix/default.nix:16-18`](../../tools/nix/default.nix#L16-L18 "periodic")) |

### Apps

| app | runs | used by |
|---|---|---|
| `seal` | `tools/nonos-seal` with the flake tools on `PATH` (`seal`, [`tools/nix/apps.nix:41`](../../tools/nix/apps.nix#L41 "seal")) | `make seal` |
| `qemu` | `tools/nonos-qemu`, with QEMU, swtpm and the firmware (`qemu`, [`tools/nix/apps.nix:43-53`](../../tools/nix/apps.nix#L43-L53 "qemu")) | `make boot` |
| `receipt` | `tools/nonos-receipt` (`receipt`, [`tools/nix/apps.nix:57`](../../tools/nix/apps.nix#L57 "receipt")) | `make build` |
| `check-report` | `tools/nonos-check-report` (`report`, [`tools/nix/apps.nix:19`](../../tools/nix/apps.nix#L19 "report")) | `make check` |

Every app first moves to the root of the git checkout it was started in, and refuses to run outside one (`root`, [`tools/nix/apps.nix:15-16`](../../tools/nix/apps.nix#L15-L16 "root")). [seal.md](seal.md) and [make-targets.md](make-targets.md) describe the seal and the QEMU runner, and [host-tools.md](host-tools.md) the other programs under `tools/` that the apps, the checks and the make targets run.

### Development shell and formatter

`devShells.default` is the shell [toolchain.md](toolchain.md) describes, and `formatter` is `nixfmt` (`formatter`, [`tools/nix/default.nix:184-185`](../../tools/nix/default.nix#L184-L185 "formatter")).

## Parts

- [Checks: what each one does, how to run them, and what stays outside the flake](nix-flake-checks.md)

## What each build sees

A derivation sees only the files it reads. [tools/nix/src.nix](../../tools/nix/src.nix) builds each source from the entry for its crate in `tools/nix/inputs.json`, and leaves every `*.md` file out unless the Rust names it (`crate`, [`tools/nix/src.nix:35-52`](../../tools/nix/src.nix#L35-L52 "crate")). An edit to the documentation rebuilds no artifact; an edit to one capsule rebuilds that capsule, the proofs that mount its files, and the kernel that embeds it. The static and drift checks are the exception: they read the whole tree, documentation included, so any edit runs them again (`root`, [`tools/nix/checks.nix:11-13`](../../tools/nix/checks.nix#L11-L13 "crate")).

A crate with no entry stops the flake from evaluating that build, with a message that names the crate (`crate`, [`tools/nix/src.nix:25`](../../tools/nix/src.nix#L25 "e")). After you add a path dependency, a `#[path]`, an `include_bytes!` or a new crate root, regenerate the table and commit it:

```
python3 tools/nix/inputs.py
python3 tools/nix/inputs.py --check
```

Not tested in this release.

The first line rewrites `tools/nix/inputs.json`; it does so whatever other argument it is given. Only `--check` compares without writing, and the `inputs` check runs exactly that (`main`, [`tools/nix/inputs.py:525-533`](../../tools/nix/inputs.py#L525-L533 "inputs")).

## The binary cache

CI reads and fills a Cachix cache that the repository variable `NONOS_CACHIX` names. Only a push to the repository passes the `CACHIX_AUTH_TOKEN` that writes it, never a pull request, so no pull request can put a store path into the cache others read (`cachix-token`, `.github/workflows/verify.yml:53-58`). The reproducibility workflow builds with the cache turned off; the `use-cache` input of the setup action defaults to `true` and that workflow passes `false` (`.github/actions/nix-setup/action.yml:19-22`).

## See also

- [Toolchain](toolchain.md)
- [Make targets](make-targets.md)
- [Reproducible builds](reproducible-builds.md)
- [CI](ci.md)
- [Host tools](host-tools.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
