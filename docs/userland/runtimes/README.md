# Languages, compilers and runtimes

This section is the developer guide to writing, compiling and running code on NONOS, one language at a time. A program is native when it runs as a NONOS process over the NONOS C library (`userland/nonos_musl`) or the Rust standard library of NONOS (`toolchain/nonos-std`) and makes no Linux system call; every other program runs as a guest of the Linux personality. No language here has a passed 0.9.4 row: three rows carry a booted figure, and the others are in the tree, not yet gated.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    SRC[source file]:::ring3
    CC[nonos-cc and the language drivers]:::ring3
    LIBC[NONOS C library]:::ring3
    STD[nonos-std]:::ring3
    PIE[static PIE]:::ring3
    CHK[nonos-native-check]:::trusted
    TRAP[a Linux trap of its own]:::refused
    SEAL[development seal]:::trusted
    KERN[kernel MkProcSpawn]:::ring0
    LNX[Linux personality]:::ring3
    GUEST[Linux program]:::ring3
    SRC -->|compiled on the build machine| CC
    LIBC -->|libc.a and crt objects| CC
    STD -->|Rust std backends| PIE
    CC -->|links| PIE
    PIE -->|program bytes| CHK
    CHK -->|trap outside the C library| TRAP
    CHK -->|native| SEAL
    SEAL -->|signed capsule| KERN
    GUEST -->|Linux calls| LNX
    LNX -->|served or refused| KERN
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## Native, and what it means

- **The C library is the only door.** musl 1.2.6 has its Linux system-call layer replaced: each Linux-numbered call is a function call to `__nonos_syscall`, which answers from NONOS calls and services or refuses with a fixed errno ([`build.sh:23`](../../../userland/nonos_musl/build.sh#L23 "VER"), [`syscall_arch.h:10`](../../../userland/nonos_musl/overlay/arch/x86_64/syscall_arch.h#L10 "__nonos_syscall")). Every interpreter and compiled language below except Rust std and Go is built on it.
- **One program shape.** `nonos-cc` links one static PIE with relative relocations only and refuses `-shared`, as NONOS has no dynamic loader ([`nonos-cc.in:11`](../../../userland/nonos_musl/nonos-cc.in#L11 "-shared"), [`nonos-cc.in:33`](../../../userland/nonos_musl/nonos-cc.in#L33 "static-pie")).
- **Checked, not assumed.** `tools/nonos-native-check` disassembles a program on the build machine and refuses any trap that is not, instruction for instruction, the function of that name in the C library ([`nonos-native-check:10`](../../../tools/nonos-native-check#L10 "program")). With `--pins` it writes the address of each trap it held, which `nonos-native-check pins` adds to the stripped program as a note ([`nonos-native-check:12`](../../../tools/nonos-native-check#L12 "pins")).
- **Rust std and Go have their own system layers.** `toolchain/nonos-std` traps from Rust directly ([rust.md](../sdk/rust.md)); the Go port adds `GOOS=nonos` with its own runtime ([`README.md:3`](../../../userland/nonos_go/README.md#L3 "GOOS=nonos")).
- **A Linux guest is not native.** A program built for Linux runs under `userland/capsule_linux`, whose served and refused calls are on [the Linux personality](../linux-personality.md). The musl-hosted rustc that `nonos dev build` runs from `/pkg` is such a guest ([`build.rs:36`](../../../userland/nonos_dev/src/build.rs#L36 "TOOLCHAIN_BIN")).
- **Development only.** A capsule with `CAPSULE_DEV_ONLY` goes on `NONOS_DEV_CAPSULES`: only the seal of a development image signs it, and no release image carries it ([`capsule.mk:215`](../../../nonos-mk/capsule.mk#L215 "NONOS_DEV_CAPSULES")).

## The languages

Row figures are copied from [os-apps.md](../../release/0.9.4/os-apps.md#runtimes-and-compilers) rows O-R1 to O-R11. "Dev" is yes when the test capsule sets `CAPSULE_DEV_ONLY := 1`.

| Language | Port | Test capsule | Dev | 0.9.4 row: status, booted figure |
|---|---|---|---|---|
| C | `userland/nonos_musl` | `libc-test` | no | [O-R2](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R2") open; booted: total 343, pass 305, fail 27, crash 4, timeout 2, skip 5 |
| C++ | `userland/nonos_libcxx` | `libcxx-test` | yes | [O-R3](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R3") open; 1521 tests linked, not yet run booted |
| clang and ld.lld | `userland/nonos_llvm` | `cc-test` | yes | [O-R10](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R10") open; no booted figure |
| Rust std | `toolchain/nonos-std` | `std-tests` | yes | [O-R1](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R1") built; A1: 498 of 504 booted, 511 of 512 on Linux |
| rustc and cargo | `userland/nonos_rustc` | `rustc-test` | yes | [O-R9](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R9") open; no booted figure |
| Go | `userland/nonos_go` | `go-proof`, `go-tests`, `go-std` | yes | [O-R4](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R4") open; batches 1-3 of 22: 4,795 tests pass, 13 fail, 216 skip |
| Zig | `userland/nonos_zig` | `zig-test`, `zig-std` | yes | [O-R8](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R8") open; no booted figure |
| Swift (Embedded) | `userland/nonos_swift` | `swift-embedded-test` | yes | no row |
| Haskell | `userland/nonos_haskell` | `haskell-test` | yes | no row |
| OCaml | `userland/nonos_ocaml` | `ocaml-test` | yes | no row |
| Dart | `userland/nonos_dart` | none | n/a | no row |
| Python | `userland/nonos_cpython` | `cpython`, regrtest steps | no | [O-R5](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R5") open; no booted figure |
| JavaScript | `userland/nonos_js`, `capsule_js` declared | `test262` | yes | [O-R6](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R6") open; no booted figure |
| WebAssembly | `userland/nonos_wasm` | `wasm`, `wasm-spec` | yes | [O-R7](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R7") open; no booted figure |
| Node.js | `userland/nonos_node` | none; no `node` built | n/a | O-R6 open; no booted figure |
| Java | `userland/nonos_java` | `java-test` | yes | O-R8 open; no booted figure |
| Kotlin | `userland/nonos_kotlin` | `java-test kotlin` | yes | no row |
| Ruby | `userland/nonos_ruby` | `ruby-test` | yes | O-R8 open; no booted figure |
| Perl | `userland/nonos_perl` | `perl-test` | yes | no row |
| PHP | `userland/nonos_php` | `php-test` | yes | no row |
| Lua | `userland/nonos_lua` | `lua-test` | yes | no row |
| Erlang | `userland/nonos_erlang` | `erlang-test` | yes | no row |
| Elixir | `userland/nonos_elixir` | `elixir-test` | yes | no row |
| R | `userland/nonos_r` | `r-test` | yes | no row |
| C# (.NET) | `userland/nonos_dotnet` | none; a probe, not native | n/a | no row |

The slugs and flags are in each `Capsule.mk`, for example [`capsule_libc_test/Capsule.mk:13`](../../../userland/capsule_libc_test/Capsule.mk#L13 "CAPSULE_SLUG"), which sets no `CAPSULE_DEV_ONLY`, and [`capsule_cc_test/Capsule.mk:16`](../../../userland/capsule_cc_test/Capsule.mk#L16 "CAPSULE_DEV_ONLY"). `cpython` is a tool app that `userland/apps.list` names ([`apps.list:12`](../../../userland/apps.list#L12 "cpython")); `js` is declared and not yet included from `mk/20-build.mk` ([`Capsule.mk:8`](../../../userland/capsule_js/Capsule.mk#L8 "mk/20-build.mk")).

### Booted pass rates

Only O-R1 and O-R2 give a booted pass count over a complete run; the rate is pass divided by total, from the figures above. O-R4 covers 3 of 22 batches and is left out.

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'xyChart': {'plotColorPalette': '#555555'}}}}%%
xychart-beta
    title "Booted pass rate, percent"
    x-axis ["O-R1 Rust std", "O-R2 libc-test"]
    y-axis "pass of total, percent" 0 --> 100
    bar [98.8, 88.9]
```

## Pages in this section

- [Compiled languages](compiled.md): C and C++, clang and ld.lld, Rust, rustc and cargo, Go, Zig, Swift, Haskell, OCaml and Dart.
- [Interpreted languages and virtual machines](interpreted.md): Python, JavaScript, WebAssembly, Node.js, Java and Kotlin, Ruby, Perl, PHP, Lua, Erlang and Elixir, R and .NET.
- [Write, compile and run](write-compile-run.md): one C program and one Python program, from the editor to a booted image.

The per-language SDK pages, with hello world, the refusals of each runtime and its path into an image, are in [Native programs in every language](../sdk/README.md); [Putting a program into an image](../sdk/capsules.md) covers the `Capsule.mk` and the registration of a tool.

## Limits

- No runtime row is passed. O-R1 is built with A1 failing; O-R2 to O-R11 are open ([os-apps.md](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R1")).
- Nothing runs code written at run time, loads a shared object or forks: the limits every language shares are on [the SDK index](../sdk/README.md#what-no-language-is-served).
- Every runtime on aarch64 is row O-R14, open ([os-apps.md](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R14")).

## Check it yourself

```sh
bash userland/nonos_musl/build.sh target/nonos_musl
tools/nonos-native-check refuses x86_64 target/nonos_musl
grep -l 'CAPSULE_DEV_ONLY' userland/capsule_*/Capsule.mk
grep -n 'O-R' docs/release/0.9.4/os-apps.md
```
