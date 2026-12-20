# Ruby

This page is for a developer who writes Ruby for NONOS. CRuby 4.0.9 is built as native NONOS programs on the NONOS C library: a static `miniruby` and a static `ruby` with its extension libraries and encodings linked in (`userland/nonos_ruby`). Status: built. Row [O-R8](../../release/0.9.4/os-apps.md#runtimes-and-compilers) is open; booted on 2026-12-15 to case 149: pass 97, fail 26, crash 20, skip 6, with no `SUMMARY` ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_ruby/build.sh target/nonos_ruby
```

`build.sh` fetches the pinned release, refuses it unless its sha256 is the pinned one, builds a ruby of the same release for the build machine (the cross build needs one), applies `patches/`, and configures CRuby with `nonos-ruby-cc` as its compiler ([`userland/nonos_ruby/build.sh:5`](../../../userland/nonos_ruby/build.sh#L5 "out-dir")). The programs are `bin/ruby` and `bin/miniruby`, and the library is under `install/usr/lib/ruby/4.0.0`. For aarch64: `NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_ruby/build.sh target/nonos_ruby-aarch64 aarch64`.

## Hello world

```ruby
puts "hello from NONOS"
```

Ruby needs no build step for a script; `ruby hello.rb` runs it wherever the interpreter runs. On NONOS no capsule runs a script of your own yet: see [Into an image](#into-an-image).

## How a call reaches NONOS

CRuby is a C program, so every call goes through the C library and `__nonos_syscall` ([the system call layer](system-calls.md)). Every Ruby thread is a thread of the C library. Four patches change CRuby for NONOS: source files are read into memory instead of mapped (`patches/prism-read-source.patch`), fiber stacks are carved from a range mapped PROT_NONE (`patches/fiber-guard-pages.patch`), the limit of the main stack is taken from where `main` runs (`patches/main-stack-limit.patch`), and the garbage collector does not compact (`patches/gc-no-compaction.patch`, in the table below).

## Not served

| What | Why | Code |
|---|---|---|
| `Kernel#fork`, `Process.daemon` | `NotImplementedError`: CRuby is configured without fork | [`userland/nonos_ruby/config.site:9-10`](../../../userland/nonos_ruby/config.site#L9-L10 "ac_cv_func_fork") |
| `require` of a shared object | no dynamic loader; every extension is linked in | [`userland/nonos_ruby/build.sh:101-102`](../../../userland/nonos_ruby/build.sh#L101-L102 "--disable-dln") |
| YJIT, ZJIT | not built: they write machine code at run time | [`userland/nonos_ruby/build.sh:102`](../../../userland/nonos_ruby/build.sh#L102 "--disable-yjit") |
| `GC.compact` | `NotImplementedError`: compaction needs the fault on a protected page delivered to a `SIGSEGV` handler, which NONOS does not deliver; `mprotect` of a mapped page is served | `patches/gc-no-compaction.patch` |
| openssl, psych (YAML), zlib, pty | not built: they need libraries not built here, or `forkpty` | [`userland/nonos_ruby/ext.list:1-4`](../../../userland/nonos_ruby/ext.list#L1-L4 "openssl") |
| `Kernel#exec` | `Errno::ENOSYS` from `execve` | [`userland/nonos_musl/overlay/src/nonos/sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |

Without zlib RubyGems cannot unpack a gem. `Kernel#system`, `spawn` and backquotes reach `system()` and `popen()` of the C library, which need `/bin/sh` and ProcessSpawn; what they report is not claimed.

## Into an image

The capsule built on this runtime is the development tool `ruby-test` ([`userland/capsule_ruby_test/Capsule.mk:16-17`](../../../userland/capsule_ruby_test/Capsule.mk#L16-L17 "ruby-test")): the NONOS ruby linked with a runner, with a part of the CRuby test suite and the Ruby library carried inside the program and written out under `/tmp/ruby-test` at start (`userland/nonos_ruby/suite/build.sh`). A Ruby program of its own reaches an image the same way, carried inside such a program, or as a capsule whose program is the `bin/ruby` built here and whose script is in the store; [Putting a program into an image](capsules.md) has the steps. The program image is at most 16 MiB.

## Checks

`userland/nonos_ruby/test/run.sh` holds the build to the native check and runs the smoke script and the call probe on the build machine; `userland/nonos_ruby/test/ruby-test.steps` drives `ruby-test` on a development image.
