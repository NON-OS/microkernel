# Putting a program into an image

This page is for a developer who has a native program built by one of the language pages and wants a NONOS image to carry it and start it. Every program reaches the image the same way, whatever its language: as a capsule with a `Capsule.mk`, a capability word, a signature and a place in the kernel tool registry. The example is `zig-test` (`userland/capsule_zig_test`), the pattern every language test capsule follows. A windowed app takes the longer path of [Shipping an app](../shipping-an-app.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    prog[built program] -->|CAPSULE_PREBUILT_BIN| mk[Capsule.mk]
    mk -->|include line| build[mk/20-build.mk]
    build -->|catalogues.py| cat[capsules.json]
    cat -->|development seal| seal[signed and enrolled]
    seal -->|Cargo feature| kernel[tool registry]
    kernel -->|Terminal name| run[running capsule]
```

## 1. The Capsule.mk

A program the language build already made is named by `CAPSULE_PREBUILT_BIN`, and the make rule under the include builds it when it is missing ([`userland/capsule_zig_test/Capsule.mk:35`](../../../userland/capsule_zig_test/Capsule.mk#L35 "CAPSULE_PREBUILT_BIN"), the rule at [`userland/capsule_zig_test/Capsule.mk:47-52`](../../../userland/capsule_zig_test/Capsule.mk#L47-L52 "nonos-zig")). The other lines name the capsule:

| Variable | zig-test | What it is |
|---|---|---|
| `CAPSULE_DEV_ONLY` | `1` | a development test: only a development seal signs it |
| `CAPSULE_SLUG`, `CAPSULE_HANDLE`, `CAPSULE_BIN_NAME` | `zig-test` | the name in the build, in the registry and of the program |
| `CAPSULE_NAMESPACE` | `systems.nonos.tool.zig-test` | the namespace the certificate allows |
| `CAPSULE_SERVICE_ENDPOINT`, `CAPSULE_REPLY_ENDPOINT` | ports 5224 and 5225 | its IPC endpoints |
| `CAPSULE_REQUIRED_CAPS`, `CAPSULE_OPTIONAL_CAPS`, `CAPSULE_CAPS_CEILING` | `0x59`, `0x100`, `0x159` | the capability word, below |
| `CAPSULE_FEATURE` | `nonos-capsule-zig-test` | the Cargo feature that puts it in the kernel |
| `CAPSULE_IPC_PEERS` | `vfs_pool` | the services it may send to |

The declarations are at [`userland/capsule_zig_test/Capsule.mk:12-38`](../../../userland/capsule_zig_test/Capsule.mk#L12-L38 "CAPSULE_DEV_ONLY"). The shared template stops the build when a required variable is missing ([`nonos-mk/capsule.mk:50-51`](../../../nonos-mk/capsule.mk#L50-L51 "CAPSULE_REQUIRED_CAPS")) and takes the ceiling as required or optional when none is given ([`nonos-mk/capsule.mk:72`](../../../nonos-mk/capsule.mk#L72 "_NONOS_CAPSULE_CAPS_CEILING")). Ports must be free: `scripts/check_capsule_ports.py` refuses a port two capsules share.

Eight more lines are for the person who chooses what an image carries, and `make menu` shows them. No build reads them ([`nonos-mk/capsule.mk:411-418`](../../../nonos-mk/capsule.mk#L411-L418 "CAPSULE_SUMMARY")):

| Variable | What it says |
|---|---|
| `CAPSULE_LABEL` | its name for a person, such as `Files`, which no other capsule has |
| `CAPSULE_SUMMARY` | one sentence of at most 51 characters: what a person gets from it |
| `CAPSULE_WITHOUT` | what is lost without it, as `no window would open`, for a service that others need |
| `CAPSULE_KIND` | `app`, `ai`, `tool`, `runtime` or `test`, where the group does not follow from the rest |
| `CAPSULE_NEEDS` | the services it cannot work without; `a\|b` is either; a class such as `display`, `disk` or `nic` is any driver of it |
| `CAPSULE_WANTS` | the services it does less without |
| `CAPSULE_PROVIDES` | the class a driver belongs to, or a service it gives beyond its own endpoint |
| `CAPSULE_IDLE_BESIDE` | the component beside which the kernel never starts it |

A capsule without a summary, or with a need that nothing in the tree gives, fails the suite of `tools/nonos_config`. A capsule for one processor alone names it in `CAPSULE_ARCH`; the menu chooses images for x86_64 and does not offer one for another.

## 2. The capability word

The kernel computes the word from the verified manifest and checks every call against it. The bits a language program asks for most ([`src/capabilities/types/defs.rs:20-28`](../../../src/capabilities/types/defs.rs#L20-L28 "CoreExec")):

| Bit | Name | Asked for by |
|---|---|---|
| `0x1` | CoreExec | every program |
| `0x4` | Network | a program that opens sockets; needs `net.sockets` and `net.dns` among its peers |
| `0x8` | IPC | every program that reaches a service, files included |
| `0x10` | Memory | every program with a heap |
| `0x40` | FileSystem | a program that reads or writes files through `vfs_pool` |
| `0x100` | Debug | optional: output on the serial console too |
| `0x100000000000` | ProcessSpawn | a program that starts another ([`src/capabilities/types/defs.rs:84`](../../../src/capabilities/types/defs.rs#L84 "ProcessSpawn")) |

The language test tools that the Terminal starts by name ask for `0x59`, CoreExec, IPC, Memory and FileSystem, with Debug optional, as [`userland/capsule_lua_test/Capsule.mk:26`](../../../userland/capsule_lua_test/Capsule.mk#L26 "CAPSULE_REQUIRED_CAPS") does. Not every test capsule stops there. `libc-test` and `cpython` add Network, `0x5D` ([`userland/capsule_libc_test/Capsule.mk:23`](../../../userland/capsule_libc_test/Capsule.mk#L23 "0x5D"), [`userland/capsule_cpython/Capsule.mk:18`](../../../userland/capsule_cpython/Capsule.mk#L18 "0x5D")); `std-tests` and `wasm-spec` add ProcessSpawn, `0x100000000059` ([`userland/capsule_std_tests/Capsule.mk:27`](../../../userland/capsule_std_tests/Capsule.mk#L27 "0x100000000059"), [`userland/capsule_wasm_spec/Capsule.mk:23`](../../../userland/capsule_wasm_spec/Capsule.mk#L23 "0x100000000059")); `go-tests` adds both, `0x10000000005D` ([`userland/capsule_go_tests/Capsule.mk:40`](../../../userland/capsule_go_tests/Capsule.mk#L40 "0x10000000005D")). Ask for no bit without a written reason in the `Capsule.mk`, and give a capsule that faces the network no file access. [Manifests and capabilities](../manifests-and-capabilities.md) has the full rules.

## 3. The include line and the catalogue

An include line in `mk/20-build.mk` makes the build see the capsule ([`mk/20-build.mk:696`](../../../mk/20-build.mk#L696 "capsule_zig_test")). A capsule with `CAPSULE_DEV_ONLY` goes on `NONOS_DEV_CAPSULES` instead of the verified list, which no make lane signs or enrolls ([`nonos-mk/capsule.mk:204-211`](../../../nonos-mk/capsule.mk#L204-L211 "NONOS_DEV_CAPSULES")). `python3 tools/nix/catalogues.py` then writes it into `tools/nix/capsules.json` with `dev_only` set, and `python3 tools/nix/inputs.py` records any new file the build reads. The Nix build of the program is a derivation in `tools/nix/capsules.nix` ([`tools/nix/capsules.nix:544-560`](../../../tools/nix/capsules.nix#L544-L560 "nonos-upstream-zig-test")). The `upstream` set of the same file names that derivation ([`tools/nix/capsules.nix:881`](../../../tools/nix/capsules.nix#L881 "zig-test = zigTest")), and the flake builds each entry of the set as `upstream-<name>` ([`tools/nix/default.nix:156`](../../../tools/nix/default.nix#L156 "capsules.upstream")).

A capsule that does not build for every user target takes a row in `nonos-ci/arch-reach/capsules.txt` with the target and the reason; zig-test has one for riscv64, where the NONOS C library has no system-call overlay ([`nonos-ci/arch-reach/capsules.txt:109-112`](../../../nonos-ci/arch-reach/capsules.txt#L109-L112 "userland/capsule_zig_test")). A capsule without a row must build for each target.

`python3 tools/doc_ref/doc_ref.py` then regenerates the reference pages that list the capsule: its row in the capsule reference ([`docs/reference/capsules-s-z.md:39`](../../reference/capsules-s-z.md#capsules-s-to-z "capsule_zig_test")) and its Terminal command ([`docs/reference/shell.md:166`](../../reference/shell.md#tools "zig-test")). `doc_ref.py --check` fails while either page differs from its source.

## 4. Signing for a development image

A development image needs no real key. `tools/nonos-dev-image` makes a copy of the tree with throwaway keys and seals it; `--with-feature` adds the Cargo feature of the capsule to that image alone ([`tools/nonos_dev_image/cli.py:25-26`](../../../tools/nonos_dev_image/cli.py#L25-L26 "--with-feature")). Its seal signs and enrolls the capsules the catalogue marks `dev_only`, which any other seal leaves out ([`tools/nonos_seal/capsules.py:39-42`](../../../tools/nonos_seal/capsules.py#L39-L42 "DEVELOPMENT"), [`tools/nonos_seal/capsules.py:66`](../../../tools/nonos_seal/capsules.py#L66 "dev_only")). The flake refuses a development tool feature in any image whose loader is not the development one ([`tools/nix/config.nix:357-366`](../../../tools/nix/config.nix#L357-L366 "nonos-capsule-zig-test")).

A capsule for a release image is signed with publisher keys by the release signer; [Signing and publisher keys](../signing-and-publisher-keys.md) covers that path.

## 5. Registration in the kernel

A tool capsule is embedded and named by the kernel under its feature. For zig-test each of these names it:

| Place | What it adds |
|---|---|
| [`Cargo.toml:163`](../../../Cargo.toml#L163 "nonos-capsule-zig-test") | the feature |
| [`src/userspace/tool_capsules/dev_tools.rs:53-62`](../../../src/userspace/tool_capsules/dev_tools.rs#L53-L62 "tool.zig-test") | the embedded program, its ports and its capabilities |
| [`src/userspace/tool_capsules/mod.rs:16`](../../../src/userspace/tool_capsules/mod.rs#L16 "nonos-capsule-zig-test"), [`src/userspace/tool_capsules/spec.rs:16`](../../../src/userspace/tool_capsules/spec.rs#L16 "nonos-capsule-zig-test") and [`src/userspace/tool_capsules/spec.rs:70`](../../../src/userspace/tool_capsules/spec.rs#L70 "nonos-capsule-zig-test") | the feature in the `cfg` lists of the module, of the spawn spec and of the sandbox capability set |
| [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs:76-77`](../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs#L76-L77 "tool.zig-test") | the service name and namespace among the development apps |
| [`src/services/registry/system_names.txt:462`](../../../src/services/registry/system_names.txt#L462 "tool.zig-test") | the service name, and the reply endpoint at line 347 |
| [`userland/capsule_terminal/src/command/builtin/tool.rs:50`](../../../userland/capsule_terminal/src/command/builtin/tool.rs#L50 "zig-test") | the Terminal command that starts it |
| [`userland/capsule_terminal/src/command/builtin/help_usage/tools.rs:49`](../../../userland/capsule_terminal/src/command/builtin/help_usage/tools.rs#L49 "zig-test") | its line in the Terminal help |
| [`userland/kernel_proofs/src/dev_serial/world.rs:23-26`](../../../userland/kernel_proofs/src/dev_serial/world.rs#L23-L26 "tool.zig-test") | the name among the test tools of the proof crate, whose test asserts that the development tools a kernel builds are exactly these and `tool.wasm` ([`userland/kernel_proofs/src/dev_serial/tests.rs:16-19`](../../../userland/kernel_proofs/src/dev_serial/tests.rs#L16-L19 "TEST_TOOLS")) |

The lists in `mod.rs` and `spec.rs` are `cfg(any(...))` lists, and a new capsule takes an entry in every one of them. A new test tool also takes an entry in `TEST_TOOLS` and a larger array length there, or the proof crate fails.

## 6. Running it

On the booted development image the Terminal starts the capsule by its name: `zig-test`. A steps file drives the same run for `tools/nonos-drive`, the first boot, the passphrase and the command, and the boot lane reads the result lines from the serial console ([`userland/nonos_zig/test/zig-test.steps:1-8`](../../../userland/nonos_zig/test/zig-test.steps#L1-L8 "nonos-capsule-zig-test")). No such run of a language capsule is recorded as a pass; [the index](README.md#what-built-means-here) says which booted runs are recorded.
