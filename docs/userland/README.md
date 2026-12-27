# Userland

Every program NONOS runs outside the kernel runs in ring 3, as a [capsule](../overview/glossary-boot-root-record.md#capsule) or as a Linux [guest](../overview/glossary-dma-pool.md#guest) of one; this section says what a capsule is, how one goes from source to a running process, and how to write and ship your own.

## Pages in this section

- [Writing an app](writing-an-app.md): a windowed app on `nonos_app_skeleton`, and its host tests, step by step on `capsule_hello`.
- [Shipping an app](shipping-an-app.md): from the crate to a signed image and a row the shell opens by name.
- [Manifests and capabilities](manifests-and-capabilities.md): the manifest format and how the capability word is fixed.
- [Signing and publisher keys](signing-and-publisher-keys.md): `capsule-sign`, the keys, the enrollment and the publishers of the market.
- [The marketplace catalogue](marketplace-catalogue.md): curated Linux apps listed with their own box, and how to add one; [how each is authenticated](marketplace-catalogue-authentication.md).
- [libc and the Rust runtimes](libc.md): `nonos_libc`, `nonos_runtime`, the SDK, the toolkit and `std`.
- [Native programs in every language](sdk/README.md): C, C++, Rust, Zig, Python, Go, JavaScript, WebAssembly, Java, Kotlin, Ruby, Perl, PHP, OCaml, Erlang and Lua: how each is built, what it is refused, and how its program goes into an image. [Runtimes and compilers](runtimes/README.md) gives the booted rows and a walk from source to a running capsule.
- [IPC services](ipc-services.md): service names, ports and message formats.
- [Design system](design-system/README.md): the shared theme colours, widgets and display scale every app screen is drawn with.
- [Agents](agents/README.md): the agent forge, building a project from its sealed tests on local models: overview, design, interfaces and operations.
- [Tide](tide/README.md): the local inference engine, `engine.tide`: overview, design, interfaces and operations.
- [The City](city/README.md): the machine drawn live from its own records, a development capsule: overview, design and operations. [The Agora](agora/README.md): building and listing an app, earning NOX for it, and the juries that keep it honest.
- [Memory and the Vault](memory/README.md): what the machine remembers, sealed to its own TPM and boot state: overview, design and operations.
- [Package drive](package-drive/README.md): a read-only toolchain or model image on a drive of its own, every 64 KiB checked: overview, design, interfaces and operations.
- [The Linux personality](linux-personality.md): which Linux calls are served, which are refused, and why.

## What a capsule is

A capsule is an ELF and three files that vouch for it, and the kernel reads the four together. The build writes the three into `nonos-data/trust/capsules/` as `<bin>.nonos_id_cert.bin`, `<bin>.manifest.bin` and `<bin>.zk_trailer.bin` ([`nonos-mk/capsule.mk:101-103`](../../nonos-mk/capsule.mk#L101-L103 "CAPSULE_BIN_NAME"), `CAPSULE_BIN_NAME`).

- The ELF is a static, position independent executable for the `x86_64-nonos-user` target, whose `vendor` is `nonos` and whose linker runs with `-nostdlib -pie` ([`userland/x86_64-nonos-user.json:4-33`](../../userland/x86_64-nonos-user.json#L4-L33 "nonos")).
- The [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) names the two public keys of the [publisher](../overview/glossary-peer-list.md#publisher), the namespaces the publisher may sign for and a ceiling on capabilities.
- The [manifest](../overview/glossary-linux-personality.md#manifest) binds the BLAKE3 hash of the ELF, its namespace, its IPC endpoints and the capabilities it asks for, signed by the publisher.
- The [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) comes from one STARK [enrollment](../overview/glossary-dma-pool.md#enrollment) of the whole capsule set.

The kernel does not take a capsule word for anything. It computes a [capability word](../overview/glossary-boot-root-record.md#capability-word) from the verified manifest. Every system call the kernel knows passes a gate, most of them a bit in that word, and every IPC send is checked against it. [Manifests and capabilities](manifests-and-capabilities.md) has the rules.

## From source to a running process

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  A[Capsule.mk] --> B[cargo build]
  B --> C[capsule-sign]
  C --> D[STARK enrollment]
  D --> E[kernel image]
  D --> F[file store]
  E --> G[spawn gate]
  F --> G
  G --> H[running process]
```

1. Declare. A capsule is declared once, in its `Capsule.mk`: slug, binary name, crate directory, handle, domain, namespace, service and reply endpoints and required capabilities, followed by an include of the shared template. The template stops the build when any of those is missing ([`nonos-mk/capsule.mk:50-76`](../../nonos-mk/capsule.mk#L50-L76 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). [Shipping an app](shipping-an-app.md) goes through every step for one app.
2. Build. The template runs `cargo build --release` for the target with `-Zbuild-std` ([`nonos-mk/capsule.mk:231-243`](../../nonos-mk/capsule.mk#L231-L243 "USERLAND_LIBC"), `USERLAND_LIBC`), building core and alloc unless `CAPSULE_BUILD_STD` names more ([`nonos-mk/capsule.mk:83`](../../nonos-mk/capsule.mk#L83 "CAPSULE_BUILD_STD"), `CAPSULE_BUILD_STD`). A capsule made from an unmodified crates.io program is built by its own rule in `mk/20-build.mk` and copied in ([`nonos-mk/capsule.mk:96`](../../nonos-mk/capsule.mk#L96 "CAPSULE_PREBUILT_BIN"), `CAPSULE_PREBUILT_BIN`).
3. Sign. The host tool `capsule-sign` issues the certificate under the [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) and signs the manifest with the publisher Ed25519 and ML-DSA-65 keys ([`nonos-mk/capsule.mk:262-307`](../../nonos-mk/capsule.mk#L262-L307 "CAPSULE_SIGN_BIN"), `CAPSULE_SIGN_BIN`). [Signing and publisher keys](signing-and-publisher-keys.md) walks through it.
4. Enroll. One run of `nonos-stark-enroll` measures every capsule and writes the [policy root](../overview/glossary-peer-list.md#policy-root) and one trailer per capsule (`mk/20-build.mk:600-605`, `NONOS_STARK_ENROLL`).
5. Ship. A capsule the kernel starts by itself is compiled into the kernel image by its [kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror), for example `PROOF_IO_ELF` in [`src/userspace/capsule_proof_io/embed.rs:22-40`](../../src/userspace/capsule_proof_io/embed.rs#L22-L40 "PROOF_IO_ELF"). A capsule installed later is read from the [file store](../overview/glossary-dma-pool.md#file-store) by the installer and reaches the kernel through `sys_capsule_load` ([`src/syscall/microkernel/capsule_load/handle.rs:32-37`](../../src/syscall/microkernel/capsule_load/handle.rs#L32-L37 "sys_capsule_load")).
6. Admit. The [spawn gate](../overview/glossary-rollback-index.md#spawn-gate), `spawn_verified_as`, checks the [boot profile](../overview/glossary-amnesic-boot.md#boot-profile), then verifies the certificate, the manifest and its signatures, the ELF hash, the target, the endpoints, the capability grant and the trailer ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:38-63`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L38-L63 "spawn_verified_as")).
7. Spawn. `finish` claims the [reply inbox](../overview/glossary-peer-list.md#reply-inbox), loads the ELF, installs the capability word, allocates the stacks, registers the service [endpoint](../overview/glossary-dma-pool.md#endpoint) and puts the process on the run queue ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:94-129`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L94-L129 "finish")).

A failure at any step stops that capsule and nothing else. A process that fails half way through step 7 is torn down with exit status -1 ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:87-88`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L87-L88 "SPAWN_FAILED"), `SPAWN_FAILED`).

## What lives under userland/

These counts were taken on 2026-12-20 by listing the top-level directories of `userland/` and the files they hold.

| Kind | How it is recognised | Count |
|---|---|---|
| Directories | top level of `userland/` | 665 |
| Crates | a top-level directory with a `Cargo.toml` | 599 |
| Capsule declarations | a directory with a `Capsule.mk` | 191 |
| Capsules the build includes | an include line in `mk/20-build.mk` | 186 |
| Driver capsules the build includes | `capsule_driver_*` among the 186 | 64 |
| Proof crates | a name ending in `_proofs` | 268 |
| Other crates | a `Cargo.toml`, neither of the two above | 175 |
| Linux userland programs | declared in `userland/linux_userland/Userland.mk` | 19 |

What the numbers hide:

- `mk/20-build.mk` includes 186 `Capsule.mk` files, the first `capsule_proof_io` ([`mk/20-build.mk:687`](../../mk/20-build.mk#L687 "capsule_proof_io")). Five declared capsules are not included, so the build does not build, sign or enroll them: `capsule_driver_bootfb`, `capsule_driver_gpio`, `capsule_driver_rtsx`, `capsule_js` and `capsule_smp_stress` (counted on 2026-12-20).
- 35 included capsules set `CAPSULE_DEV_ONLY`, `shield-vectors`, the attack suite and the language test suites among them: only a [development image](../overview/glossary-claim-epoch.md#development-image) signs and enrolls them ([`nonos-mk/capsule.mk:212-219`](../../nonos-mk/capsule.mk#L212-L219 "NONOS_DEV_CAPSULES"), `NONOS_DEV_CAPSULES`).
- Ten proof crates carry a `capsule_` prefix, `capsule_linux_proofs` among them. They are host test crates, not capsules.
- Of the 175 other crates, 173 have a `src/lib.rs`. The two that do not, `capsule_gui_proof` and `capsule_hwreport`, are programs that no `Capsule.mk` declares. Two of the libraries are test support: `linux_guests` also builds the test guests a test image enrolls ([`mk/20-build.mk:880-883`](../../mk/20-build.mk#L880-L883 "linux_guests"), `NONOS_LINUX_GUESTS`), and `i2c_proofs_libc_shim` exists for the I2C proof crates.
- 66 directories have no `Cargo.toml`. 35 of them are capsules whose program is built another way, such as `ripgrep`, installed from crates.io at a pinned version ([`mk/20-build.mk:441-452`](../../mk/20-build.mk#L441-L452 "ripgrep"), `UPSTREAM_RIPGREP_VERSION`), and the tool apps built from source in `userland/upstream-src/`. The others hold no crate of their own, such as `assets`, `linux_userland`, `upstream-src` and `vendor`, or hold crates one level down, as `sdk` and `nonos_examples` do.

The build catalogue, `tools/nix/capsules.json`, lists 205 programs: the 186 included capsules and the 19 Linux userland programs ([`mk/60-nix.mk:43`](../../mk/60-nix.mk#L43 "NONOS_CATALOGUE_CAPSULES"), `NONOS_CATALOGUE_CAPSULES`).

## The capsules by role

Grouped by the first word of their service name in the catalogue:

| Service name | Count | Examples |
|---|---|---|
| `app.*` | 29 | `app.terminal`, `app.settings`, `app.browser`, `app.linux` |
| `driver.*` | 18 | `driver.nvme0`, `driver.rtl8821ce0`, `driver.hda0` |
| `net.*` | 12 | `net.core`, `net.sockets`, `net.nym`, `net.anon` |
| `tool.*` | 11 | `tool.ripgrep`, `tool.grex`, `tool.model-fetch` |
| anything else | 27 | `vfs_pool`, `keyring`, `policy`, `compositor`, `wm` |

The system services a capsule talks to are on [IPC services](ipc-services.md). The drivers have their own section, starting at [the driver model](../drivers/README.md).

## Installed tool apps

`userland/apps.list` names the crates.io tools installed as capsules, one line per app in the form `slug bin service_port reply_port` ([`userland/apps.list:1`](../../userland/apps.list#L1 "service_port"), `service_port`).

| App | Service port | Reply port |
|---|---|---|
| `grex` | 4900 | 4901 |
| `dotenv-linter` | 4902 | 4903 |
| `pastel` | 4904 | 4905 |
| `jsonxf` | 4906 | 4907 |
| `tokei` | 4910 | 4911 |
| `huniq` | 4912 | 4913 |
| `csview` | 4914 | 4915 |
| `libc-test` | 5214 | 5215 |
| `cpython` | 5212 | 5213 |
| `ripgrep` | 4820 | 4821 |
| `sd` | 4822 | 4823 |

The first seven are built from unmodified crates.io source by one rule ([`mk/20-build.mk:566`](../../mk/20-build.mk#L566 "NONOS_TOOL_BINS"), `NONOS_TOOL_BINS`). `ripgrep` and `sd` are unmodified crates.io programs too, each with a rule of its own in `mk/20-build.mk`; `libc-test` is the conformance suite of the C library and `cpython` is CPython on it. Each is spawned with CoreExec, IPC, Memory and FileSystem and nothing else, but for `libc-test` and `cpython`, whose line of the list gives a capability word of its own, `0x15D` ([`src/userspace/tool_capsules/spec.rs:86-89`](../../src/userspace/tool_capsules/spec.rs#L86-L89 "SANDBOX_CAPS"), `SANDBOX_CAPS`; [`userland/apps.list:12`](../../userland/apps.list#L12 "cpython")). The maintainer script `tools/nonos-app` adds a tool: it makes the publisher keys of the tool with `capsule-sign keygen` (`tools/nonos-app:147`, `keygen`), appends a line to the list (`tools/nonos-app:310`, `APPS`) and rewrites the kernel tool registry (`tools/nonos-app:210`, `regen_registry`). [Writing an app](writing-an-app.md#choose-the-right-path-first) says when a program belongs here and when it needs a window of its own.

## Runtimes

Most capsules are `no_std` programs on `nonos_libc`, the userland side of the kernel ABI. Seventeen are Rust programs that use `std` through the NONOS platform layer in `toolchain/nonos-std/`. A second native runtime and an SDK are in the tree, but no capsule in this release uses them. [libc and the Rust runtimes](libc.md) says what each one does and does not do.

Unmodified Linux programs run as guests of the [Linux personality](../overview/glossary-linux-personality.md#linux-personality), a capsule that answers their system calls, and never as capsules themselves, even the twenty that are signed and enrolled like capsules. See [The Linux personality](linux-personality.md).

## See also

- [Architecture in one diagram](../overview/architecture.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [Capsule isolation](../security/capsule-isolation.md)
- [Writing a driver](../drivers/writing-a-driver.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
