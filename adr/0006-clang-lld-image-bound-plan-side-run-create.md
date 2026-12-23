# ADR 0006, plan: unit 7, the exclusive create of the run

Part of
[unit 7, the run of a tool and its end](0006-clang-lld-image-bound-plan-side-run.md)
in the plan of ADR 0006: how the library learns the root, how a tool start
refuses a start header, and how the runner makes the run.

## A2. The exclusive create of the run

**The library learns the root. Not trust path. Built.** A tool start gives an
argument vector and a header with no `cwd=` word
([`run.rs:114`](../src/userspace/tool_capsules/run.rs#L114 "tool_words")),
so the runner has no working directory to learn its root from. The C
library ([`crt1.c:83`](../userland/nonos_musl/overlay/crt/crt1.c#L83 "cwd="))
and the Rust std PAL
([`nonos.rs:80`](../toolchain/nonos-std/sys/args/nonos.rs#L80 "cwd="))
gain one start rule: when the header names no `cwd=` and `MkCapCheck` says
the process holds IPC, ask `MkFileRoot` of the own pid
([`file_root.rs:37`](../src/syscall/microkernel/process/file_root.rs#L37 "sys_file_root"),
IPC by [`abi/syscalls.toml:828`](../abi/syscalls.toml#L828 "desc.MFRT")), and
take a root it answers as the working directory. No root, or any error,
leaves `/`, as today. It is the answer vfs already asks for each request
([`kernel_root.rs:44`](../userland/capsule_vfs/src/server/fs_gate/kernel_root.rs#L44 "mk_file_root")).
Built in C as
[`crt1.c:99`](../userland/nonos_musl/overlay/crt/crt1.c#L99 "start_root") and
[`start_root.h:16`](../userland/nonos_musl/overlay/crt/start_root.h#L16 "start_root"),
and in Rust as
[`nonos.rs:96`](../toolchain/nonos-std/sys/args/nonos.rs#L96 "start_dir") and
[`start_dir.rs:36`](../toolchain/nonos-std/sys/pal/nonos/start_dir.rs#L36 "start_dir").

**A tool start refuses a start header. TRUST PATH. Built.** Both
libraries read a first word equal to the header as one
([`crt1.c:79`](../userland/nonos_musl/overlay/crt/crt1.c#L79 "HEADER"),
[`nonos.rs:76`](../toolchain/nonos-std/sys/args/nonos.rs#L76 "HEADER")),
so a caller could set the `cwd=` and `env=` of a tool. Both tool start
paths take their words from
[`tool_words`](../src/userspace/tool_capsules/tool_argv.rs#L32 "tool_words"):
`spawn_with_args`, Caller and Kernel
([`run.rs:114`](../src/userspace/tool_capsules/run.rs#L114 "tool_words")),
and the model fetcher
([`model_fetch/spawn.rs:69`](../src/userspace/tool_capsules/model_fetch/spawn.rs#L69 "tool_words")),
which drops empty words as before and refuses the blob when the first word
left begins with byte 1 ([`tool_argv.rs:39`](../src/userspace/tool_capsules/tool_argv.rs#L39 "START_MARK")),
`SpawnError::StartHeader` ([`spawn_error.rs:56`](../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L56 "StartHeader")),
EINVAL
([`linux_terminal.rs:46`](../src/userspace/tool_capsules/linux_terminal.rs#L46 "ERRNO_INVAL"),
[`refusal.rs:39`](../src/userspace/tool_capsules/model_fetch/refusal.rs#L39 "ERRNO_INVAL")).
A raw first-byte test would pass `\0\x01...`. A tool so starts with no `cwd=`, takes its root by
the rule above, and has an empty environment: `CC_TEST_WORK` and
`RUSTC_TEST_WORK` name the run on the host alone.

**The runner makes the run. Not trust path. Built.** One `mkdir` of its
working directory, mode 0700, no parents; the store answers EEXIST for a
path already there
([`mkdir.rs:28`](../userland/capsule_vfs/src/store/fdtable/mkdir.rs#L28 "Exists")).
In C, [`runner.c:101`](../userland/nonos_llvm/cc/runner.c#L101 "mkdir(run, 0700)")
on the path of
[`run_path`](../userland/nonos_llvm/cc/runner.c#L75 "run_path"): the
working directory, or `CC_TEST_WORK` on the build machine
([`runner.c:77`](../userland/nonos_llvm/cc/runner.c#L77 "CC_TEST_WORK")).
In Rust, [`runner.rs:48`](../userland/nonos_rustc/drive/runner.rs#L48 "DirBuilder")
on the working directory
([`runner.rs:45`](../userland/nonos_rustc/drive/runner.rs#L45 "current_dir"))
or `RUSTC_TEST_WORK`. The EEXIST pass of the C runner and the
`create_dir_all` of `runner.rs` are gone, and `out` is made the same way
([`runner.c:107`](../userland/nonos_llvm/cc/runner.c#L107 "mkdir"),
[`runner.rs:81`](../userland/nonos_rustc/drive/runner.rs#L81 "create_dir")).
On any error, EEXIST or the ENOENT of the gate
([`tool_tree.rs:86`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L86 "root()")),
the runner prints `the run directory was not made` and the error
([`runner.c:102`](../userland/nonos_llvm/cc/runner.c#L102 "was not made"),
[`runner.rs:72`](../userland/nonos_rustc/drive/runner.rs#L72 "was not made")),
and exits 2 before any unpack, read or start; a root it could not learn
leaves `/`, whose create fails the same way. The pack goes under
`<run>/tool/`
([`runner.c:105`](../userland/nonos_llvm/cc/runner.c#L105 "/tool"),
[`runner.rs:76`](../userland/nonos_rustc/drive/runner.rs#L76 "tool")).
