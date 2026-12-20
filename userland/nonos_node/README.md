# nonos_node: Node.js for NONOS

Node.js 26.15.0, the current LTS release, ported natively to NONOS: on the
NONOS C library (`userland/nonos_musl`) and C++ runtime
(`userland/nonos_libcxx`), never under the Linux personality. This page is
for someone building or changing the port. It states what is built, what
was measured on the build machine, and what each remaining part needs.

What is built: libuv, the event loop and system layer of Node.js, as a
static library for x86_64 and aarch64, and its upstream test runner as a
NONOS static PIE. For node itself this directory holds the build
(`build-node.sh`: V8 jitless, one static PIE on the NONOS C library and
that libuv), its checks and a test subset; no node has been built from it
yet. No part of the port has run on a booted NONOS.

## Sources

`tools/nonos_node/pins.py` pins two tarballs by sha256:

- `node-v26.15.0.tar.xz` from nodejs.org, with the sha256 that
  `nodejs.org/dist/v26.15.0/SHASUMS256.txt` gives. It carries `deps/uv`
  (libuv 1.52.1), `deps/v8` (V8 14.6, build 202, patch 34) and every other dependency.
- `libuv-v1.52.1.tar.gz` from dist.libuv.org, for the `test` directory,
  which the Node.js tarball leaves out. Its `include` directory is byte for
  byte the one in `deps/uv`; under `src`, Node.js carries changes to
  `unix/fs.c`, `uv-common.c` and two Windows files. The library is built
  from `deps/uv`, the copy node links.

`python3 -m nonos_node node|libuv [out] [--part DIR]` (run in `tools/`)
fetches a tarball into `target/src-cache`, refuses it unless its sha256 is
the pinned one, and unpacks all of it or only the parts named. A member that
is a link, or that leaves the tree, stops the unpack.

## Parts

- [libuv: the build, the system calls and the event loop](docs/libuv.md)
- [Tests, and C library calls still missing](docs/tests.md)
- [Building node, with no JIT and no fault handler](docs/building.md)
- [Checking node, the test subset and what is not built](docs/checking.md)
