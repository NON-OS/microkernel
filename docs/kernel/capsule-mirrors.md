# Capsule mirrors

How the kernel embeds a capsule image and starts it at boot, the pattern every `*_capsule` folder under `src/hardware` and every `capsule_*` folder under `src/userspace` follows; part of [The kernel](README.md).

## Parts

- This page: the pattern, once, with the files that group the mirrors.
- [Driver mirrors](capsule-mirrors-drivers.md): one row per driver mirror, with its feature, capabilities and spawn condition.
- [Service mirrors](capsule-mirrors-services.md): one row per service, application and development mirror.
- [The virtio-net mirror](capsule-mirrors-virtio-net.md): the one mirror that also carries a kernel client.
- [Hardware mirrors](capsule-mirrors-hardware.md): the audio server, display, wired card, USB host, SPI and USB class mirrors, with their signed IPC peers.
- [Network mirrors](capsule-mirrors-net.md): `net.core`, the split stack services, the onion transports, sockets and the lab raw sockets.
- [Platform service mirrors](capsule-mirrors-platform.md): policy, the display core, the boot splash, attestation, NOX settlement, Shield, sd and the prover.
- [Application mirrors](capsule-mirrors-apps.md): the desktop applications and their extra windows.

## The files of a mirror

A mirror is the kernel side of one ring 3 capsule. The Bluetooth mirror shows the usual shape: `mod.rs` declares `embed`, `spawn` and `state` and re-exports the spawn function and `shared_state` ([`src/hardware/bt_usb_capsule/mod.rs:22-27`](../../src/hardware/bt_usb_capsule/mod.rs#L22-L27 "shared_state")). The mirror drives no device itself; its folder note says the capsule reaches its controller through `driver.xhci0` ([`src/hardware/bt_usb_capsule/mod.rs:17-20`](../../src/hardware/bt_usb_capsule/mod.rs#L17-L20 "driver.xhci0")).

| File | What it holds |
|---|---|
| `embed.rs` | The ELF and the three trust pieces, each behind the Cargo feature of the capsule ([`src/hardware/bt_usb_capsule/embed.rs:21-38`](../../src/hardware/bt_usb_capsule/embed.rs#L21-L38 "nonos-capsule-driver-bt-usb")). |
| `spawn.rs` | The service name, ports and the requested capability word, and one call into the verified spawn path ([`src/hardware/bt_usb_capsule/spawn.rs:35-73`](../../src/hardware/bt_usb_capsule/spawn.rs#L35-L73 "spawn_driver_bt_usb_capsule")). |
| `state.rs` | A static `CapsuleState` that `set_alive` marks with the new pid ([`src/hardware/bt_usb_capsule/state.rs:23-31`](../../src/hardware/bt_usb_capsule/state.rs#L23-L31 "CapsuleState")). |
| `endpoint.rs` | Only in a block driver mirror: its reply inbox and its row on the block wire ([`src/hardware/buslogic_capsule/endpoint.rs:21-36`](../../src/hardware/buslogic_capsule/endpoint.rs#L21-L36 "ENDPOINT")). |

## Embedding the image and its trust pieces

With the feature on, `embed.rs` holds four `Piece` constants: the ELF through `capsule_elf!`, and the ID certificate, the signed manifest and the attestation trailer through `capsule_trust!` with the piece names `nonos_id_cert`, `manifest` and `zk_trailer` ([`src/hardware/bt_usb_capsule/embed.rs:22-38`](../../src/hardware/bt_usb_capsule/embed.rs#L22-L38 "zk_trailer")). Without the feature each constant is an empty slice ([`src/hardware/bt_usb_capsule/embed.rs:51-61`](../../src/hardware/bt_usb_capsule/embed.rs#L51-L61 "DRIVER_BT_USB_ELF")).

A `Piece` is a `&'static [u8]` compiled in by default, and a linked blob when the kernel is built with `nonos-capsule-blobs` ([`src/kernel_core/capsule_piece.rs:24-29`](../../src/kernel_core/capsule_piece.rs#L24-L29 "Piece")). Compiled in, `capsule_elf!` is `include_bytes!` of the release binary built for `NONOS_USER_TARGET` ([`src/kernel_core/capsule_piece.rs:35-38`](../../src/kernel_core/capsule_piece.rs#L35-L38 "include_bytes")), and `capsule_trust!` reads `capsules/<stem>.<piece>.bin` from the baked trust set ([`src/kernel_core/capsule_piece.rs:53-56`](../../src/kernel_core/capsule_piece.rs#L53-L56 "baked_trust")). Linked, both macros name the piece through `capsule_link!` instead ([`src/kernel_core/capsule_piece.rs:43-46`](../../src/kernel_core/capsule_piece.rs#L43-L46 "capsule_link")).

A compile time assertion stops a build that turns the feature on with any of the four pieces empty, outside the blob build ([`src/hardware/bt_usb_capsule/embed.rs:41-49`](../../src/hardware/bt_usb_capsule/embed.rs#L41-L49 "assert")).

## The spawn request

Each `spawn.rs` sets five constants: the service name, the service port, the reply inbox name, the reply port and the target triple from `NONOS_USER_TARGET` ([`src/hardware/bt_usb_capsule/spawn.rs:35-39`](../../src/hardware/bt_usb_capsule/spawn.rs#L35-L39 "TARGET_TRIPLE")). The reply port is the service port plus 1 in every mirror these pages list; for the Bluetooth driver they are 4342 and 4343 ([`src/hardware/bt_usb_capsule/spawn.rs:36-38`](../../src/hardware/bt_usb_capsule/spawn.rs#L36-L38 "REPLY_PORT")). A block driver mirror takes its reply inbox from `endpoint.rs` ([`src/hardware/buslogic_capsule/spawn.rs:25`](../../src/hardware/buslogic_capsule/spawn.rs#L25 "REPLY_INBOX")).

The spawn function then does four things:

1. It decodes `BAKED_TRUST_ANCHOR_POLICY` and maps a decode failure to `NonosIdCertRejected(TrustAnchorPolicy)` ([`src/hardware/bt_usb_capsule/spawn.rs:42-43`](../../src/hardware/bt_usb_capsule/spawn.rs#L42-L43 "TrustAnchorPolicy")).
2. It fills a `CapsuleSpecVerified`: names and ports, the four pieces, the target triple, `requested_caps` and a `debug_tag` ([`src/kernel_core/process_spawn/capsule_spawn/spec.rs:37-53`](../../src/kernel_core/process_spawn/capsule_spawn/spec.rs#L37-L53 "CapsuleSpecVerified")).
3. It calls `spawn_verified` with no clock value ([`src/hardware/bt_usb_capsule/spawn.rs:70`](../../src/hardware/bt_usb_capsule/spawn.rs#L70 "spawn_verified")).
4. On success it records the pid with `set_alive` ([`src/hardware/bt_usb_capsule/spawn.rs:71`](../../src/hardware/bt_usb_capsule/spawn.rs#L71 "set_alive")).

## What the requested word means

`requested_caps` is an upper bound, not a grant. The capabilities installed on the process come from the verified manifest, and the spawn site word is only the most the site is willing to grant for optional capabilities ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:24-25`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L24-L25 "requested_caps")). Most mirrors build the word from `Capability` bits ([`src/hardware/bt_usb_capsule/spawn.rs:61-67`](../../src/hardware/bt_usb_capsule/spawn.rs#L61-L67 "Capability")); a few write it as a hex constant kept in step with the `Capsule.mk` of the capsule ([`src/userspace/capsule_installer/spawn.rs:36-38`](../../src/userspace/capsule_installer/spawn.rs#L36-L38 "REQUIRED_CAPS")). The bit of each capability is listed in one table ([`src/capabilities/types/defs.rs:19-26`](../../src/capabilities/types/defs.rs#L19-L26 "CoreExec")).

Most mirrors add `serial_debug_cap()`, which is `Debug` in a kernel built with `capsule-serial-debug` and 0 otherwise ([`src/capabilities/serial_debug.rs:40-50`](../../src/capabilities/serial_debug.rs#L40-L50 "serial_debug_cap")). The tables on the next pages write that bit as "serial Debug".

## The verified spawn path

`spawn_verified` passes to `spawn_verified_start` with no parent, no argv and the default stdio routes ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:28-41`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L28-L41 "spawn_verified")). In order, that function:

- returns `FeatureDisabled` when the ELF, the certificate and the manifest are all empty, which is the image built without the capsule ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:76-80`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L76-L80 "FeatureDisabled"));
- asks the boot profile gate, which refuses a capsule the profile of this boot excludes with `ProfileRefused` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:31-40`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L31-L40 "ProfileRefused"));
- runs the preflight checks of the certificate, manifest and trailer against the trust anchor ([`src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs:70-76`](../../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs#L70-L76 "preflight"));
- installs the process with the capabilities the preflight settled, `install_caps` ([`src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs:88-104`](../../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs#L88-L104 "install_caps")).

[The spawn gate](processes-and-spawn-gate.md) and [Install](processes-and-spawn-install.md) describe those two steps.

## Liveness

`state.rs` keeps one `CapsuleState` per mirror ([`src/hardware/bt_usb_capsule/state.rs:23`](../../src/hardware/bt_usb_capsule/state.rs#L23 "CapsuleState")). It holds the pid, a generation, a restart count, the last exit time and the restart limits ([`src/services/lifecycle/state/types.rs:21-28`](../../src/services/lifecycle/state/types.rs#L21-L28 "CapsuleState")). The setup wizard mirror also keeps the pid and asks the kernel to keep its exit status, since init reads that status after the wizard exits ([Service mirrors](capsule-mirrors-services.md#the-setup-wizard-outcome)).

## How the boot plan starts a mirror

Init starts most mirrors, except four development proofs, through `boot::capsule` ([`src/userspace/init/spawn_plan/boot.rs:28-44`](../../src/userspace/init/spawn_plan/boot.rs#L28-L44 "capsule")). It tries each name once a boot ([`src/userspace/init/spawn_plan/boot.rs:35`](../../src/userspace/init/spawn_plan/boot.rs#L35 "first")), skips an application the person turned off at setup ([`src/userspace/init/spawn_plan/boot.rs:39-41`](../../src/userspace/init/spawn_plan/boot.rs#L39-L41 "capsule_off")) and otherwise calls `capsule_boot::boot` ([`src/userspace/init/spawn_plan/boot.rs:43`](../../src/userspace/init/spawn_plan/boot.rs#L43 "boot")). The [platform part](capsule-mirrors-platform.md) names the mirrors init starts another way.

`capsule_boot::boot` calls the spawn function. On success it logs `capsule spawned`, registers the capsule with the lifecycle and hands it to the supervisor ([`src/userspace/init/capsule_boot/run.rs:31-37`](../../src/userspace/init/capsule_boot/run.rs#L31-L37 "watch")); `restart` starts a watched service again after it ended ([`src/userspace/init/capsule_boot/run.rs:52-53`](../../src/userspace/init/capsule_boot/run.rs#L52-L53 "restart")). On failure it records the error; `FeatureDisabled` and `ProfileRefused` go to the log as information, every other error as an error ([`src/userspace/init/capsule_boot/run.rs:38-48`](../../src/userspace/init/capsule_boot/run.rs#L38-L48 "ProfileRefused")).

A driver mirror is usually guarded by a presence test on the hardware inventory. The virtual machine plan uses `present`, which logs `no controller present` when the device family is absent ([`src/userspace/init/spawn_plan/vm/present.rs:28-34`](../../src/userspace/init/spawn_plan/vm/present.rs#L28-L34 "no controller present")).

The four development proofs `std_proof`, `go_proof`, `go_tests` and `tokio_smoke` are those four: init calls their spawn functions directly from `run_init` ([`src/userspace/init/entry.rs:26-29`](../../src/userspace/init/entry.rs#L26-L29 "run_go_proof"), [`src/userspace/init/entry.rs:44`](../../src/userspace/init/entry.rs#L44 "run_tokio_smoke")) and only logs the result ([`src/userspace/init/dev_proofs.rs:49-55`](../../src/userspace/init/dev_proofs.rs#L49-L55 "run_go_proof")), and their mirrors have no `state.rs` ([`src/userspace/capsule_go_proof/spawn.rs:59-60`](../../src/userspace/capsule_go_proof/spawn.rs#L59-L60 "spawn_verified")).

## Who may reach a mirror service

The registry holds some endpoints to a fixed list of callers. `callers_of` answers from the display list, the network card table and the `HELD` table ([`src/services/registry/held.rs:51-59`](../../src/services/registry/held.rs#L51-L59 "callers_of")). [Driver mirrors](capsule-mirrors-drivers.md#who-may-reach-each-driver) gives the list for each driver.

## The block wire

A block driver mirror publishes an `Endpoint`: the name shown in the log, the sender name of kernel requests, the reply inbox, the liveness record, a unit count and a slot ([`src/hardware/buslogic_capsule/endpoint.rs:27-36`](../../src/hardware/buslogic_capsule/endpoint.rs#L27-L36 "Endpoint")). The block layer asks the endpoints in the order of the `DRIVERS` table, each behind its feature ([`src/hardware/block_device/wire/table.rs:24-41`](../../src/hardware/block_device/wire/table.rs#L24-L41 "DRIVERS")). It keeps state for at most `MAX_UNITS`, 8 units per endpoint ([`src/hardware/block_device/wire/endpoint.rs:41`](../../src/hardware/block_device/wire/endpoint.rs#L41 "MAX_UNITS")).

## Files that group the mirrors

| File | Mirrors it mounts |
|---|---|
| `desktop.rs` | The compositor, `wm`, the wallpaper and its catalogue ([`src/userspace/desktop.rs:20-27`](../../src/userspace/desktop.rs#L20-L27 "capsule_wm")). |
| `input.rs` | The input router, the input proof, and the input probe only with `nonos-capsule-input-probe` ([`src/userspace/input.rs:19-25`](../../src/userspace/input.rs#L19-L25 "nonos-capsule-input-probe")). |
| `network.rs` | The network stack, the SOCKS5 front end and proof fetch; `capsule_net_ntp` only with `nonos-capsule-net-ntp` ([`src/userspace/network.rs:33-35`](../../src/userspace/network.rs#L33-L35 "nonos-capsule-net-ntp")). |
| `platform.rs` | ACPI with `nonos-capsule-acpi`, attestation, `nsh.attest` and `nsh.front` each behind its feature, the boot splash, power and policy ([`src/userspace/platform.rs:20-36`](../../src/userspace/platform.rs#L20-L36 "capsule_policy")). |

## The LocalSign holder token

`sign_holder.rs` defines `LocalSignHolder`, the token a spawn site under `crate::userspace` makes for a process installed to hold LocalSign ([`src/userspace/sign_holder.rs:17-24`](../../src/userspace/sign_holder.rs#L17-L24 "LocalSign")). It is neither `Clone`, `Copy` nor `Default` ([`src/userspace/sign_holder.rs:28-32`](../../src/userspace/sign_holder.rs#L28-L32 "LocalSignHolder")). Its three constructors are visible under `crate::userspace` alone: the install role of the Linux personality, the Terminal and the std::process proof ([`src/userspace/sign_holder.rs:34-49`](../../src/userspace/sign_holder.rs#L34-L49 "spawn_proof")). `kind` returns which of those made it ([`src/userspace/sign_holder.rs:51-54`](../../src/userspace/sign_holder.rs#L51-L54 "kind")).
