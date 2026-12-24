# Shipping an app: steps 1 to 4, from Capsule.mk to the kernel mirror

The first four steps: declare the app in its `Capsule.mk`, include it in the build and the catalogues, add its Cargo feature, and embed it in the kernel mirror; part of [Shipping an app](shipping-an-app.md).

## 1. The Capsule.mk

A [capsule](../overview/glossary-boot-root-record.md#capsule) is declared once, in its `Capsule.mk`: its identity, its service and reply [endpoints](../overview/glossary-dma-pool.md#endpoint) and its [capability word](../overview/glossary-boot-root-record.md#capability-word). This is that of hello, whole:

```make
CAPSULE_SLUG             := hello
CAPSULE_HANDLE           := app.hello
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_hello
CAPSULE_BIN_NAME         := hello
CAPSULE_FEATURE          := nonos-capsule-hello
CAPSULE_NAMESPACE        := systems.nonos.app.hello
CAPSULE_SERVICE_ENDPOINT := service:4810:app.hello
CAPSULE_REPLY_ENDPOINT   := reply:4811:endpoint.app.hello.reply
# CoreExec|IPC|Memory|GraphicsDisplayQuery|GraphicsSurfaceCreate
CAPSULE_REQUIRED_CAPS    := 0x1819
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_hello

include nonos-mk/capsule.mk
```

- The template stops the build when the slug, binary, directory, handle, domain, namespace, either endpoint or the required capabilities are missing ([`nonos-mk/capsule.mk:26-52`](../../nonos-mk/capsule.mk#L26-L52 "CAPSULE_SLUG"), `CAPSULE_SLUG`).
- Left out, the optional bits default to 0x0, the target to `x86_64-nonos-user`, the version to 0.1.0 and the feature to `nonos-capsule-<slug>`; the [capability ceiling](../overview/glossary-boot-root-record.md#capability-ceiling) of the certificate defaults to required plus optional ([`nonos-mk/capsule.mk:92-110`](../../nonos-mk/capsule.mk#L92-L110 "CAPSULE_FEATURE"), `CAPSULE_FEATURE`).
- A namespace of `systems.nonos` or below it puts the capsule in the enrolled tier, any other in the [publisher](../overview/glossary-peer-list.md#publisher) tier ([`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:22-28`](../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L22-L28 "classify"), `classify`). [Signing and publisher keys](signing-and-publisher-keys.md) says what each tier means.
- Pick a service port and a reply port that no other `Capsule.mk` declares. `clashes` collects every port of every declaration and fails on a shared one ([`scripts/check_capsule_ports.py:34-41`](../../scripts/check_capsule_ports.py#L34-L41 "clashes"), `clashes`):

```sh
python3 scripts/check_capsule_ports.py
```

On 2026-12-20 it prints `capsule ports: 694 ports declared, 0 shared`.

### Choosing the capability word

Start from the five bits of hello and add one only for a call your app makes. 0x1819 is `CORE_EXEC`, `IPC`, `MEMORY`, `GRAPHICS_DISPLAY_QUERY` and `GRAPHICS_SURFACE_CREATE` ([`abi/caps.toml:18-30`](../../abi/caps.toml#L18-L30 "GRAPHICS_SURFACE_CREATE"), `GRAPHICS_SURFACE_CREATE`). Editor adds FileSystem for the files it opens and saves through vfs, 0x1859 ([`userland/capsule_text_editor/Capsule.mk:12`](../../userland/capsule_text_editor/Capsule.mk#L12 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`), because vfs answers only a sender the kernel says holds FileSystem ([`userland/capsule_vfs/src/server/fs_gate/refuse.rs:28-53`](../../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L28-L53 "CAP_FILE_SYSTEM"), `CAP_FILE_SYSTEM`). Clock adds TimeSet to set the time, 0x401819 ([`userland/capsule_clock/Capsule.mk:12`](../../userland/capsule_clock/Capsule.mk#L12 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). [Capabilities](../abi/capabilities.md) lists every bit.

- Keep Debug, 0x100, optional, as hello does. `serial_debug_cap` adds it to what the spawn site offers only in a kernel built with `capsule-serial-debug` ([`src/capabilities/serial_debug.rs:41-50`](../../src/capabilities/serial_debug.rs#L41-L50 "serial_debug_cap"), `serial_debug_cap`), which the hardened and airgapped [build profiles](../overview/glossary-boot-root-record.md#build-profile) leave out.
- The kernel installs the required bits plus the optional bits the spawn site grants ([`src/security/capsule_manifest/verify/caps_bits.rs:45-47`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45-L47 "install_caps"), `install_caps`), and refuses an offer wider than the [manifest](../overview/glossary-linux-personality.md#manifest) with `GrantOutsideManifest` ([`src/security/capsule_manifest/verify/caps.rs:40-43`](../../src/security/capsule_manifest/verify/caps.rs#L40-L43 "GrantOutsideManifest"), `check_grant`).
- Signing refuses DeviceSecret in any capsule but `prove`, in make (`nonos-mk/capsule.mk:255-256`, `check_device_secret_cap`) and in the seal ([`tools/nonos_seal/capsules.py:117`](../../tools/nonos_seal/capsules.py#L117 "check_device_secret_cap"), `check_device_secret_cap`).

The capability audit holds each bit to a call the code makes ([`scripts/cap_audit.py:20-26`](../../scripts/cap_audit.py#L20-L26 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`), and the static checks run it with `--strict` ([`nonos-ci/run-static-checks.sh:4801-4806`](../../nonos-ci/run-static-checks.sh#L4801-L4806 "forbidden_import_hits"), `cap_audit_out`). Run it on your capsule alone:

```sh
python3 scripts/cap_audit.py --capsule hello --markdown
```

For hello it finds a use of each of the five required bits, marks Debug as diagnostic, and lists GraphicsSurfaceMap to review, because a toolkit file hello links calls `mk_surface_attach`. [Manifests and capabilities](manifests-and-capabilities.md) has the rules behind the word.

## 2. The include line and the catalogues

hello is built because `mk/20-build.mk` includes its declaration, between `capsule_linux` and `capsule_gui_demo` ([`mk/20-build.mk:756`](../../mk/20-build.mk#L756 "capsule_hello"), `capsule_hello`). Without the line nothing builds, signs or enrolls the capsule. With it the template gives the capsule its make targets, among them `nonos-mk-<slug>`, which builds the ELF, and `nonos-mk-<slug>-sign` ([`nonos-mk/capsule.mk:216-218`](../../nonos-mk/capsule.mk#L216-L218 "NONOS_CAPSULE_RULES"), `NONOS_CAPSULE_RULES`).

Then regenerate two committed files:

```sh
python3 tools/nix/catalogues.py
python3 tools/nix/inputs.py
```

Not tested in this release.

- `catalogues.py` asks make what the declarations say and rewrites `tools/nix/capsules.json` and `tools/nix/store.json` from it, and the flake `catalogues` check fails while either is stale ([`tools/nix/checks.nix:490-498`](../../tools/nix/checks.nix#L490-L498 "catalogues"), `catalogues`). The flake builds and the seal signs only what `capsules.json` lists ([`tools/nonos_seal/capsules.py:64-66`](../../tools/nonos_seal/capsules.py#L64-L66 "catalogue"), `catalogue`).
- `inputs.py` rewrites `tools/nix/inputs.json`, which changes with every new crate root, path dependency, `#[path]` or `include_bytes!`; the new crate and the four `include_bytes!` of the kernel mirror below are such changes ([`tools/nix/checks.nix:303-306`](../../tools/nix/checks.nix#L303-L306 "inputs"), `inputs`).

## 3. The Cargo feature and the profile

The kernel embeds the capsule only when its feature is on. hello is `nonos-capsule-hello = []` (`Cargo.toml:186`). Its name must equal `CAPSULE_FEATURE` in the declaration.

The feature then goes into a feature set. The hello feature is in `microkernel-full-gui` (`Cargo.toml:1163-1215`). Only the standard, server, hardened and airgapped build profiles build that set; the qemu and dev profiles build `microkernel-desktop-gui` instead, so they carry no hello ([`tools/nix/config.nix:109-184`](../../tools/nix/config.nix#L109-L184 "profiles"), `profiles`). An offline app every desktop image should carry goes into `microkernel-desktop-offline`, beside `nonos-capsule-calculator` (`Cargo.toml:1060-1111`). An app that goes online belongs in `microkernel-desktop-base`, beside `nonos-capsule-browser` (`Cargo.toml:1115-1130`). It also goes into `networkFeatures`, so the airgapped image leaves it out ([`tools/nix/config.nix:50-67`](../../tools/nix/config.nix#L50-L67 "networkFeatures"), `networkFeatures`). [Profiles](../build/profiles.md) explains the sets.

## 4. The kernel mirror

The mirror is a directory with four files, named in the declaration as `CAPSULE_KERNEL_MIRROR` ([`userland/capsule_hello/Capsule.mk:15`](../../userland/capsule_hello/Capsule.mk#L15 "CAPSULE_KERNEL_MIRROR"), `CAPSULE_KERNEL_MIRROR`), and declared as a module in `src/userspace/apps.rs` ([`src/userspace/apps.rs:36-37`](../../src/userspace/apps.rs#L36-L37 "capsule_hello"), `capsule_hello`).

- `embed.rs` includes the ELF from the crate `target/` directory and the certificate, manifest and [trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) from the [trust set](../overview/glossary-stark-proof.md#trust-set), behind the feature, as `HELLO_ELF` and its neighbours, and empty slices without it ([`src/userspace/capsule_hello/embed.rs:22-52`](../../src/userspace/capsule_hello/embed.rs#L22-L52 "HELLO_ELF"), `HELLO_ELF`).
- `spawn.rs` names the service and reply endpoints again, `SERVICE_PORT` 4810 and `REPLY_PORT` 4811, which must match the declaration ([`src/userspace/capsule_hello/spawn.rs:34-38`](../../src/userspace/capsule_hello/spawn.rs#L34-L38 "REPLY_PORT"), `SERVICE_PORT`). Its `requested_caps` are the five required bits and `serial_debug_cap()` ([`src/userspace/capsule_hello/spawn.rs:55-60`](../../src/userspace/capsule_hello/spawn.rs#L55-L60 "serial_debug_cap"), `requested_caps`), and it hands the spec to the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) through `spawn_verified` ([`src/userspace/capsule_hello/spawn.rs:58`](../../src/userspace/capsule_hello/spawn.rs#L58 "spawn_verified"), `spawn_verified`).
- `state.rs` holds the capsule lifecycle state, and `mod.rs` exports `spawn_hello_capsule` and `shared_state` ([`src/userspace/capsule_hello/mod.rs:25`](../../src/userspace/capsule_hello/mod.rs#L25 "shared_state"), `shared_state`).

`check_mirror_caps.py` evaluates the `requested_caps` of every mirror against its declaration ([`scripts/check_mirror_caps.py:22-35`](../../scripts/check_mirror_caps.py#L22-L35 "requested_caps"), `requested_caps`):

```sh
python3 scripts/check_mirror_caps.py
```

On 2026-12-20 it prints `mirror caps: 157 grants checked, 0 wider than their manifest, 0 READMEs quoting another mask`. It also fails on a capsule `README.md` that quotes a mask other than those of the declaration.

A plain `make` on a tree where a capsule the profile ships has no certificate, manifest or trailer yet builds no kernel, and writes a note naming the capsule in its place ([`tools/nix/artifacts.nix:28-30`](../../tools/nix/artifacts.nix#L28-L30 "kernelNote"), `kernelNote`). The seal writes those three files; step 7 covers it.
