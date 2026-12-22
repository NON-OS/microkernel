# nonos_wasm: the WebAssembly runtime

`wasm` runs WebAssembly modules on NONOS: the interpreter of wasm3 0.5.0 and
command-line program, with this tree WASI preview 1 (`wasi/`) in
place of those of wasm3, against the NONOS C library (`userland/nonos_musl`), as
one static program for x86_64 and aarch64.

```
wasm [--dir HOST[::GUEST]]... [--env NAME=VALUE]... module.wasm [args...]
```

## What a module reaches

Nothing it is not handed. Its descriptors are the three standard streams
and the directories `--dir` preopens (as GUEST, or under their own name);
its environment is only what `--env` gives, never those of the runner. Every path
it names is resolved below the directory descriptor it names
(`wasi/path.c`): a component at a time, `..` stepping back only as far as
that directory, and a symbolic link read and its target walked in its place
by the same rules, so neither reaches past it; an absolute path or link
target is `ENOTCAPABLE`. Every call is held to the rights its descriptor
was given (`wasi/table.c`), a file opened below a directory gets no more
than that directory may hand on, and rights only ever narrow.

## WASI preview 1

| Calls | In |
|---|---|
| `fd_read`, `fd_write`, `fd_pread`, `fd_pwrite`, `fd_seek`, `fd_tell` | `wasi/fd_io.c` |
| `fd_close`, `fd_sync`, `fd_datasync`, `fd_advise`, `fd_allocate`, `fd_fdstat_get`, `fd_fdstat_set_flags`, `fd_fdstat_set_rights` | `wasi/fd_meta.c` |
| `fd_filestat_get`, `fd_filestat_set_size`, `fd_filestat_set_times`, `fd_prestat_get`, `fd_prestat_dir_name`, `fd_renumber` | `wasi/fd_stat.c` |
| `path_open` | `wasi/open.c` |
| `fd_readdir`, `path_create_directory`, `path_remove_directory`, `path_unlink_file`, `path_rename` | `wasi/dir.c` |
| `path_filestat_get`, `path_filestat_set_times`, `path_link`, `path_symlink`, `path_readlink` | `wasi/links.c` |
| `args_*`, `environ_*`, `clock_*`, `random_get`, `sched_yield`, `proc_exit`, `proc_raise` | `wasi/proc.c` |
| `poll_oneoff`, `sock_shutdown` | `wasi/poll.c` |
| `sock_recv`, `sock_send`, `sock_accept` | `wasi/sock.c` |

Only `wasi_snapshot_preview1` is linked. The 2019 `wasi_unstable` lays
several structures out otherwise, so a module importing it is refused when
it is loaded rather than handed calls that would misread its memory. What
the store does not model (links, for one) is the answer of the store, carried
back as the errno of WASI.

## Changes to wasm3

- `patches/index-leb.patch`: the table index of `call_indirect` and the
  memory index of `memory.size`, `memory.grow`, `memory.copy` and
  `memory.fill` are read as the LEB they are, and held to zero. Toolchains
  with reference types write them padded to five bytes, which wasm3 0.5.0
  refused as an overflow, so no current Rust or Clang module loaded.
- `patches/main-dir-env.patch`: `--dir` gives the module a directory (wasm3
  parsed it and dropped it), `--env` an environment variable, and either
  given badly ends the run with status 1.
- `patches/empty-elem.patch`: a module whose first element segment is empty
  loads; wasm3 0.5.0 refused it as `memory allocation failed`, as it did
  five modules of the spec suite, on Linux too.

## Building and testing

```
userland/nonos_musl/build.sh target/nonos_musl            # or target/nonos_musl-aarch64 aarch64
userland/nonos_wasm/build.sh target/nonos_wasm             # or target/nonos_wasm-aarch64 aarch64
userland/nonos_wasm/test.sh                                # needs rustup wasm32-wasip1
```

`build.sh` fetches the 31 files `sources.sha256` names from the v0.5.0 tag,
each held to its sum (`WASM3_DIR` names a directory already holding them).
Built for NONOS, `$OUT/wasm.full`, the program with its symbols, is held to
`tools/nonos-native-check program` before it is stripped into
`$OUT/bin/wasm`: a static PIE for the machine, no loader, only
`R_X86_64_RELATIVE` or `R_AARCH64_RELATIVE` relocations, and every trap
into the kernel (`syscall` on x86_64, `svc` on aarch64, read with
`llvm-objdump`) in a function of the NONOS C library. `check-native.sh [out
[arch]]` checks the same again, that `bin/wasm` is `wasm.full` stripped, and
that a C file which traps by itself is refused; it runs nothing, so it is
the same check for both machines, and the build machine runs no aarch64
program. Installed, `bin/wasm` is the whole runtime: 345 096 bytes for
x86_64 and 443 544 for aarch64, stripped, built with clang 18.
`test.sh` builds the same program for this host (`NONOS_CC=cc`) and runs
two WASI programs rustc builds: `test/wasi_check.rs`, thirteen checks of
the layer and of every way out of the preopened directory, and
`test/exit_code.rs`, that the exit code of a module is that of the run. The run of the device is the gate of the booted image.

## The core spec tests

`spec/run.sh WASM OUT` runs the WebAssembly core spec tests as wasm3 runs
them: wasm3 v0.5.0 `test/run-spec-test.py` over the wasm-core-testsuite
tag `opam-1.1.1`, talking to `WASM --repl`. The driver and its helper are
held to their sha256 (each also the v0.5.0 tag git blob), and the suite,
fetched by git at its commit, to one digest over `core/`
(`tools/nonos_test262 digest --part core`); `WASM_SPEC_FETCH_ONLY=1` lays it
all out and runs nothing. `OUT/run/test/spec-test.log` holds one line per
assertion, and `cd tools && python3 -m nonos_wasm_spec compare LINUX_LOG
NONOS_LOG` holds the host build run and the booted one together by the
the source line of the assertion. On NONOS no Python starts programs, so the booted
run uses the same driver written in Rust, `userland/capsule_wasm_spec`, over
the same suite; its `run.sh LINUX_LOG` boots it and compares.

## Signing: what the release signer does

`userland/capsule_wasm/Capsule.mk` declares `wasm`: handle `wasm`,
namespace `systems.nonos.tool.wasm`, endpoints 5218 and 5219, required
capabilities 0x59, optional `Debug`. `make -f Makefile -f
userland/capsule_wasm/Capsule.mk NONOS_USER_TARGET=<arch>-nonos-user
userland/capsule_wasm/target/<arch>-nonos-user/release/wasm` builds it for
x86_64 and aarch64 today. The release signer steps are:

| Slug | Publisher keys | Committed artifacts |
|---|---|---|
| `wasm` | `nonos-data/trust/keys/wasm_publisher_{ed25519,mldsa65}.pub`, seeds in `.keys/` | `nonos-data/trust/capsules/wasm.{nonos_id_cert,manifest,zk_trailer}.bin` |

1. Generate the hybrid publisher pair for `wasm` and admit it in the trust
   policy: `make nonos-mk-trust-policy`.
2. Add `include userland/capsule_wasm/Capsule.mk` to `mk/20-build.mk`, and
   `tool.wasm` with `endpoint.tool.wasm.reply` to
   `src/services/registry/system_names.txt`, the generated block of
   `src/userspace/tool_capsules/apps.rs` (5218, 5219, caps 0x159) and
   `baked_apps.rs`; regenerate `tools/nix/capsules.json` with
   `python3 tools/nix/catalogues.py`.
3. `make nonos-mk-wasm-sign`, then `make nonos-mk-host-trust-test`, and
   commit the three artifacts with `MANIFEST.sha256` regenerated.

Until then `wasm` is built here and carried as any locally built program
is: it starts under a LocalSign vouch.
