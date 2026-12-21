# 11. Runtimes

A program reaches NONOS in one of two ways. A native program is built for
the `x86_64-nonos-user` target against the NONOS Rust standard library or C
library, and runs as a capsule under its own manifest. An unmodified Linux
program runs as a guest of the Linux personality, holds no capability at
all, and has each system call answered by that capsule. Each language
runtime below is one of these, with its caps fixed in its manifest. The
counts of every gated runtime live in the
[0.9.4 application rows](release/0.9.4/os-apps.md); this page names the row.
Suites booted outside a row are in [runtime suites booted](release/0.9.4/runtimes-booted.md).

## 11.1 Two ways in

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    r["Rust, C, C++, Python, JS, WASM, Zig, Go,<br/>Java, Haskell, Swift<br/>source or upstream runtime"]:::ring3
    b["built for x86_64-nonos-user<br/>nonos-std or nonos_musl"]:::ring3
    n["native capsule<br/>caps from its manifest"]:::ring3
    l["unmodified Linux ELF"]:::ring3
    p["capsule_linux<br/>sole ForeignExec holder"]:::trusted
    g["guest<br/>capability word 0"]:::ring3
    k["kernel"]:::ring0
    r -->|"cross build"| b
    b --> n
    n -->|"Mk calls, checked against its caps"| k
    l --> p
    p -->|"MkForeignSpawn, at most 1024 guests"| g
    g -->|"Linux syscall, parked"| k
    k -->|"ForeignFrame"| p
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
```

The Rust standard library on NONOS is a set of `std::sys` modules keyed on
`target_vendor = "nonos"`; what it does not back with a system call or a
service answers `Unsupported`, never a quiet success
([`common.rs:31`](../toolchain/nonos-std/sys/pal/nonos/common.rs#L31 "unsupported")).
C programs link the NONOS C library, a port of musl in `userland/nonos_musl`.
The Linux personality is the one capsule that holds `ForeignExec`
([`Capsule.mk:4`](../userland/capsule_linux/Capsule.mk#L4 "ForeignExec")), and
one supervisor holds at most 1024 guests and threads, past which a spawn is
EAGAIN ([`room.rs:33`](../src/process/foreign/room.rs#L33 "MAX_GUESTS")).
It answers some calls with a refusal on purpose, each with its Linux errno:
`process_mrelease` is EPERM
([`refused_own.rs:34`](../userland/capsule_linux/src/linux/serve/refused_own.rs#L34 "process_mrelease")).

## 11.2 Each runtime

| Language | Runtime | Ships | Caps | Row |
|---|---|---|---|---|
| Rust | `core` and `alloc` for most capsules, std on nonos-std for some | every release image | per capsule | O-R1, O-R9 |
| C | NONOS C library (musl) | every release image but `core`, inside `cpython` and `libc-test` | per capsule | O-R2 |
| C++ | libc++ on the C library | library only; test runner development | per capsule | O-R3 |
| Go | native port, `go test std` runner | development | per capsule | O-R4, O-R11 |
| Python | CPython 3.14, `cpython` tool | every release image but `core` | CoreExec, Network, IPC, Memory, FileSystem | O-R5 |
| JavaScript | QuickJS-ng, `js` tool | declared, in no image yet | CoreExec, IPC, Memory, FileSystem; ProcessSpawn and Debug optional | O-R6 |
| WASM | wasm3 0.5.0, `wasm` tool | development | CoreExec, IPC, Memory, FileSystem | O-R7 |
| Zig | std on the C library | development | per capsule | O-R8 |
| Java | OpenJDK 25 HotSpot Zero, one static PIE on the C library, `java-test` runner | development, not built here | CoreExec, IPC, Memory, FileSystem; Debug optional | O-R8 |
| Haskell | GHC 9.10.3 cross compiler, unregisterised, runtime on the C library, `haskell-test` runner | development | CoreExec, IPC, Memory, FileSystem; Debug optional | none |
| Swift | Embedded Swift 6.2.4 on the C library, `swift-embedded-test` runner | development | CoreExec, IPC, Memory, FileSystem; Debug optional | none |
| Linux programs | `capsule_linux` | every release image but `core` | guest holds none | O-L1, O-R13 |

`cpython` asks for `Network` and so reaches net.sockets and net.dns, routed
as [page 9](09-networking-and-privacy-routes.md) says
([`Capsule.mk:18`](../userland/capsule_cpython/Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")).
`js` needs no network, and asks for `ProcessSpawn` only for `os.exec`
([`Capsule.mk:25`](../userland/capsule_js/Capsule.mk#L25 "CAPSULE_OPTIONAL_CAPS")).
`cpython` ships through the tool registry that every desktop release
profile carries (all but `core`) ([`apps.rs:19`](../src/userspace/tool_capsules/apps.rs#L19 "listed_tools")).
`wasm`, the Go, Zig, Java, Haskell and Swift test runners, the C++ test
runner and the Rust std tests are development capsules, never in a release
image
([`Capsule.mk:16`](../userland/capsule_go_std/Capsule.mk#L16 "CAPSULE_DEV_ONLY")).
`js` is declared but not yet built into any image
([`Capsule.mk:7`](../userland/capsule_js/Capsule.mk#L7 "not yet")).

## 11.3 Limits

- Rust: 502 of 504 std tests pass on a booted image, 0 fail, against 511
  of 512 on Linux (row O-R1, passed). C: libc-test passes 305 of 343 against 316 for musl on
  Linux, with each gap named in row O-R2; a later image, booted on
  2026-12-16, passes 317 of 345 against 322 on Linux ([runtime suites booted](release/0.9.4/runtimes-booted.md#a-third-image-2026-12-16)).
- C++, Python, WASM, Java, Haskell and Swift have no booted upstream
  suite run yet; Go has run batches 1 to 3 of 22, the third cut short
  (row O-R4). JavaScript: the suite of QuickJS-ng, booted on 2026-12-22,
  fails one file Linux passes, `test_std.js`, where `std.popen` is
  refused a spawn ([JavaScript booted](release/0.9.4/quickjs-booted.md));
  test262 fails the same 59 tests as Linux, and ran 53 fewer until a fix
  not booted yet.
  Zig `zig-std`, booted on 2026-12-15, ran cases 0 to 314, all passing but
  2 that hung, and did not finish the run ([runtime suites booted](release/0.9.4/runtimes-booted.md)).
  The Zig compiler itself builds as an x86_64 NONOS program of 11 140 440
  bytes, with no LLVM, and has not been run on a booted image
  ([`compiler.md`](../userland/nonos_zig/compiler.md)).
- No fork: `vfork` and a named semaphore of another process are stated
  refusals in the C library, and no signal from another process reaches
  a native process (row O-R2).
- A Linux guest runs code nobody here wrote. It is held by the personality,
  not by the kernel checking each call: see
  [the Linux personality](userland/linux-personality.md).
- More: [libc](userland/libc.md), [writing an app](userland/writing-an-app.md).

## 11.4 Check it yourself

```
grep -n "REQUIRED_CAPS\|OPTIONAL_CAPS" userland/capsule_{cpython,js,wasm}/Capsule.mk
grep -ln "CAPSULE_DEV_ONLY *:= 1" userland/capsule_*/Capsule.mk
python3 tools/nonos-linux-coverage --list --needed userland/capsule_linux/abi/toolchain-calls.txt
```
