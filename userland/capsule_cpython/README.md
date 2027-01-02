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
- `0x100000000000` ProcessSpawn, on a development image alone: `subprocess` starting a signed program
  of the store. No second interpreter: the kernel takes a program file of at most 16 MiB from a caller
  ([`src/syscall/microkernel/capsule_load/bounds.rs:27`](../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")),
  the interpreter is larger (see "Installed size"), and `sys.executable` is empty. So `multiprocessing` with spawn,
  pip building an sdist and the tests of the suite that start a child interpreter do not work.
  Only a development seal offers it and only a development kernel grants it
  ([`src/userspace/tool_capsules/dev_tools.rs:113`](../../src/userspace/tool_capsules/dev_tools.rs#L113 "tool.cpython")); there a
  script can start any program that has a signed manifest or a trailer of this machine, with no more
  than the capabilities of cpython. A release image grants none, so there those calls fail with EPERM.

Endpoints: service `service:5212:tool.cpython`, reply `reply:5213:endpoint.tool.cpython.reply`.

## Files in the store

The prefix of the interpreter is `/usr`. The image store carries `/usr/lib/python314.zip`, the standard
library, and the three files getpath looks for under `/usr/lib/python3.14`: `os.py`,
`lib-dynload/README` and `build-details.json` (`mk/40-boot-disk.mk`). The test-suite zip and
`nonos_regrtest.py` are not in the image.

## The test suite against Linux

A development image built with nonos.toml `[store] cpython_tests` carries
`/usr/lib/nonos_regrtest.py`, and the packages drive of `tools/nonos-dev-image --rust-drive` the zip
of the suite at `/pkg/python/python314-tests.zip`, some 8 MB the store has no room for. The runner
unpacks the zip under `/tmp` and runs it a module at a time
(`userland/nonos_cpython/test/regrtest.steps`), one `RESULT <module> <word>` line each. The
same file on Linux, on the same CPython 3.14.11, is the baseline: `NONOS_REGRTEST_ZIP` names
the suite zip and `NONOS_REGRTEST_DIR` a directory of its own for what NONOS keeps under
`/tmp`; it runs `resume` until its `SUMMARY`, as the boot lane does. `cd tools && python3 -m
nonos_libc_compare --suite regrtest LINUX_LOG NONOS_LOG` holds the two module by module: its
first line is the count of the row, and each module that passes on Linux and not on NONOS follows by
name with its NONOS result.

The whole run is 60 rounds of about 8 minutes after setup, in one boot. Where a boot must be
shorter, the run goes in boots of fewer rounds, each from a new disk: `cd tools && python3 -m
nonos_libc_compare.rounds steps --suite regrtest --from N --rounds R` writes the steps of one
boot, whose first round writes `N n 0 0 0 0 0` to `/tmp/regrtest.at`, the place
`nonos_regrtest.py` keeps, and resumes from module N; `python3 -m nonos_libc_compare.rounds next
SERIAL...` reads the boots so far and prints the N of the next boot, or `done`. The serial logs
of all the boots, joined in order, are the NONOS log the comparison reads.


## Installed size

Built here from the pinned sources, the interpreter stripped: the nine
files a release image carries, the interpreter and the eight under `/usr`
that `mk/40-boot-disk.mk` lists, with no link, the longest path
`/usr/lib/python3.14/nopkg/pip/__main__.py`. The pip wheel rides the
packages drive and is not counted.

| Machine | `bin/cpython` | `python314.zip` | All nine files |
|---|---|---|---|
| x86_64 | 19617512 bytes | 7580087 bytes | 27241903 bytes |
| aarch64 | 19388336 bytes | 7580007 bytes | 27012649 bytes |

The interpreter is static, with OpenSSL, sqlite, libffi, xz, bzip2, zstd
and zlib linked in. The wheelhouse on the packages drive holds pip, 1819850 bytes, and setuptools
84.2.1, 876263 bytes, the backend of a pure-Python sdist
(`userland/nonos_cpython/wheels.sh`).
