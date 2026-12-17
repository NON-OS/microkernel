# Write, compile and run

This page walks one C program and one Python program from the editor to a booted development image, using only the commands, steps files and tools in the tree. It also says where the walk stops today: C is not compiled on the machine by `nonos dev build` yet, the run of clang on NONOS has no booted record, and no steps file runs a Python script saved as a file.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    ED[Editor on the image]:::ring3
    SRC[hello.c or main.py]:::ring3
    HOST[nonos-cc on the build machine]:::ring3
    CHK[nonos-native-check]:::trusted
    IMG[nonos-dev-image]:::trusted
    DRIVE[nonos-drive and a steps file]:::ring3
    TERM[Terminal console]:::ring3
    CCT[cc-test: clang on NONOS]:::ring3
    PY[cpython]:::ring3
    LOG[Terminal and serial.log]:::ring3
    NOBUILD[nonos dev build for C]:::refused
    ED -->|Ctrl+S| SRC
    SRC -->|same source on the build machine| HOST
    SRC -->|no C recipe yet| NOBUILD
    HOST -->|static PIE| CHK
    IMG -->|booted under QEMU| DRIVE
    DRIVE -->|types the command| TERM
    TERM -->|cc-test| CCT
    TERM -->|cpython -c| PY
    CCT -->|RUN, PASS, SUMMARY| LOG
    PY -->|output| LOG
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## Boot a development image

`tools/nonos-dev-image` builds a development image with throwaway keys at `target/dev/tree/target/release/<profile>-dev/nonos.img` ([`README.md:25`](../../../tools/nonos_dev_image/README.md#L25 "nonos.img")); `--with-feature` adds one kernel feature, such as a test capsule, to that image alone ([`cli.py:25`](../../../tools/nonos_dev_image/cli.py#L25 "with-feature")). Boot it by hand as [Build an app on this machine](../../using/build-an-app.md) does, or headless with `tools/nonos-drive --image IMG --out DIR --steps FILE`, which types each step and keeps the console in `DIR/serial.log` ([`nonos-drive:21`](../../../tools/nonos-drive#L21 "steps")). On the desktop, Ctrl+Alt+T opens the Terminal and Esc, then Ctrl+\`, brings its console forward ([`cc-test.steps:58`](../../../userland/nonos_llvm/test/cc-test.steps#L58 "ctrl+alt+t")).

## C

### 1. Write

On the booted image, `nonos dev new hello c` makes a folder with `main.c` and `app.manifest` from the C template ([`templates.rs:39`](../../../userland/capsule_terminal/src/command/builtin/dev/templates.rs#L39 "C")). Open a file in the Editor with Ctrl+O and save it with Ctrl+S; a file that never had a path goes through Save As ([`on_ctrl.rs:52`](../../../userland/capsule_text_editor/src/editor/on_ctrl.rs#L52 "PromptOp::Save")). A saved file stays in RAM and is gone at power off ([`README.md:78`](../../../userland/capsule_text_editor/README.md#L78 "persist")). The example is the first program cc-test compiles, [`hello.c:7-13`](../../../userland/nonos_llvm/test/hello.c#L7-L13 "printf"):

```c
#include <stdio.h>

int main(void)
{
	printf("hello, world\n");
	return 0;
}
```

### 2. Compile

`nonos dev build` has a recipe only for Rust, and answers no script for C ([`build.rs:54`](../../../userland/nonos_dev/src/build.rs#L54 "Language::Rust")), so the documented C toolchain runs on the build machine, with the same source in the checkout:

```sh
userland/nonos_musl/build.sh target/nonos_musl
target/nonos_musl/nonos-cc -O2 -o hello hello.c
tools/nonos-native-check program x86_64 hello target/nonos_musl
```

`nonos-cc` links one static PIE with relative relocations only ([`nonos-cc.in:33`](../../../userland/nonos_musl/nonos-cc.in#L33 "static-pie")), and the check refuses it if it traps anywhere but in the C library ([`nonos-native-check:9`](../../../tools/nonos-native-check#L9 "program")). To carry the program on an image, give it a `Capsule.mk` with `CAPSULE_PREBUILT_BIN` and register it as [Putting a program into an image](../sdk/capsules.md) shows.

### 3. Run and see the result

The tree has one steps file that compiles and runs this `hello.c` on a booted image: cc-test runs clang and ld.lld of `userland/nonos_llvm` inside its own process, compiles `test/hello.c`, checks the ELF and runs it against `hello.expected` ([`README.md:103`](../../../userland/nonos_llvm/README.md#L103 "hello.compile")).

```sh
tools/nonos-dev-image --with-feature nonos-capsule-cc-test
tools/nonos-drive --image target/dev/tree/target/release/qemu-dev/nonos.img \
    --out target/cc-run --steps userland/nonos_llvm/test/cc-test.steps
grep -E 'RUN|PASS|FAIL|SUMMARY' target/cc-run/serial.log
```

The steps type `cc-test` at the console and wait for its `SUMMARY` line ([`cc-test.steps:66`](../../../userland/nonos_llvm/test/cc-test.steps#L66 "cc-test")). `python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG --suite cc`, run in `tools/`, compares the records with the Linux reference ([`README.md:119`](../../../userland/nonos_llvm/README.md#L119 "--suite cc")). Until ADR 0006 is reviewed, the run steps record the errno of `posix_spawn` rather than the output of `hello` ([`README.md:96`](../../../userland/nonos_llvm/README.md#L96 "posix_spawn")).

## Python

### 1. Write

`nonos dev new hello python` makes `main.py` from the Python template, a program that counts its runs in a file ([`main.py:1`](../../../userland/nonos_dev/templates/python/main.py#L1 "runs")). Edit and save it in the Editor as for C.

### 2. Run, with no compile step

`cpython` is CPython 3.14 as one static program, a tool app of the image ([python.md](../sdk/python.md)). `tools/nonos-dev-image --rust-drive` also packs the pip wheel on a packages drive ([build-an-app.md](../../using/build-an-app.md)). The steps file runs one-liners at the console, the first [`cpython-smoke.steps:62`](../../../userland/nonos_cpython/test/cpython-smoke.steps#L62 "cpython -c"):

```sh
tools/nonos-drive --image target/dev/tree/target/release/qemu-dev/nonos.img \
    --out target/py-run --steps userland/nonos_cpython/test/cpython-smoke.steps
```

At the console the same line is `cpython -c "import sys; print(sys.version)"`. A saved script is `cpython` with its absolute path: the Terminal gives a tool its arguments and no working directory ([`tool_spawn.rs:35`](../../../userland/capsule_terminal/src/command/builtin/tool_spawn.rs#L35 "mk_tool_run")).

### 3. See the result

The output is on the Terminal and, since the capsule holds Debug, in `serial.log` ([`cpython-smoke.steps:6`](../../../userland/nonos_cpython/test/cpython-smoke.steps#L6 "Debug")); each `shot:` step leaves a screenshot in the out directory.

## Limits

- C is not compiled on the machine: `nonos dev build` makes a Rust program alone (A4.2 open), and clang on NONOS is row O-R10, open, with no booted run of `cc-test` ([os-apps.md](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R10")).
- No steps file runs a Python script from a file the Editor saved; that step is untested on a booted image. CPython row O-R5 is open.
- The Editor keeps files in RAM only, so a source written there is gone at power off.

## Check it yourself

```sh
sed -n 18,60p tools/nonos-drive
userland/nonos_llvm/test/host.sh target/cc-host
tools/nonos-native-check refuses x86_64 target/nonos_musl
grep -n 'type:' userland/nonos_cpython/test/cpython-smoke.steps
```
