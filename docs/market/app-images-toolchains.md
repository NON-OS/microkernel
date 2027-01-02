# App images: toolchains

This page covers the language toolchains that ship as app images and how
each is built.

## Toolchains

The language toolchains an agent builds with ship as app images, each in a
box with the home folder, the right to start its own programs and a
terminal, and no network: a build fetches nothing, so pip and npm install
only what is already on the machine. The Node box names JIT, but the
kernel gives no page both written and run
([`src/process/foreign/peer_protect.rs:45`](../../src/process/foreign/peer_protect.rs#L45 "wx_refused")), which the compiler of V8 asks for,
so every program is started with `--jitless` in `NODE_OPTIONS`
([`exec_jit.rs:31`](../../userland/capsule_linux/src/linux/call/spawn/exec_jit.rs#L31 "told")): node and npm run on the interpreter of V8,
with no WebAssembly.
A program an image carries at a path the NONOS image already holds, such as
the Python image's `/usr/bin/python3` or the gcc image's `/usr/bin/make`, is
kept under `/usr/lib/nonos-box` at the same path, and only a run of that image
links the path to it, so python, pip and make in the image's box are its own
(`userland/capsule_linux/src/linux/guest/links_box.rs`).
The Rust image also ships the source of ripgrep 15.2.0 with every crate its lock names, at
`/usr/src/ripgrep-15.2.0` (`--vendor`, `tools/nonos_linux_pack/image_vendor.py`), each crate held to
its checksum, so `cargo build --offline` builds a real program in the box with no network.
Each is built as on [the build page](app-images-build.md), from `tools`, with b3sum on the PATH,
from Alpine v3.25, the newest stable release, rather than the v3.20 the
catalogue reads (`--release`, [`tools/nonos_linux_pack/image_cli.py:46`](../../tools/nonos_linux_pack/image_cli.py#L46 "--release")):

```
python3 -m nonos_linux_pack image --package gcc --release v3.25 --with g++ --with musl-dev \
  --with binutils --with make --mask 'FILES_HOME EXEC TTY' --program /usr/bin/gcc \
  --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package python3 --release v3.25 --with py3-pip \
  --mask 'FILES_HOME EXEC TTY' --program /usr/bin/python3.14 --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package nodejs --release v3.25 --with npm \
  --mask 'FILES_HOME EXEC TTY JIT' --program /usr/bin/node --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package go --release v3.25 --with musl-dev --with binutils \
  --with gcc --mask 'FILES_HOME EXEC TTY' --program /usr/lib/go/bin/go --go-std --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package rust --release v3.25 --with cargo --with musl-dev \
  --with gcc --with make --mask 'FILES_HOME EXEC TTY' --program /usr/bin/rustc \
  --vendor ripgrep@15.2.0=nix/locks/ripgrep-15.2.0.Cargo.lock --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package clang23 --release v3.25 --with lld23 --with musl-dev \
  --with binutils --with gcc --mask 'FILES_HOME EXEC TTY' --program /usr/lib/llvm23/bin/clang++ \
  --out OUT --cache CACHE
```

The go image also ships, at `/usr/lib/go/nonos-std`, the Go build cache of the
standard library a Go test of the agent links (`--go-std`,
[`tools/nonos_linux_pack/image_go_std.py:105`](../../tools/nonos_linux_pack/image_go_std.py#L105 "lay")):
the go of the image builds it in the tree of its own package, in a user
namespace of its own with no root, and the build is refused when it comes out
under 16 MiB. The agent links it into the strict box and compiles only the
files of its run there; without it a Go test build writes some 62 MiB, and the
`/tmp` of the box holds 16, so each Go goal of the agent ends before any build
and says so. Built with the go 1.27.5 of the host in the same way: 61 871 156
bytes in 1074 files, in 20 s.

The sizes are the `image_size` of each entry under `nonos-data/market/images/` ([gcc](../../nonos-data/market/images/linux.nonos-image-gcc.json#L11 "image_size")).

| Listing | Release | Image | Packages | Typed in the Terminal |
|---|---|---|---|---|
| `linux.nonos-image-gcc` | 15.2.0-r9 | 63696268 bytes | 19 | `cc`, `gcc`, `make` |
| `linux.nonos-image-python3` | 3.14.11-r0 | 17148619 bytes | 22 | `python`, `python3` |
| `linux.nonos-image-nodejs` | 26.15.1-r0 | 24489477 bytes | 22 | `node`, `npm`, `npx` |
| `linux.nonos-image-go` | 1.27.5-r0 | 81275177 bytes | 17 | `go` |
| `linux.nonos-image-rust` | 1.100.1-r0 | 162822774 bytes | 36 | `cargo`, `rustc` |
| `linux.nonos-image-clang23` | 23.1.6-r0 | 126107062 bytes | 29 | `clang` |

`gcc` and `go` are larger than one pack, so the image cuts each into
members, the one carrying the program first. The Rust and Clang images
carry the LLVM library (`libLLVM.so.23.1`, 189149184 bytes, three pieces);
the Rust one also `librustc_driver` (74860464 bytes) and the `libcore`
metadata (68616750 bytes), the Clang one `libclang-cpp.so.23.1` (99958952
bytes), each in two pieces (see "Files larger than a pack"), so they are
version 2 and only a device that places pieces installs them. Each library
is inside the 256 MiB a run maps executable ([`userland/capsule_linux/src/linux/program_max.rs:27`](../../userland/capsule_linux/src/linux/program_max.rs#L27 "PROGRAM_MAX")). Clang links
with gcc's runtime (`libgcc_s`) as Alpine's own clang does,
so the image takes gcc. The Clang box names `clang++`: `clang-23` is the
same bytes, and the device binds the first path carrying them.

To try an image on a Linux host before it is listed, `python3 -m
nonos_linux_pack unpack IMAGE DIR` lays it out as a tree, each member held
to its digest and each file in pieces put back whole ([image_unpack.py](../../tools/nonos_linux_pack/image_unpack.py#L59 "def unpack")), for a
`chroot DIR` with `/proc` and `/dev` mounted in it.
