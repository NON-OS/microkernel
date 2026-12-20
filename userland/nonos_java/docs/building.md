# nonos_java: building

This page covers how the JDK is built for NONOS and what the build produces.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
userland/nonos_java/build.sh target/nonos_java
```

The build machine is x86_64 Linux with clang and lld first on `PATH` (what
`userland/nonos_libcxx` needs), `llvm-objdump` and `llvm-readelf` (what
`tools/nonos-native-check` reads with), and the tools OpenJDK configure asks
for (autoconf, make, zip, unzip). `build.sh` runs these stages, each with
its output in `target/nonos_java/<stage>.log`, two jobs at a time, niced,
and stops before a stage when less than 12 GB of disk is free:

1. `python3 -m nonos_java` (run in `tools/`) fetches the source, the boot
   JDK, zlib and libffi into `target/src-cache` (`NONOS_SRC_CACHE`), refuses each
   unless its sha256 is the pinned one, and unpacks them. The source is the
   Debian orig tarball of openjdk-25 from deb.debian.org, held to the
   sha256 of `openjdk-25_25.0.5+8-1.dsc`; the boot JDK is the 25.0.2 build
   from download.java.net, which compiles the Java code and runs `jmod` and
   `jlink` on the build machine and is not part of the result; zlib 1.3.1
   is the release `userland/nonos_cpython/build.sh` pins, put in place
   because the Debian tarball leaves out the copy OpenJDK carries
   (`tools/nonos_java/bundled_zlib.py`); libffi 3.5.2 is the release
   `userland/nonos_cpython/build.sh` pins.
2. A copy of the source takes `patches/*.patch` with no fuzz, then zlib.
3. `libffi.sh` builds libffi with `nonos-cc` as a static library into
   `target/nonos_java/libffi` and checks every member with
   `tools/nonos-native-check objects`. The static trampolines of libffi
   are left out (`--disable-exec-static-tramp`): they map a page of the
   library file found through `/proc/self/maps`.
4. OpenJDK configure with `configure.args`, one argument a line:
   `--openjdk-target=x86_64-unknown-linux-musl`,
   `--with-toolchain-type=clang`, the libc++ sysroot of `nonos_libcxx`,
   `CC` and `CXX` set to `nonos-cc` and `nonos-c++`, the host clang as
   `BUILD_CC` and `BUILD_CXX`, `--with-jvm-variants=zero`,
   `--with-libffi` naming the libffi of stage 3, `--disable-fallback-linker`,
   `--enable-headless-only`, `--with-debug-level=release`,
   `--with-native-debug-symbols=none`, `--with-stdc++lib=static`,
   `--with-zlib=bundled`, the desktop libraries named bundled so configure
   does not ask the build machine for them, `--disable-cds-archive`,
   `--disable-generate-classlist`, `--disable-javac-server` and the version
   and vendor strings.
5. `make hotspot-static-libs`: `libjvm.a`, the static JDK configuration
   of OpenJDK: HotSpot as an archive, never a shared object.
6. `make <module>-static-libs` for each of `NATIVE_MODULES`.
7. `make static-launcher-only`: `nonos-c++` links the launcher, `libjvm.a`
   and the native archives, all of each (`--whole-archive`), into
   `build/support/static-native/launcher/java`.
8. `make java copy gendata`: the classes and data files of every module.
9. `image.sh`: one jmod for each module and `jlink` of the boot JDK make
   `target/nonos_java/jdk` (`lib/modules`, `conf`, `legal`, `release`), and
   the static launcher is installed as `jdk/bin/java`. `jlink` is given
   the options of `vm.options` (`--add-options`), which every run of the
   image starts with. The image targets of
   OpenJDK are not used: they link every native library as a shared object.
10. `check-native.sh`, in [the checks](patches.md#checks). A build that fails it is refused.

## What is built

HotSpot is the Zero variant: the bytecode interpreter written in C++, with
no template interpreter, no C1, no C2 and no JVMCI, and so no machine code
made at run time. Native methods are called through `ffi_call` of libffi
(`cpu/zero/interpreterRT_zero.cpp`), and `libffi.a` is linked into
`bin/java`. Of the collectors, Serial, Parallel, G1, Shenandoah and Epsilon
are built; Z is not available for Zero, and JFR is off by default for it
(`make/autoconf/jvm-features.m4`). The fallback linker of `java.lang.foreign` is not built
(`configure.args`): its upcalls are libffi closures, code written at run
time.

| Module | Native archives in `bin/java` |
|---|---|
| java.base | libjava, libjli, libjimage, libnet, libnio, libverify, libzip (with zlib), libsyslookup |
| java.instrument | libinstrument |
| java.management | libmanagement |
| java.prefs | libprefs |
| java.rmi | librmi |
| jdk.attach | libattach |
| jdk.jdwp.agent | libjdwp, libdt_socket |
| jdk.management | libmanagement_ext |
| jdk.net | libextnet |
| jdk.security.auth | libjaas |

`libjsig` is left out of the link (patch 0003). The native code of
java.desktop, java.security.jgss, java.smartcardio, jdk.crypto.cryptoki,
jdk.hotspot.agent, jdk.incubator.vector, jdk.jpackage and jdk.sctp is not
built: the classes of those modules are in the image, and a native method of
them has nothing to bind to. The image has no CDS archive and no class list.
