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
| Kernel feature | `nonos-capsule-test262`, development images only |

FileSystem is what the suite is read through: the harness and the tests
on the packages drive at `/pkg`. The runner asks for no Network and no
ProcessSpawn. The names `tool.test262` and `endpoint.tool.test262.reply`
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
