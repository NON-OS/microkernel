# nonos_musl: the NONOS C library

musl 1.2.6 with a native system-call layer and patches for time parsing,
thread names and arc4random.
C programs run as native NONOS processes: they hold capabilities and talk
to the kernel and to the userland services directly, as Rust std and Go do.
Nothing here runs under the Linux personality.

## How it is put together

- `build.sh [out-dir [arch]]` unpacks the pinned musl release (sha256
  checked; `fetch.sh` asks the musl release host, then the Alpine distfiles,
  and refuses any other bytes), removes the files in `remove.list`, copies `overlay/` over the
  tree, applies `strptime.patch`, `thread-name.patch` (a thread name in
  `struct pthread`) and `arc4random.patch` (the declarations of
  `arc4random`, `arc4random_buf` and `arc4random_uniform` in `stdlib.h`,
  which `overlay/src/nonos/arc4random.c` answers from `getrandom`), and builds `libc.a`, the crt objects and
  the headers into a sysroot,
  plus `nonos-cc`, which compiles and links a static PIE whose only
  relocations are relative. `arch` is `x86_64` (the default) or `aarch64`.
the code of - musl asks for Linux-numbered system calls through
  `arch/<arch>/syscall_arch.h`. On NONOS those are function calls to
  `__nonos_syscall` (`userland/nonos_musl/overlay/src/nonos/sys.c`), which answers each from NONOS calls
  and services, or refuses it with a fixed errno. The numbers are an
  internal seam only; no program sees them.
- statx (`userland/nonos_musl/overlay/src/nonos/statx.c`) answers from the same lookup as fstatat.
  Its mask names type, mode, links, owner, inode, size and blocks, and the
  access and modification times of a regular file only: the store keeps no
  change or birth time, so neither is in the mask.
- The assembly that made raw Linux system calls is replaced, for each
  architecture: thread creation over MkThreadSpawn, thread exit doing what
  CLONE_CHILD_CLEARTID does, the thread pointer over MkSetTls (the FS base on
  x86_64, TPIDR_EL0 on aarch64), cancellation points. The one trap into the
  kernel (`__nonos_trap`, `userland/nonos_musl/overlay/src/nonos/nonos.h`) uses the registers the std
  layer trap uses: `syscall` with rax and rdi..r9, or `svc #0` with x8 and
  x0..x5. aarch64 has none of the legacy calls of Linux (open, stat, poll, ...),
  which musl never makes there, so their cases are built only where defined.
- `rt/` is the builtins of compiler-rt (the soft 128-bit float helpers musl
  `long double` needs on aarch64) from the compiler_builtins of Rust in the pinned
  toolchain. `build.sh` builds it for aarch64 unless `NONOS_RT` names an
  archive, and `nonos-cc` links it when neither `NONOS_RT` nor clang has one.
- `crt/crt1.c` builds argc/argv/envp/auxv from MKAR and the
  `nonos-start/1` header that MkProcSpawn passes, which the kernel does not
  put on the stack.

## Parts

- [What maps, and onto what; what is refused, with the errno and why](docs/mapping.md)
- [Known limits: threads, files, sockets, the terminal and spawn](docs/limits.md)
- [Known limits: the store, pipes, locks, poll and socket options; the tests](docs/limits_store.md)
