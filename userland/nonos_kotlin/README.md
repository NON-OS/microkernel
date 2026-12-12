# nonos_kotlin: Kotlin on the Java runtime of NONOS

Kotlin programs for NONOS are Kotlin/JVM programs: class files that
`kotlinc` compiles on the build machine and that the Java runtime of
`userland/nonos_java` runs on NONOS. That runtime is OpenJDK 25 with the
Zero VM, compiled against the NONOS C library (`userland/nonos_musl`) and
linked into one static program, `bin/java`; its README says what it is,
what it refuses and how `check-native.sh` holds it to no trap of its own.
No byte of Kotlin code traps into the kernel: the class files are data to
the VM, and the VM is the native program.

This directory holds `kotlin-test`, behaviour tests of the Kotlin standard
library and language, with the build that compiles them and the Linux
reference they are held to. It is written for someone building or
checking Kotlin on NONOS.

## Why Kotlin/JVM and not Kotlin/Native

Kotlin/Native compiles through LLVM to a target the Kotlin compiler knows,
with a runtime (memory manager, threads, exceptions) written for each
target. NONOS has no such target in the Kotlin release: a port needs a
NONOS target in the Kotlin/Native backend and its runtime built against
the NONOS C library, which is a port of its own. Kotlin/JVM needs nothing
new from NONOS: the class files are the same on every Java runtime, and the
one native part is the Java runtime that `userland/nonos_java` already
builds.

## The compiler

`tools/nonos_kotlin` pins the Kotlin release: `kotlin-compiler-2.5.0.zip` of
the JetBrains/kotlin releases, held to the sha256 of
`kotlin-compiler-2.5.0.zip.sha256` published beside it (`pins.py`). The
unpack (`tree.py`) takes only files and directories under the one top
directory `kotlinc/`, keeps the scripts of `bin/` executable, and refuses a
link or a member that leaves the tree; `test_kotlin.py` checks each. The
compiler runs on the boot JDK that `tools/nonos_java/pins.py` pins (25.0.2,
x86_64 Linux), on the build machine, never on NONOS.

`kotlinc` on NONOS itself is possible, as it is a Java program, but on the
Zero VM, which interprets every method, a compile of the suite here (about
10 s on the build machine with the server VM) would take long enough to
make it a separate piece of work.

## Building

```
userland/nonos_kotlin/build.sh target/nonos_kotlin
userland/nonos_kotlin/test/check.sh target/nonos_kotlin
```

`build.sh` fetches the compiler and the boot JDK into `target/src-cache`
(`NONOS_SRC_CACHE`), each refused unless its sha256 is the pinned one, and
unpacks them under OUT. `kotlinc`, run by the java of the boot JDK
(`JAVACMD`), compiles `suite/*.kt` with every warning an error and
`-jvm-target 25` into `OUT/image/kotlin-test.jar`, and the standard library
of the same release is copied beside it as `OUT/image/kotlin-stdlib.jar`;
`OUT/image/SHA256SUMS` names both. It then runs the suite on the boot JDK
and holds its records to `test/kotlin-test.expected`: that run is the
Linux reference.

## The suite

`suite/KotlinTest.kt` is the runner, written in Kotlin with no library but
the standard library: no kotlinx, no kotlin-test, no JUnit. Each case
(`suite/Cases*.kt`) is a name and a body; a check that does not hold
(`suite/Case.kt`) throws with what was seen and what was wanted. The cases
cover collections, strings and characters, `Regex`, numbers (overflow,
unsigned types, the printing of floating point, `kotlin.math`, bits,
`java.math`), the language (data, sealed, enum and value classes,
operators, delegation, lazy and observable properties, reified generics,
closures, labels, recursion), sequences built by `sequence` and `iterator`
(the suspending builders of the standard library), threads (monitors,
locks and conditions, atomics, executors, thread locals, interrupts),
`kotlin.time`, seeded random numbers, digests, Base64, CRC32 and gzip
(the zlib of the Java runtime), `java.time` without a zone database, and
files under the root of the run. No case starts a process or opens a
socket.

The records are those of `ocaml-test`: `RUN N NAME`, then `PASS NAME` or
`FAIL NAME (WHY)`; `CRASH NAME` on a resume, for a case that ended the
process or was stopped; `BATCH` where a batch of about 240 s
(`KOTLIN_TEST_BATCH`) stops; and a final `SUMMARY total T pass P fail F
crash C timeout 0 skip 0`. `KotlinTest` starts at the first case,
`KotlinTest N` at case N, and `KotlinTest resume` at the place the last
run left in `/tmp/kotlin-test.at` (`suite/Place.kt`; `KOTLIN_TEST_ROOT`
names another directory than `/tmp`). The place is written when a case
starts (`N r`) and again when it ends (`N+1 n`, with its verdict counted)
before the verdict is printed, so a stop after a case ended never charges
it as a CRASH on the resume. `test/check.sh` holds the batch, the place a
case leaves when it ends, the resume, the CRASH charged on a resume, the
start at the end of the list and the refusal of a start past it.

## The booted run

There is no capsule that carries the Java runtime yet
(`userland/nonos_java/README.md`, "Stages after this one", stage 2), so
there is no Kotlin capsule either: a Kotlin capsule would be that capsule
with two more jars, and a second copy of the same runtime.
`test/kotlin-test.steps` drives the run on the development image
of `userland/nonos_java/test/java-test.steps`, whose capsule carries
`jdk/` and `hello.jar`, with `kotlin-stdlib.jar` and `kotlin-test.jar` of
`OUT/image` beside `hello.jar`:

```
java -cp kotlin-stdlib.jar:kotlin-test.jar KotlinTest resume
```

The records of that run are compared with the Linux reference by
`python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG --suite kotlin`
(run in `tools/`), and a run that needs more than one boot is split by
`python3 -m nonos_libc_compare.rounds steps --suite kotlin`. No result on
NONOS is recorded here: every NONOS outcome is a prediction until that
run.
