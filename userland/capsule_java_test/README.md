# capsule_java_test

The Java runtime on a booted NONOS, with the tests that hold it:
`java-test`, the static launcher of OpenJDK 25 with the Zero VM, built for
the NONOS C library by `userland/nonos_java/build.sh`, linked again with
the runner of `userland/nonos_java/suite/runner.c` in place of its own
`main`. It runs `java -version`, Hello against `hello.expected`, 73 jtreg
runs of 67 tier 1 tests (`userland/nonos_java/test/jtreg-tier1.txt`), 75
cases in all, and, as `java-test kotlin`, the 98 cases of kotlin-test
(`userland/nonos_kotlin`) on the same runtime. This directory holds the
capsule declaration; the build, the runner and their checks are in
`userland/nonos_java/suite`. This page is for someone building a
development image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-java-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The program is the launcher alone, which links the whole VM. The kernel
loads no program image over 16 MiB, and `suite/build.sh` refuses a program
over that bound; the `lib/modules` of the image alone is 13,971,450 bytes
(`suite/host.sh` on the build machine), so the image does not travel
inside the program. The image, the compiled tests and the Kotlin jars
travel as one pack, `/toolchains/java-test/java-test.pack`
(`mk/42-store-java-test.mk`), the bundle `java-test` the seal lays in the
NONOS-TOOLS region only where the kernel names the capsule
(`tools/nonos_seal/test_region.py`); the kernel holds each chunk of it to
the root it baked. The runner writes the pack out under `/tmp/java-test`, writes an
empty `jdk/bin/java` there, which the VM finds its home by, sets
`JAVA_HOME` and starts the VM on the runner class.

The image holds `java.base` and `java.logging` (jlink, `--compress=zip-6`,
debug attributes kept, as stack traces and the StackWalker tests read
them). Every other module is left out: no `java.desktop`, `java.sql`,
`java.net.http`, `jdk.compiler` or tools. Of the 67 tests, all need
`java.base` and 4 need `java.logging` (jdeps); Hello and kotlin-test need
`java.base` alone.

Each case runs as jtreg runs a `@run main` test in one VM: its own class
loader over its compiled classes and its source directory, `main` on a
thread of its own thread group, its output into
`/tmp/java-test/jtreg.out`. A case passes when `main` returns and no thread
of its group threw. The records go to the Terminal: `RUN N NAME`, then
`PASS NAME` or `FAIL NAME (WHY)`, a `CRASH NAME` for a case that ended the
VM or was stopped, `BATCH` where a batch of about 240 s stops, and a final
`SUMMARY total 75 pass ... fail ... crash ... timeout 0 skip 0`. A broken
system under test is never a skip. A case has no time limit of its own
(`thread.join()` in `suite/Jtreg.java`), as how long the Zero VM takes a
case is not known yet: a case that hangs is stopped by the Ctrl-C before
the next round of the steps and charged as a CRASH on the resume, so the
summary counts no timeout.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, the heap of the VM and its threads.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the pack in the
  store, the files placed under `/tmp` and the place of the run.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: no test of the list starts a process or
opens a socket.

Endpoints: service `service:5258:tool.java-test`, reply
`reply:5259:endpoint.tool.java-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `java-test` (from the
first case), `java-test N` (from case N) or `java-test resume` (from
`/tmp/java-test.at`), and `java-test kotlin` with the same words for
kotlin-test, with its records on the Terminal and, with Debug, on serial.

## State and privacy

`/tmp/java-test` holds the placed files and the output of the last case,
`/tmp/java-test.at` and `/tmp/kotlin-test.at` the place and counts of a
run, and the `.done` files beside them mark a finished run in this boot;
all live in `/tmp` and go with the boot. It holds no device, graphics or
key authority.

## Build and test

- `make target/upstream-java-test/bin/java-test`, or the Nix build of a
  development image with `nonos-capsule-java-test` (`upstream.java-test`
  in `tools/nix/capsules.nix`). Both build the JDK first, which is long.
- On the build machine: `userland/nonos_java/suite/check.sh` runs the
  runner on fixture tests and `runner.c` linked with a stand-in launcher;
  `userland/nonos_java/suite/host.sh` writes the Linux reference on the
  boot JDK, `userland/nonos_java/test/java-test.expected`:
  `SUMMARY total 75 pass 75 fail 0 crash 0 timeout 0 skip 0`, and with
  `NONOS_KOTLIN_IMAGE` runs kotlin-test on the same image, 98 of 98.
- On NONOS, `tools/nonos-drive --steps userland/nonos_java/test/java-test.steps`
  and `userland/nonos_kotlin/test/kotlin-test.steps`; `python3 -m
  nonos_libc_compare LINUX_LOG SERIAL_LOG --suite java` (or `kotlin`) holds
  the NONOS verdicts against the Linux ones by name.

## Not done yet

- No booted run yet, and the capsule has not been built here: the JDK
  build is the long step of `upstream.java-test`.
- x86_64 alone: the JDK of `userland/nonos_java` has no other port yet.
- How long the Zero VM takes a case is for the booted run to show. The
  Linux reference runs in mixed mode; `JAVA_TEST_XINT=1 suite/host.sh`
  runs it with `-Xint`, as Zero interprets, in 341 s for the 75 cases.
