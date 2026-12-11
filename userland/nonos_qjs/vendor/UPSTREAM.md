# QuickJS-ng, as vendored

The engine core in this directory is QuickJS-ng at a release tag, byte for
byte, with the local changes kept as patch files beside it.

| | |
|---|---|
| Project | QuickJS-ng, https://github.com/quickjs-ng/quickjs |
| Release tag | `v0.18.0` (2026-11-01) |
| Commit | `d7215b0ad3fc2c562e8317fd9bca058fd4863804` |
| Source archive, sha256 | `1ad9dca6c02c6867ab7b2dc5d4dc3c14c9044283d6bd76bd7bc5a60c3a6a54c2` |
| Licence | MIT, [LICENSE.quickjs-ng](LICENSE.quickjs-ng), the `LICENSE` of the tag |

The archive hash is of the tar `git archive --format=tar
--prefix=quickjs-0.18.0/ v0.18.0` writes, not of a compressed download: git
writes that tar the same from any clone of the tag, so anyone can recompute
it, where a compressed archive can differ with the compressor.

## The files

Taken from the tag, each named below; all but `cutils.h` unchanged.
`nonos-ci/check-apostrophe-s.py` reads this block and leaves these files
as upstream wrote them:

```upstream-files
quickjs.c
quickjs.h
quickjs-atom.h
quickjs-opcode.h
quickjs-c-atomics.h
libregexp.c
libregexp.h
libregexp-opcode.h
libunicode.c
libunicode.h
libunicode-table.h
dtoa.c
dtoa.h
cutils.h
list.h
builtin-array-fromasync.h
builtin-iterator-zip.h
builtin-iterator-zip-keyed.h
```

Patched after it is taken:

- `cutils.h`, with [patches/0001-cutils-host-clocks.patch](patches/0001-cutils-host-clocks.patch):
  under `NJS_HOST_CLOCKS` the portable time functions read the clocks the
  browser lends the engine (`njs_wall_us`, `njs_mono_ns`, set by
  `njs_set_clocks` in `eval_shim.c`), since the bare target has no libc
  clock. `build.rs` defines `NJS_HOST_CLOCKS` for every build.

The rest of the directory is NONOS code, not QuickJS-ng: `eval_shim.c`,
`stubs.c`, `dom_bindings.c` and the `dom_*.inc` it includes.

## Checking it

From a clone of QuickJS-ng:

```
git archive --format=tar --prefix=quickjs-0.18.0/ v0.18.0 | sha256sum
git checkout v0.18.0
patch -p1 < .../vendor/patches/0001-cutils-host-clocks.patch
```

then each file listed above compares equal (`cmp`) to its copy here.

## Moving to another release

Copy the files listed above from the new tag, apply each patch in
`patches/` in order (a patch that no longer applies is remade against the
new tag, its change kept), update the table, and run the upstream suite
(`make test`, `make api-test`) on the host with the patches applied, then
this crate (`cargo test --release --features hosted`, `node
tests/prelude/run.mjs`) and the browser build.
