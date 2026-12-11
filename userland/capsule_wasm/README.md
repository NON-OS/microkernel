# capsule_wasm

The capsule that ships `wasm`, the WebAssembly runtime: wasm3 0.5.0
interpreter with the WASI preview 1 of this tree, on the NONOS C library.
The program is built by `userland/nonos_wasm/build.sh` from sources held
to `userland/nonos_wasm/sources.sha256` and taken prebuilt
(`CAPSULE_PREBUILT_BIN`); what a module can reach, call by call, is
documented in [`userland/nonos_wasm/README.md`](../nonos_wasm/README.md).
This directory holds the contract of only the capsule.

## Contract (`Capsule.mk`)

| Field | Value |
|---|---|
| Namespace | `systems.nonos.tool.wasm` |
| Service endpoint | port 5218, `tool.wasm` |
| Reply endpoint | port 5219, `endpoint.tool.wasm.reply` |
| Required capabilities | `0x59`: CoreExec, IPC, Memory, FileSystem |
| Optional capabilities | `0x100`: Debug |
| Ceiling | `0x159` |

FileSystem is what `--dir` preopens are served from; a module reaches no
path outside a directory it was handed, and no right its descriptor was
not given (`userland/nonos_wasm/wasi/path.c`, `wasi/table.c`). The
runtime asks for no ProcessSpawn and no Network: a module cannot start a
program, and its sockets are only those a preopened descriptor names. The
names `tool.wasm` and `endpoint.tool.wasm.reply` are reserved
(`src/services/registry/system_names.txt`).

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_wasm/build.sh target/nonos_wasm        # or target/nonos_wasm-aarch64 aarch64
```

builds `target/nonos_wasm/bin/wasm`; an image build packages it with this
manifest through `nonos-mk/capsule.mk`. `userland/nonos_wasm/test.sh` runs the
WASI conformance modules in `userland/nonos_wasm/test`.
