# Java and Kotlin

This page is for a developer who runs Java or Kotlin on NONOS. The runtime is OpenJDK 25 with HotSpot as the Zero VM, compiled against the NONOS C library and C++ runtime and linked with its launcher into one static PIE, `bin/java`, beside a runtime image of the classes (`userland/nonos_java`). Kotlin programs are Kotlin/JVM class files that the same runtime runs (`userland/nonos_kotlin`). Status: built, x86_64 only. No booted run is recorded ([row O-R8](../../release/0.9.4/os-apps.md#runtimes-and-compilers)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
userland/nonos_java/build.sh target/nonos_java
userland/nonos_kotlin/build.sh target/nonos_kotlin
```

`userland/nonos_java/build.sh` fetches the source, a boot JDK, zlib and libffi, each held to its pinned sha256, builds libffi with `nonos-cc`, configures and builds the JDK, and links `bin/java` ([`userland/nonos_java/build.sh:8`](../../../userland/nonos_java/build.sh#L8 "out-dir")). The boot JDK runs on the build machine alone: it compiles the Java code and runs `jlink`, and is not part of the result. The JDK build is long, HotSpot alone over a thousand C++ files, and stops before a stage when less than 12 GB of disk is free.

`userland/nonos_kotlin/build.sh` fetches the pinned Kotlin 2.5.0 compiler and runs `kotlinc` on the boot JDK, on the build machine ([`userland/nonos_kotlin/build.sh:38-40`](../../../userland/nonos_kotlin/build.sh#L38-L40 "kotlinc")). Kotlin/Native has no NONOS target; Kotlin/JVM needs nothing from NONOS but the Java runtime.

## Hello world

Java source is compiled to class files on the build machine, as the suite compiles its own hello, `userland/nonos_java/test/Hello.java`:

```java
public class Hello {
    public static void main(String[] args) {
        System.out.println("hello from NONOS");
    }
}
```

```
"$JDK/bin/javac" -encoding UTF-8 -d build/hello Hello.java
"$JDK/bin/jar" --create --file hello.jar -C build/hello .
```

`$JDK` is the boot JDK the build fetched ([`userland/nonos_java/suite/classes.sh:32-33`](../../../userland/nonos_java/suite/classes.sh#L32-L33 "Hello.java")). For Kotlin, `kotlinc` with `-jvm-target 25` writes the jar the same way, and `kotlin-stdlib.jar` goes beside it.

## How a call reaches NONOS

Zero is the interpreter of HotSpot in C++: it writes no machine code, so it needs no memory both written and executed, and it calls native methods through libffi ([`userland/nonos_java/configure.args:12-15`](../../../userland/nonos_java/configure.args#L12-L15 "--with-jvm-variants=zero")). Every call of the VM and of the native libraries of the JDK goes through the C library and `__nonos_syscall` ([the system call layer](system-calls.md)). Class files are data to the VM; no byte of Java or Kotlin code traps into the kernel.

## Not served

| What | Why | Code |
|---|---|---|
| the JIT, C1 and C2 | Zero interprets every method; the server VM needs executable memory the kernel does not grant | [`src/syscall/microkernel/memory/consts.rs:44`](../../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused") |
| `java.lang.foreign` downcalls and upcalls | the fallback linker needs memory both written and executed, and is not built | [`userland/nonos_java/configure.args:17-19`](../../../userland/nonos_java/configure.args#L17-L19 "--disable-fallback-linker") |
| `ProcessBuilder`, `Runtime.exec` | `fork`, `clone` and `execve` are ENOSYS | [`userland/nonos_musl/overlay/src/nonos/sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |
| `System.loadLibrary` of a file, `libjvm.so` | no shared libraries and no `dlopen`: the program is the runtime | [`userland/nonos_musl/nonos-cc.in:11-13`](../../../userland/nonos_musl/nonos-cc.in#L11-L13 "-shared") |
| a mapped file (`FileChannel.map` read-only or read-write, the image index) | the C library maps a file only private, as a copy, and those modes ask a shared mapping; the image index is read instead | [`userland/nonos_musl/overlay/src/nonos/map_file.c:62`](../../../userland/nonos_musl/overlay/src/nonos/map_file.c#L62 "ENODEV") |
| a GUI | the JDK is configured headless | [`userland/nonos_java/configure.args:20`](../../../userland/nonos_java/configure.args#L20 "--enable-headless-only") |
| aarch64 | no boot JDK and configure target for it yet | [`userland/nonos_java/README.md`](../../../userland/nonos_java/README.md), "Stages after this one" |

## Into an image

No capsule runs an arbitrary jar today. The development tool `java-test` ([`userland/capsule_java_test/Capsule.mk:17-18`](../../../userland/capsule_java_test/Capsule.mk#L17-L18 "java-test")) is the launcher linked with a test runner. The runtime image, `hello.jar` and the suite are too large to travel inside a program of at most 16 MiB, so they travel as one pack, `/toolchains/java-test/java-test.pack` ([`mk/42-store-java-test.mk:19`](../../../mk/42-store-java-test.mk#L19 "java-test.pack")), which the seal lays in the NONOS-TOOLS region of a development image and the runner writes out under `/tmp` at start. It runs Hello, the jtreg cases, and, as `java-test kotlin`, the Kotlin cases ([`userland/nonos_kotlin/test/kotlin-test.steps:81`](../../../userland/nonos_kotlin/test/kotlin-test.steps#L81 "java-test kotlin")). A Java program of its own takes the same form: the launcher as the capsule program and its jar with the runtime image in the store, made as in [Putting a program into an image](capsules.md).

## Checks

`userland/nonos_java/check-native.sh` holds `bin/java` to the native check. `userland/nonos_java/test/host.sh` checks the pins, the patch series and the parts that run outside a VM on a Linux host, and `userland/nonos_kotlin/test/check.sh` the Kotlin build against its Linux reference.
