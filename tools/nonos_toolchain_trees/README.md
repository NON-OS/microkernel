# nonos_toolchain_trees

Lays out the tree of each toolchain an image ships in its `NONOS-TOOLS`
region ([ADR 0024](../../adr/0024-toolchains-in-a-verified-region.md)),
built from what the recipe of that toolchain makes, so that
[`nonos_toolchain`](../nonos_toolchain/README.md) packs a tree it is known
to hold. Run it from `tools/`:

```sh
python3 -m nonos_toolchain_trees lay NAME SRC OUT
python3 -m nonos_toolchain_trees check NAME TREE
```

Both print `tree NAME files N bytes B longest L`, where L is the longest
path as vfs serves it, or else name the first fault. A tree is refused
when it holds:

- a link, a device or a name that is not printable ASCII;
- a path longer than 255 bytes where it is served,
  `/toolchains/<name>/<path>` ([`rules.py`](rules.py));
- or when it lacks a file its toolchain needs.

`lay` writes only into a new directory, so a file left by an earlier run
never ships.

| NAME | SRC, from its recipe | The tree | What a start must give |
|---|---|---|---|
| `llvm` | `OUT/llvm` of `userland/nonos_llvm/build.sh` (`carry.sh`) | `bin/clang`, `bin/ld.lld`, `bin/x86_64-nonos-user.cfg`, `lib/clang/21`, the sysroot `nonos/x86_64/usr` ([`llvm.py`](llvm.py)) | the config, resource and linker paths, below |
| `python` | `OUT` of `userland/nonos_cpython/build.sh`, or `nix build .#upstream-cpython` | `bin/cpython`; the standard library as files under `lib/python3.14`, bytecode in `__pycache__` ([`python.py`](python.py)) | `PYTHONHOME=/toolchains/python` |
| `go` | `DEST/nonos_amd64/go` of `userland/nonos_go/build-tools.sh` | the GOROOT: `bin/go.elf`, `pkg/tool/nonos_amd64/{compile,asm,link}.elf`, `src` ([`go.py`](go.py)) | `GOROOT=/toolchains/go`, and `HOME` for the cache |
| `rust` | `target/nonos_rustc/rust` of `userland/nonos_rustc/build.sh` (`carry.sh`) | the sysroot `lib/rustlib`, with no program yet ([`rust.py`](rust.py)) | `--sysroot=/toolchains/rust` |

The last column says what a started program needs because it cannot find
its own bundle path. The start route hands a program the arguments and
environment its starter gives, `HOME` alone by default
([start bounds](../../adr/0024-toolchains-in-a-verified-region-start-bounds.md#the-environment)).
The own path of a program names its store capsule, not the bundle
([start table](../../adr/0024-toolchains-in-a-verified-region-start-table.md#the-rule-of-the-rooted-gate)).
So both programs that look for files beside their own executable are
given the place explicitly:

- clang reads its config, resource headers and linker from that directory.
  Its start passes
  `--config=/toolchains/llvm/bin/x86_64-nonos-user.cfg`,
  `-resource-dir=/toolchains/llvm/lib/clang/21` and
  `--ld-path=/toolchains/llvm/bin/ld.lld`. The config already names the
  sysroot relative to itself, as `<CFGDIR>`.
- The getpath of CPython takes its prefix from that directory, so its start
  passes `PYTHONHOME`.

## An image with the four bundles

Run from the checkout. The seal packs each tree again and stops unless the
records match the records file the kernel bakes. A development image builds
in a copy that takes uncommitted files too
([`tree.py:27`](../nonos_dev_image/tree.py#L27 "tracked")), so the records
file is written in the checkout and is not committed:

```sh
nix build .#go-nonos --out-link target/go-nonos
mkdir -p target/nonos_go && ln -sfn ../go-nonos target/nonos_go/go
userland/nonos_go/build-tools.sh target/nonos_go target/nonos_go/tools
nix build .#upstream-cpython --out-link target/nonos_cpython
userland/nonos_musl/build.sh && userland/nonos_libcxx/build.sh && userland/nonos_llvm/build.sh
userland/nonos_rustc/build.sh
lay() { (cd tools && python3 -m nonos_toolchain_trees lay "$1" "../$2" "../target/trees/$1"); }
lay go target/nonos_go/tools/nonos_amd64/go
lay python target/nonos_cpython
lay llvm target/nonos_llvm/llvm
lay rust target/nonos_rustc/rust
tc() { cargo run -q --release --locked --manifest-path tools/nonos_toolchain/Cargo.toml -- "$@"; }
mkdir -p target/toolchains
for n in go llvm python rust; do tc pack $n target/trees/$n target/toolchains/$n.tc "$(tc budget $n)"; done
tc records nonos-data/toolchains/records.bin target/toolchains/{go,llvm,python,rust}.tc
tools/nonos-dev-image --profile qemu --toolchain go=target/trees/go \
  --toolchain llvm=target/trees/llvm --toolchain python=target/trees/python \
  --toolchain rust=target/trees/rust
tc check target/dev/tree/target/release/qemu-dev/nonos.img nonos-data/toolchains/records.bin
make dev-boot
```

`check` prints `served NAME start S chunks C entries E` for each bundle.
Booted, the Terminal shows each bundle as files: `ls /toolchains`,
`ls -l /toolchains/go/bin`, `cat /toolchains/go/VERSION`.

## What stands between that image and Done

Done, as the [plan](../../adr/0024-toolchains-in-a-verified-region-plan.md#done)
defines it, is a booted release image where `cargo build` builds ripgrep and
the result runs, and where `cc hello.c`, `python3 -c` and `go build` each
work. Each run is recorded with the commit, the image sha256, the command,
KVM or TCG, and the sha256 of the serial log. Everything below is on the
trust path or for the owner to decide, and is designed but not built:

- **No program in a bundle starts.**
  - The Terminal finds a program by name and never looks in `/toolchains`.
  - T7 signs each bundle program as a capsule, and T8 adds
    `MkToolchainStart`, which starts a program named by a row of the release
    table ([start](../../adr/0024-toolchains-in-a-verified-region-start.md)).
  - The rows Done needs:

    | Program | Bundle | Image | Starts |
    |---|---|---|---|
    | `cc` | llvm | `bin/clang` | `ld.lld` |
    | `python3` | python | `bin/cpython` | nothing |
    | `go` | go | `bin/go.elf` | `compile`, `asm`, `link` |
    | `cargo` | rust | not carried | `rustc` |

  - Each child is a chain start of a program in the same bundle
    ([chain](../../adr/0024-toolchains-in-a-verified-region-start-chain.md)).
- **Some programs are over the old load bound.** `compile.elf` is
  26 542 372 bytes, over the 16 MiB of `MkCapsuleLoad`. clang is estimated
  past that bound too ([ADR 0006](../../adr/0006-clang-lld-image-bound.md)).
  The table route reads up to 256 MiB from the bundle, so the start route is
  the only way they can start.
- **The rust tree carries no program.** rustc, cargo and rust-lld run only as
  libraries inside rustc-test, so the rust bundle needs them carried before
  `cargo build`.
- **Running what was built.** A program that `cc`, `go build` or `cargo` writes
  is a local build, and a release refuses the local form. Its consent is a
  later record.
- **The owner decides the release.** The release seal, the keys, the records
  committed with the trees, and the capsule root slots for about ten
  programs all belong to the owner.
