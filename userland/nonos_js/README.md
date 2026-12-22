# nonos_js: the standalone JavaScript runtime

`js` is QuickJS-ng `qjs` with its `qjs:std` and `qjs:os` modules, built
against the NONOS C library (`userland/nonos_musl`) as one static program
for x86_64 or aarch64. It runs a script or a module (`js app.js`), evaluates
an expression (`js -e '...'`), or starts the REPL. The engine is the
release the browser embeds as a library (`userland/nonos_qjs`, QuickJS-ng
0.15.1); this is the command a terminal or an agent runs JavaScript with.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl            # or target/nonos_musl-aarch64 aarch64
userland/nonos_js/build.sh target/nonos_js                 # or target/nonos_js-aarch64 aarch64
```

`build.sh` fetches the release amalgam and the tag `qjs.c`, `gen/repl.c`,
`gen/standalone.c` and `cutils.h`, each held to the sha256 it pins (`QJS_DIR`
names a directory that already holds them), applies `patches/`, and links
`$OUT/bin/js`: a static PIE whose only relocations are relative.

Before it strips the program, `build.sh` holds `$OUT/js.full`, the program
with its symbols, to `tools/nonos-native-check program`: a static PIE for
the machine, no loader, only `R_X86_64_RELATIVE` or `R_AARCH64_RELATIVE`
relocations, and every trap into the kernel (`syscall` on x86_64, `svc` on
aarch64, read with `llvm-objdump`) in a function of the NONOS C library. A
program that fails it is not built. `test/check-native.sh [out [arch]]`
checks the same again, that `bin/js` is `js.full` stripped, the test262
runner built for that machine, and that a C file which traps by itself is
refused. Nothing is run, so it is the same check for both machines; the
build machine runs no aarch64 program.

## What maps, and onto what

| Module | On NONOS |
|---|---|
| `qjs:std`: files, `loadFile`, `writeFile`, `getenv`, `evalScript`, `strerror` | the C library files over vfs_pool, its environment |
| `qjs:os`: `open`, `read`, `write`, `readdir`, `stat`, `utimes`, `rename`, `remove`, `mkdir`, `getcwd`, `chdir`, `now`, `sleepAsync`, `setTimeout`, `setInterval` | the same calls of the C library, with file times set through the SETTIMES of the vfs_pool |
| `qjs:os` `exec` | `posix_spawn` over MkProcSpawn (`patches/os-exec-spawn.patch`): stdin, stdout, stderr, cwd and env as asked; `block` waits for it. A program needs a signed manifest, or a LocalSign vouch, to start, as any spawn does |
| `qjs:os` `exec` with `uid`, `gid` or `groups` | refused with a TypeError: NONOS has no users or groups |
| `qjs:os` `signal`, `kill` | those of the C library: no signal reaches a native process, so a handler is recorded and never runs |
| `qjs:os` `Worker` | threads over MkThreadSpawn, as pthreads are |

## Signing: what the release signer does

`userland/capsule_js/Capsule.mk` declares `js` as `userland/capsule_cpython`
declares CPython: handle `js`, namespace `systems.nonos.tool.js`, endpoints
5216 and 5217, required capabilities 0x59, optional `Debug` and `UserFiles`.
`make -f Makefile -f userland/capsule_js/Capsule.mk
NONOS_USER_TARGET=<arch>-nonos-user userland/capsule_js/target/<arch>-nonos-user/release/js`
builds it for x86_64 and aarch64 today. It is not included from
`mk/20-build.mk` yet, because an included capsule must ship a committed
cert, manifest and trailer, and those are signed under publisher keys only
the release signer holds. The steps of the release signer are:

| Slug | Publisher keys | Committed artifacts |
|---|---|---|
| `js` | `nonos-data/trust/keys/js_publisher_{ed25519,mldsa65}.pub`, seeds in `.keys/` | `nonos-data/trust/capsules/js.{nonos_id_cert,manifest,zk_trailer}.bin` |

1. Generate the hybrid publisher pair for `js` and admit it in the trust
   policy: `make nonos-mk-trust-policy`.
2. Add `include userland/capsule_js/Capsule.mk` to `mk/20-build.mk` beside
   `capsule_cpython`, and `tool.js` with `endpoint.tool.js.reply` to
   `src/services/registry/system_names.txt`, the generated block of
   `src/userspace/tool_capsules/apps.rs` (5216, 5217, caps 0x1000_0000_0159) and
   `baked_apps.rs`; regenerate `tools/nix/capsules.json` with
   `python3 tools/nix/catalogues.py`.
3. `make nonos-mk-js-sign`, then `make nonos-mk-host-trust-test`, and commit
   the three artifacts with `MANIFEST.sha256` regenerated.

## Not yet in the image

Until the release signer steps above are done, `js` is built here and carried as
any locally built program is: it starts under a LocalSign vouch.

## test262

`test262/build.sh OUT [arch]` builds the test262 runner of QuickJS-ng, `run-test262` from the same
v0.15.1 release, against the NONOS C library (`CC` gives the host for the Linux baseline), and
lays out the test262 commit that release pins as a packages drive tree in `OUT/drive`: 53463
test files, 234 MB, more than the store carries. Every download is held to its sha256, and the
test262 tree, fetched by git at the pinned commit, to one digest over its files
(`tools/nonos_test262`, `tree.py`). The drive `test262.conf` is the release without its list
of known errors, so every failure is printed by name. On NONOS, `run-test262 -c
/pkg/test262.conf -d /pkg/test262/test`; on Linux the same over `OUT/drive`; `cd tools &&
python3 -m nonos_test262 compare LINUX_LOG NONOS_LOG` gives the pass counts against Linux and
each test that fails on NONOS and not on Linux. On the host, Annex B passes 1052 of 1059.
`test262/run.sh` does all of it on a development image: the runner as the dev-only tool
`test262` (`userland/capsule_test262`), the tree on a packages drive signed with the throwaway
keys of that image (`test262/drive.sh`), typed into the Terminal by the steps
`python3 -m nonos_test262 steps` prints. The runner carries one patch
(`test262/patches/include-mark.patch`): without it a config read from
another directory, as `/pkg/test262.conf` is, loses its `!` entries and
excludes 53 tests of `staging/explicit-resource-management` that the
Linux run keeps; `test262/check-exclude.sh OUT` holds it on the host.

The runner carries the suite of QuickJS-ng itself as well, the one its
`make test` runs with the std and os modules loaded: `test262 qjs`, with
its steps and Linux reference beside it
([capsule_test262](../capsule_test262/README.md)).

## Installed size

Built here from the pinned release, stripped, each tree one file and no
link, its longest path `bin/js`:

| Machine | `bin/js` | `test262`, the development runner with the suite of QuickJS-ng |
|---|---|---|
| x86_64 | 1498904 bytes | 1798432 bytes |
| aarch64 | 1502480 bytes | 1881728 bytes |

Both are static, so no library is shared between them; the runner is for
development images only.
