# Building NONOS: inputs, cache and failures

This page covers what a build can see, the cache and the bill of materials,
where each piece lives, and what to do when something fails.

## What a build sees

The source of a derivation is only what it reads, so an edit reaches a build only
through a file that build reads, and everything else keeps its store path and
is never rebuilt. `tools/nix/src.nix` makes each source from
`tools/nix/inputs.json`, which `tools/nix/inputs.py` writes:

| build | what it sees |
|---|---|
| a capsule, `nonos-rt`, a crates.io tool | its crate, every crate its path dependencies reach (libc among them), the files a `#[path]`, `include_bytes!`, `include_str!` or other path literal in that Rust names, the `.cargo` directories above them, and the target JSON |
| the kernel | its manifest, `build.rs`, `src/`, the crates it depends on by path, the files they name (the trust set, the linker scripts, the PQClean sources), its target JSON and the scripts its build runs |
| the loader, each host tool | its crate, the crates it reaches and the files they name; the loader also gets the kernel keys the seal commits |
| a proof check | its crate, the crates it reaches and the sources it mounts by `#[path]`, followed through the modules those declare |
| the Linux userland | one program recipe and the files it names (`userlandScripts`) |
| the static and drift checks, `nonos-verify` | the whole tree but media, as a reviewer reads it |

No build sees a `*.md` file unless its Rust names that file. A file the build
script is handed for a marker in the source (`MARKERS` in `inputs.py`: the
market index, the model catalogue, the trust set `COMMIT`) reaches only the
capsules that carry the marker, so a seal rebuilds only those.

So a docs edit rebuilds no capsule, no Linux program, no host tool and no
proof; an edit to one capsule rebuilds that capsule, the proofs that mount
its files, and the kernel and images that embed it. The kernel and the loader
carry the time of the commit (`SOURCE_DATE_EPOCH`) and the kernel its short rev,
so they and the images are rebuilt for every commit whatever it changes.

After adding a path dependency, a `#[path]`, an `include_*!` or a new crate
root, run `python3 tools/nix/inputs.py` and commit `inputs.json`; the
`inputs` check fails until it matches the tree. A build that misses a file it
reads fails to compile, naming the file.

## Cache and bill of materials

CI pushes every build to the Cachix cache the repository variable
`NONOS_CACHIX` names (with the `CACHIX_AUTH_TOKEN` secret); `cachix use
<name>` reads it on any machine. Reproducibility runs never read it.

`nix build.#sbom` is the CycloneDX bill of materials: every crate from every
lock, every C source, every toolchain and the flake inputs, each by version
and hash. It is the same file on every machine, and `ci-supply-chain` keeps
it with its reports.

## Where things are

| | |
|---|---|
| `flake.nix`, `flake.lock` | the inputs and the outputs |
| `nonos.toml` | the configuration |
| `tools/nix/` | how each artifact is built, one file per job |
| `tools/nix/capsules.json`, `store.json` | what make Capsule.mk files declare, printed by `mk/60-nix.mk`; `python3 tools/nix/catalogues.py` regenerates them and `nix flake check` fails when they are stale |
| `tools/nix/inputs.json` | what each cargo build reads, written by `python3 tools/nix/inputs.py` (What a build sees) |
| `tools/nix/sources.txt`, `git-sources.json`, `dart-sources.json`, `dotnet-sources.json` | the C sources, the git dependencies, the Dart VM sources and the .NET NativeAOT packages, by hash |
| `tools/nonos_seal/`, `tools/nonos_qemu/` | the seal and the QEMU launcher |
| `.devcontainer/` | the container path |
| | what a machine that boots must still confirm |

## When something fails

- **A lock names another STARKs commit.** `tools/nonos-starks-sync` in
 `nix develop`, then commit the locks. A crate whose code does not build
 against STARKs main stays on its old commit, fails to build and says so, and
 `starks-pin` names it until it is ported.
- **Another git dependency changed.** `tools/nonos-nix-pin` fills its tree
 hash into `tools/nix/git-sources.json`.
- **A capsule declaration changed.** `python3 tools/nix/catalogues.py`, then
 commit the two JSON files.
- **A Cargo.lock changed.** Nothing to do: the lock is the pin.
- **A boot says store status 9 or 14, or a file is missing from the store.**
 `tools/nonos-store-check nonos.img` (or the device of the stick) reads the
 store as vfs does and names each entry it would refuse, and why.
- **The `inputs` check fails, or a build cannot find a file the tree has.**
 A path dependency, `#[path]` or `include_*!` was added: `python3
 tools/nix/inputs.py`, then commit `tools/nix/inputs.json`.
