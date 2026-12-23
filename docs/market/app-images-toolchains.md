# App images: toolchains

This page covers the language toolchains that ship as app images and how
each is built.

## Toolchains

The language toolchains an agent builds with ship as app images, each in a
box with the home folder, the right to start its own programs and a
terminal, and no network: a build fetches nothing, so pip and npm install
only what is already on the machine. The Node box adds JIT, which V8 needs.
Each is built as on [the build page](app-images-build.md), from `tools`, with b3sum on the PATH:

```
python3 -m nonos_linux_pack image --package gcc --with g++ --with musl-dev \
  --with binutils --with make --mask 'FILES_HOME EXEC TTY' --program /usr/bin/gcc \
  --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package python3 --with py3-pip \
  --mask 'FILES_HOME EXEC TTY' --program /usr/bin/python3.12 --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package nodejs --with npm \
  --mask 'FILES_HOME EXEC TTY JIT' --program /usr/bin/node --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package go --with musl-dev --with binutils \
  --with gcc --mask 'FILES_HOME EXEC TTY' --program /usr/lib/go/bin/go --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package rust --with cargo --with musl-dev \
  --with gcc --mask 'FILES_HOME EXEC TTY' --program /usr/bin/rustc --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package clang17 --with lld --with musl-dev \
  --with binutils --mask 'FILES_HOME EXEC TTY' --program /usr/lib/llvm17/bin/clang++ \
  --out OUT --cache CACHE
```

| Listing | Release | Image | Packages |
|---|---|---|---|
The sizes are the `image_size` of each entry under `nonos-data/market/images/` ([gcc](../../nonos-data/market/images/linux.nonos-image-gcc.json#L11 "image_size")).

| `linux.nonos-image-gcc` | 13.2.1_git20240309-r1 | 38904643 bytes | 18 |
| `linux.nonos-image-python3` | 3.12.13-r0 | 18175691 bytes | 29 |
| `linux.nonos-image-nodejs` | 20.15.1-r0 | 18112733 bytes | 16 |
| `linux.nonos-image-go` | 1.22.10-r0 | 69533175 bytes | 16 |
| `linux.nonos-image-rust` | 1.78.0-r1 | 209924236 bytes | 32 |
| `linux.nonos-image-clang17` | 17.0.6-r1 | 101711877 bytes | 28 |

`go` is larger than one pack, so the image cuts it into three members, the
one carrying `go` first. The Rust and Clang images carry the LLVM library
(`libLLVM-17.so`, 150047768 bytes, three pieces), and the Clang one also
`libclang-cpp.so.17` (82443488 bytes, two pieces), in pieces (see "Files
larger than a pack"), so they are version 2 and only a device that places
pieces installs them; both are inside the 256 MiB a run maps executable ([`userland/capsule_linux/src/linux/program_max.rs:27`](../../userland/capsule_linux/src/linux/program_max.rs#L27 "PROGRAM_MAX")). The Clang
box names `clang++`: `clang-17` is the same bytes, and the device binds the
first path carrying them.
