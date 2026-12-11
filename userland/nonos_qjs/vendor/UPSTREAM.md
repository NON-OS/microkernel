# QuickJS-ng, as vendored

The engine core in this directory is QuickJS-ng at the pinned upstream commit,
with local changes kept as patch files beside the source.

| | |
|---|---|
| Project | QuickJS-ng, https://github.com/quickjs-ng/quickjs |
| Base release | `v0.18.0` |
| Commit | `dce8c0bb3b5ddbfbae05c4cd5c1345b05719c0df` |
| Source archive, sha256 | `19af1ed281ddb72966c30eb6ca6f93cc029bae874f1fb270aa455b24b7764ad8` |
| Licence | MIT, [LICENSE.quickjs-ng](LICENSE.quickjs-ng), the `LICENSE` at the pinned commit |

The archive hash covers the uncompressed Git archive in the checking
command below. The pinned revision descends from the three upstream
corrections cited in NKA-2026-072.

## The files

Copied from the pinned commit with the two adaptations documented below.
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
- `quickjs.c`: line 63595 of the pinned source uses an impersonal comment
  for the registry iteration. The checking command reproduces that wording
  change. It changes no C tokens.

The rest of the directory is NONOS code, not QuickJS-ng: `eval_shim.c`,
`stubs.c`, `dom_bindings.c` and the `dom_*.inc` it includes.

## Checking it

From a clone of QuickJS-ng:

```
pin=dce8c0bb3b5ddbfbae05c4cd5c1345b05719c0df
git archive --format=tar --prefix=quickjs-dce8c0b/ "$pin" | sha256sum
for fix in b15a5f1 9520aeb b3f3934; do
    git merge-base --is-ancestor "$fix" "$pin" || exit 1
done
git checkout --detach "$pin"
patch -p1 < .../vendor/patches/0001-cutils-host-clocks.patch
awk 'NR == 63595 { print "    // entry during iteration."; next } { print }' \
    quickjs.c > quickjs.local.c
mv quickjs.local.c quickjs.c
```

then each file listed above compares equal (`cmp`) to its copy here.

## Moving to another release

Copy the listed files from the new revision. Apply each patch in
`patches/` in order and preserve its behavior if it needs to be refreshed.
Review the local comment line against each new revision and update the
checking command if it moves. Check upstream conformance and API compatibility, then
check the local adaptation with `cargo test --release --features hosted`,
`node tests/prelude/run.mjs` and the browser build.
