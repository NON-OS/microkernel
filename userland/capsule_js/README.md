# capsule_js

The capsule that ships `js`, the standalone JavaScript runtime: QuickJS-ng
`qjs` with its `qjs:std` and `qjs:os` modules on the NONOS C library. The
program is built by `userland/nonos_js/build.sh` and taken prebuilt
(`CAPSULE_PREBUILT_BIN`); what it runs and how each module maps onto NONOS
is documented in [`userland/nonos_js/README.md`](../nonos_js/README.md).
This directory holds the contract of only the capsule.

## Contract (`Capsule.mk`)

| Field | Value |
|---|---|
| Namespace | `systems.nonos.tool.js` |
| Service endpoint | port 5216, `tool.js` |
| Reply endpoint | port 5217, `endpoint.tool.js.reply` |
| Required capabilities | `0x59`: CoreExec, IPC, Memory, FileSystem |
| Optional capabilities | `0x100000000100`: Debug, ProcessSpawn |
| Ceiling | `0x100000000159` |

FileSystem is for scripts and modules read and written through vfs_pool.
ProcessSpawn is asked only for `os.exec`, which starts a program over
MkProcSpawn; without it `exec` is refused, and a program it starts still
needs a signed manifest or a LocalSign vouch, as every spawn does. The
names `tool.js` and `endpoint.tool.js.reply` are reserved
(`src/services/registry/system_names.txt`), so no other capsule registers
them.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_js/build.sh target/nonos_js            # or target/nonos_js-aarch64 aarch64
```

builds `target/nonos_js/bin/js` from the pinned QuickJS-ng release; an
image build packages it with this manifest through `nonos-mk/capsule.mk`.
