# nonos_ruby: building

This page covers how CRuby is built for NONOS, how the build stays native,
and what is configured out and why.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_ruby/build.sh target/nonos_ruby
```

For aarch64, each step takes the machine, and each output has a directory
of its own:

```
userland/nonos_musl/build.sh target/nonos_musl-aarch64 aarch64
NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_ruby/build.sh target/nonos_ruby-aarch64 aarch64
```

`build.sh` does these steps:

1. `python3 -m nonos_ruby` (run in `tools/`) fetches
   `ruby-4.0.9.tar.xz` from cache.ruby-lang.org into `target/src-cache`
   (`NONOS_SRC_CACHE`), refuses it unless its sha256 is the pinned one,
   the value `pub/ruby/index.txt` on that host gives, and unpacks it under
   `target/ruby`.
2. Cross-compiling CRuby needs a ruby of the same release on the build
   machine. `HOST_RUBY` names one; otherwise `build.sh` builds it once
   from the same unpacked source into `target/ruby/host`. The release
   tarball carries its generated files, so that build needs no other ruby
   (`--with-baseruby=no`): no ruby from the distribution of the build machine
   is used.
3. The source is copied to `$OUT/src` and `patches/*.patch` are applied
   there with no fuzz.
4. `$OUT/nonos-ruby-cc` is written from `nonos-ruby-cc.in`, and CRuby is
   configured for `<arch>-unknown-linux-musl` with it as the compiler,
   `config.site` as the answers configure cannot find by running a
   program, the extension libraries of `ext.list`, and
   `--disable-shared --with-static-linked-ext --disable-dln
   --disable-yjit --disable-zjit`.
5. `make`, `make miniruby` and `make install DESTDIR=$OUT/install` run; the
   stripped programs are `$OUT/bin/ruby` and `$OUT/bin/miniruby`, and the
   library is under `$OUT/install/usr/lib/ruby/4.0.0`.

## How it stays native

CRuby is C. Every call it makes for the system goes to the C library, and
the NONOS C library sends each one to `__nonos_syscall`
(`userland/nonos_musl/overlay/src/nonos/sys.c`), which answers it from
NONOS calls and services or refuses it with a fixed errno.

`nonos-ruby-cc` is `nonos-cc` with a check at each link. Before anything
is linked it disassembles what the link takes in besides the C library:

- each object and archive named on the line or inside a `-Wl,` option;
- the archive each `-l` name stands for, looked for as the linker looks:
  in the directory of the C library first, then in each `-L` directory.
  The interpreter itself comes to the link of `ruby` this way
  (`-lruby-static`);
- each source file named on the line, which it compiles to an object
  first, and that object is what is linked.

A file that holds a trap of its own (`syscall` on x86_64, `svc` on
aarch64) stops the link, and so does a line the check cannot read (`-x`, a
source on standard input, an `@file` of arguments). The check reads the
instructions the disassembler names in the code sections; a trap written
as data bytes is not seen. The build made no file that was refused.

For a link that names its program the linker also writes its map beside it
(`ruby.map`, `miniruby.map`). `test/run.sh` reads there which file every
section came from and holds each trap in the two programs to a section
taken from the C library or its start files.

The JIT compilers, which write machine code at run time, are not built.

## What is configured out, and why

| Part | On NONOS | Where |
|---|---|---|
| `Kernel#fork`, `Process.daemon` | `NotImplementedError`: the C library answers fork ENOSYS | `config.site` |
| `Kernel#system`, `spawn`, backquotes, `IO.popen` | not claimed. Built without fork, CRuby hands the command line to `system()` and `popen()` of the C library, which need `/bin/sh` and ProcessSpawn (`userland/nonos_musl/README.md`), and that path of CRuby does not report what the command did: over the probe, where no command can run, `system` returns true with `$?` 0 and `spawn` returns nil (`test/calls.expected`) | CRuby `process.c`, `io.c` |
| `Kernel#exec` | `Errno::ENOSYS` from execve | the C library |
| M:N threads (`RUBY_MN_THREADS`) | not built: they reserve stacks 512 MiB at a time with `mmap(PROT_NONE)`, and the kernel maps every page of a mapping as it makes it (`src/syscall/microkernel/memory/va/map_fresh.rs`); every Ruby thread is a thread of the C library, and the timer thread waits with poll | `config.site` |
| loading a `.so` (`require` of a shared object) | not built: no dynamic loader | `--disable-dln` |
| fiber stacks | the pool is mapped PROT_NONE and each stack opened, since the C library changes protection only inside such a range | `patches/fiber-guard-pages.patch` |
| `GC.compact`, `GC.auto_compact=` | `NotImplementedError`: the read barrier of compaction needs the fault on a protected page delivered to a `SIGSEGV` handler, and NONOS delivers none; MkMprotect now changes the protection itself | `patches/gc-no-compaction.patch` |
| source files | read into memory, not mapped. The patch was written while the C library mapped no file; it now maps a private one as a copy (`userland/nonos_musl/overlay/src/nonos/map_file.c`), and whether prism still needs the patch waits on a booted run | `patches/prism-read-source.patch` |
| the stack of the main thread | its limit is taken from where main runs and `RLIMIT_STACK`. The patch is a leftover: it was written while `pthread_getattr_np` measured the main thread as one page, and the C library now answers it with the stack the kernel maps (`userland/nonos_musl/overlay/src/thread/pthread_getattr_np.c`); dropping it waits on a booted run | `patches/main-stack-limit.patch` |
| the timer thread | wakes through a pipe: the C library has no eventfd | `config.site` |
| openssl, psych, zlib, pty | not built: they need OpenSSL, libyaml, zlib and forkpty | `ext.list` |
| YJIT, ZJIT | not built | `build.sh` |
| the SIMD scanners of `json` | not built: they ask `__builtin_cpu_supports`, which needs `__cpu_model` of compiler-rt, and the builtins archive of NONOS has no `cpu_model`; JSON output is the same, only slower | `JSON_DISABLE_SIMD` in `build.sh` |

Without zlib, RubyGems cannot unpack a gem, and without psych there is no
YAML.
