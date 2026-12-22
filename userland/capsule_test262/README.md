# capsule_test262

The capsule that ships `test262`, the `run-test262` of QuickJS-ng built from the
release `js` is built from (`userland/nonos_js/test262/build.sh`, v0.15.1)
on the NONOS C library: the runner of the JavaScript conformance suite for
release row O-R6. It is a development tool (`CAPSULE_DEV_ONLY`): a
development seal signs it with the throwaway keys of that image, and no
release image carries it or names its signed artifacts.

## Contract (`Capsule.mk`)

| Field | Value |
|---|---|
| Namespace | `systems.nonos.tool.test262` |
| Service endpoint | port 5220, `tool.test262` |
| Reply endpoint | port 5221, `endpoint.tool.test262.reply` |
| Required capabilities | `0x59`: CoreExec, IPC, Memory, FileSystem |
| Optional capabilities | `0x100`: Debug |
| Ceiling | `0x159` |
| Development seal only | `0x100000000000`: ProcessSpawn |
| Kernel feature | `nonos-capsule-test262`, development images only |

FileSystem is what the suite is read through: the harness and the tests
on the packages drive at `/pkg`. The runner asks for no Network.
ProcessSpawn is for the suite of QuickJS-ng, whose `std.popen` starts
`/bin/sh` and whose `os.exec` starts programs, as `js` may with its own
optional ProcessSpawn; without it a spawn fails with EPERM and
`std.popen` returns null. Only a development seal offers it, and only a
development kernel grants it
([`dev_tools.rs:91`](../../src/userspace/tool_capsules/dev_tools.rs#L91 "tool.test262")).
So on a development image a script the runner is given, from `/pkg` or
from its suite, can start any program that has a signed manifest or a
trailer of this machine, with no more than the capabilities of the runner. The names `tool.test262` and `endpoint.tool.test262.reply`
are reserved (`src/services/registry/system_names.txt`).

## Running it

```
userland/nonos_js/test262/run.sh
```

runs the runner built for Linux over the suite, builds the development
image with the tool, packs the suite into a packages drive signed with
the throwaway keys of that image (`userland/nonos_js/test262/drive.sh`),
boots it with the drive and has the Terminal run
`test262 -c /pkg/test262.conf -d /pkg/test262/test`
(`cd tools && python3 -m nonos_test262 steps`), then compares the serial
log with the Linux log
(`cd tools && python3 -m nonos_test262 compare LINUX_LOG NONOS_LOG`).

## The suite of QuickJS-ng

The runner also carries the suite of QuickJS-ng itself, the one the
release runs with `make test`: `tests.conf` and the files under `tests/`
at the v0.15.1 tag, each held to the sha256 of
`userland/nonos_js/test262/qjs-tests.txt`. It runs with the `qjs:std`,
`qjs:os` and `qjs:bjson` modules `js` gives scripts, so it holds the C
library under them where test262 holds the engine alone. `test262 qjs`
writes it under `/tmp/qjs-suite` and runs it there
([`qjs_suite.c:93`](../nonos_js/test262/qjs_suite.c#L93 "main")),
since `test_std.js` writes files in the current directory; arguments
after `qjs` go to run-test262, an index range or `-v`. Any other command
line is run-test262 unchanged.

`userland/nonos_js/test262/qjs.steps` runs it on a development image
with tools/nonos-drive, no packages drive needed, and
`userland/nonos_js/test262/qjs.expected` is the same run on Linux, all
63 tests passing:

```
cd tools && python3 -m nonos_test262 compare ../userland/nonos_js/test262/qjs.expected SERIAL_LOG
```

The reference is remade with the runner built for this host,
`CC=cc userland/nonos_js/test262/build.sh OUT`, then
`env -i PATH=/usr/bin:/bin QJS_SUITE_ROOT=DIR OUT/bin/run-test262 qjs`.
