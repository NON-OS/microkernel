# nonos_dart: Dart compiled ahead for NONOS

The Dart VM of the release 3.14.3 built for `x86_64-nonos-user` from the
sources [`tools/nix/dart-sources.json`](../../tools/nix/dart-sources.json)
pins, by the gn files of that release with the toolchain of the tree, and
Dart programs compiled ahead by `gen_snapshot` of the pinned SDK and linked
with it into one static program of the NONOS C library. This page is for
someone building the runtime or a Dart program for NONOS. It is units D2
and D3 of [the Dart route](../../docs/proposals/native-runtimes-dart.md).

## The runtime (D2)

- [`tree.sh`](tree.sh) lays out the sdk tree outside Nix: each pin at its
  commit, held to it by `git rev-parse`, with only the parts the runtime
  build reads checked out. [`tools/nix/dart-runtime.nix`](../../tools/nix/dart-runtime.nix)
  takes each tree whole, held to its Nix hash.
- [`runtime.sh`](runtime.sh) builds with the gn files of the release as
  they are. The prebuilt clang of `DEPS` is replaced at the path the gn
  files read, `//buildtools/linux-x64/clang/bin`, by two lines that call
  `nonos-cc` and `nonos-c++` of the tree with the NONOS triple after the
  `--target=x86_64-linux-gnu` of the gn files, and by the LLVM tools of
  `PATH`; gn and ninja come from nixpkgs. It writes
  `build/config/gclient_args.gni`, which gclient would write, with the one
  variable `DEPS` names.
- [`args.gn`](args.gn): product mode (`dart_runtime_mode = "release"`),
  compressed pointers off, Perfetto off, no crashpad, no sysroot. In
  product mode without Perfetto the VM defines no `DART_INCLUDE_PROFILER`
  (`runtime/vm/globals.h` of the release), so the sampling profiler, the
  one part that signals another thread, is not compiled.
- Two targets: `dartaotruntime`, the AOT runtime (the target the Dart
  route names `dart_precompiled_runtime` is `dartaotruntime` in the gn
  files of 3.14.3), and `dart_engine_aot_static`, the same VM with the
  engine API of `runtime/engine` as one archive. `dartaotruntime` is held
  to `tools/nonos-native-check`; the archive is held through the program
  that links it, as the assembly of BoringSSL keeps constant tables in
  `.text`, which a disassembly of the objects reads as `int $0xcc`.
- `dartaotruntime` is built and not run: it reads its snapshot from a
  file it maps to run (NONOS runs no mapped file) and starts the VM on the main thread
  (below).
- Two things the release never meets on glibc: BoringSSL includes the
  kernel header `linux/random.h` for two constants, which
  [`include/linux/random.h`](include/linux/random.h) takes from
  `sys/random.h` of the C library; and the `CMSG_NXTHDR` macro of musl
  compares a signed with an unsigned length, so `-Wsign-compare` stays a
  warning under the `-Werror` of the gn files.

## A program (D3)

- [`aot.sh`](aot.sh) compiles one program on the build machine:
  `gen_kernel_aot` of the SDK writes its kernel with the product platform,
  `gen_snapshot --snapshot_kind=app-aot-assembly` writes its snapshot as
  assembly, and `nonos-cc` assembles it.
- [`main.cc`](main.cc) starts the program from the linked
  `_kDartSnapshotData` and `_kDartSnapshotText`: the isolate comes from
  the engine API, `main` is started by `_startMainIsolate` of
  `dart:isolate` as the standalone runtime starts it, and the messages are
  handled until the last receive port closes. Nothing is read, mapped or
  made executable at run time.
- The VM runs on a thread of 8 MiB that `main` starts, never on the main
  thread. The VM reads the bounds of the stack of its thread with
  `pthread_getattr_np`. For the main thread musl tried `mremap` one page
  further down for as long as it failed with `ENOMEM`; the C library
  refuses `mremap` with `ENOSYS`
  ([`userland/nonos_musl/overlay/src/nonos/sys.c:655`](../nonos_musl/overlay/src/nonos/sys.c#L655 "SYS_mremap")),
  so the main thread had a stack of one page and the VM stopped at
  `RELEASE_ASSERT(HasStackHeadroom())` (`runtime/vm/os_thread.cc:74` of the
  release). The C library now gives the main thread the 2 MiB the kernel
  maps for it
  ([`pthread_getattr_np.c`](../nonos_musl/overlay/src/thread/pthread_getattr_np.c)),
  and `main.cc` still starts the thread, whose comment names the old cause.
  A thread the C library starts
  ([`userland/nonos_musl/overlay/src/thread/clone.c:18`](../nonos_musl/overlay/src/thread/clone.c#L18 "__clone"))
  has the stack its attributes give.
- [`build.sh`](build.sh) runs no binary of the SDK before
  `python3 -m nonos_dart sdk`
  ([`tools/nonos_dart/sdk.py`](../../tools/nonos_dart/sdk.py)) has held the
  zip to the sha256 of the pin and unpacked it (fetched, or the zip
  `NONOS_DART_SDK_ZIP` names; `NONOS_DART_SDK` names a copy that command
  unpacked, which the Nix build gives the loader of the store with
  `autoPatchelf`, as the SDK binaries are linked against glibc). It holds
  the SDK to the release and commit of the pins, builds the runtime, compiles [`hello.dart`](hello.dart), links
  `dart-hello` and holds it to `tools/nonos-native-check`, adds the pin
  table of each program after the strip (`nonos-native-check pins`,
  adr/0008), holds `dart-hello` to 16 MiB, and
  to `python3 -m nonos_dart agree`
  ([`tools/nonos_dart/agree.py`](../../tools/nonos_dart/agree.py)): the
  version gen_snapshot prints is the one the runtime holds, the snapshot
  hash in the header of the snapshot is one the runtime holds, and the
  snapshot has the features `product`, `x64`, `linux` and
  `no-compressed-pointers`.

## Checks

- [`test/hello.sh`](test/hello.sh): the objects of `dart-hello` linked
  again with the stock musl of the pinned tarball, run on Linux, its output
  held to [`hello.expected`](hello.expected) and its exit code to 0. The
  VM refuses a snapshot of another release or other features, so the run
  is also the proof that the two agree.
- `python3 -m unittest discover -s tools/nonos_dart -t tools`: the rules of
  `agree.py` and of `sdk.py`, with `test_reverts.py` undoing each and needing its test to
  fail.
- The call probe of
  [`userland/nonos_lua/test/probe.sh`](../nonos_lua/test/probe.sh) refuses
  every `clone`, as the case of the system-call table does, so it stops a
  program at its first thread: the stock musl starts a thread by `clone`,
  where the C library starts it in `clone.c` and never makes the call.
  dart-hello starts the thread of its VM first, so the probe does not run
  it.
- No booted run of `dart-hello` has been recorded.
