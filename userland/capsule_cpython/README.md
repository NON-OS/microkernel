# capsule_cpython

CPython 3.14 built against the NONOS C library (`userland/nonos_musl`) as one static program, every
extension module linked in, since NONOS has no dynamic loader. This directory holds only the capsule
declaration; the build is `userland/nonos_cpython/build.sh`, and in the image the Nix derivation
`upstream.cpython` in `tools/nix/capsules.nix` runs it with the pinned, checksummed sources.

## Role

A tool capsule the Terminal runs as `cpython` and the desktop lists among its tool apps. The kernel
embeds it from `userland/apps.list` like the other tools.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x5D`, `CAPSULE_OPTIONAL_CAPS := 0x100`, `CAPSULE_CAPS_CEILING := 0x15D`,
the same as libc-test, which runs on the same C library:

- `0x01` CoreExec, `0x10` Memory: run, and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the standard library and the files a script uses.
- `0x04` Network: sockets, over net.sockets.
- `0x100` Debug, optional: output on the serial console too.

Endpoints: service `service:5212:tool.cpython`, reply `reply:5213:endpoint.tool.cpython.reply`.

## Files in the store

The prefix of the interpreter is `/usr`. The image store carries `/usr/lib/python314.zip`, the standard
library, and the three files getpath looks for under `/usr/lib/python3.14`: `os.py`,
`lib-dynload/README` and `build-details.json` (`mk/40-run.mk`). The test-suite zip and
`nonos_regrtest.py` are not in the image.
