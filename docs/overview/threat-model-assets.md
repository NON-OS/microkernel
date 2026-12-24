# Threat model: Assets

Part of [Threat model](threat-model.md).

## Assets

| Asset | Where it lives | What guards it |
|---|---|---|
| Qwen models on an installed disk | the [data volume](glossary-claim-epoch.md#data-volume) | every sector sealed, under a TPM-derived key |
| Files a program keeps, the answers of setup and kept settings | the [package store](glossary-linux-personality.md#store) on the NONOS disk | nothing: the store is not encrypted, and only a record its capsule sealed, such as the saved Wi-Fi list or the key of the wallet, is protected |
| What a live boot holds | RAM | power off; the [ZeroState](glossary-stark-proof.md#zerostate) wipe runs before every shutdown and restart ([`src/syscall/dispatch/router/admin/shutdown.rs:28-30`](../../src/syscall/dispatch/router/admin/shutdown.rs#L28-L30 "shutdown"), [`reboot.rs:29-31`](../../src/syscall/dispatch/router/admin/reboot.rs#L29-L31 "reboot")), and leaves the in-memory data volume and its key |
| The key of the wallet | the keyring capsule | the vault gate of the keyring |
| Where this machine is on the network | its IP address and its cards' station addresses | the chosen anonymity network for the connections of the system itself, and a fresh station address at each bring-up |
| What runs | the kernel image and every capsule | signatures, attestation and the [capability word](glossary-boot-root-record.md#capability-word) |
| The [device secret](glossary-claim-epoch.md#device-secret) | derived from the [TPM](glossary-stark-proof.md#tpm) | the `DeviceSecret` bit, held by one capsule |

The sections below give the code behind each guard.

## Adversaries

### A hostile app or capsule

It runs with the bits its [manifest](glossary-linux-personality.md#manifest) grants and no others,
unless a capsule holding Admin grants it more, and only bits that capsule holds
itself (`sys_cap_grant` in
[`src/syscall/microkernel/capability/handlers.rs:36-55`](../../src/syscall/microkernel/capability/handlers.rs#L36-L55 "sys_cap_grant")). Every NONOS syscall it
makes passes the capability check (`dispatch` in
[`src/syscall/contract/dispatch.rs:35-50`](../../src/syscall/contract/dispatch.rs#L35-L50 "dispatch")). Reaching any of the 11 services that
carry traffic off the machine needs Network (`NETWORK_SERVICES` in
[`src/services/registry/policy.rs:26-52`](../../src/services/registry/policy.rs#L26-L52 "NETWORK_SERVICES")). It cannot read the file store without
FileSystem (`CAP_FILE_SYSTEM` in
[`userland/capsule_vfs/src/server/fs_gate/refuse.rs:28-53`](../../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L28-L53 "CAP_FILE_SYSTEM")), and with FileSystem it can
open any file there, those of another capsule included, since `open` checks the
mode of the file and not who made it
([`userland/capsule_vfs/src/store/fdtable/open.rs:27-52`](../../userland/capsule_vfs/src/store/fdtable/open.rs#L27-L52 "open")). It cannot read raw
sectors from the NVMe, AHCI or virtio-blk driver without StoreWrite (`permits`
in [`userland/capsule_driver_nvme/src/server/medium.rs:28-31`](../../userland/capsule_driver_nvme/src/server/medium.rs#L28-L31 "permits")). It cannot have
the keyring open the wallet sealed record unless the service registry names it
as the wallet (`allowed` in
[`userland/capsule_keyring/src/server/vault_gate/mod.rs:22-24`](../../userland/capsule_keyring/src/server/vault_gate/mod.rs#L22-L24 "allowed")). A capsule that
holds Crypto and FileSystem can read the sealed blob under `/data`, but cannot
open it: the vault root is the machine key under a label the kernel binds to the
namespace of the sealing capsule (`ROOT_LABEL`, `userland/nonos_vault/src/subkey.rs`;
`userland/capsule_keyring/src/vault/root.rs`), which no other capsule can name.
Until this was fixed the label was unbound and any such capsule could open the
records of the wallet (ledger H-21); a blob sealed then is sealed again and written
over on its first opening after the update. The kernel derives the old root
only for the keyring and the shield, which carry such records across
(`src/security/tpm/machine_key/bound_label.rs`), so a copy kept elsewhere opens
for no other capsule. A flood of messages from one sender fills at
most half of any one [inbox](glossary-hardware-broker.md#inbox) (`SHARE_BYTES_MAX` in
[`src/ipc/nonos_inbox/budget/mod.rs:25-51`](../../src/ipc/nonos_inbox/budget/mod.rs#L25-L51 "SHARE_BYTES_MAX")). The `DeviceSecret` bit, which receives
the TPM-derived device secret, is held by one capsule, `app.prove`
(`DeviceSecret` in [`src/capabilities/types/defs.rs:69-71`](../../src/capabilities/types/defs.rs#L69-L71 "DeviceSecret"), `CAPSULE_HANDLE` in
[`userland/capsule_prove/Capsule.mk:25-33`](../../userland/capsule_prove/Capsule.mk#L25-L33 "CAPSULE_HANDLE")).

`userland/capsule_attack` tries escapes of this kind with raw syscalls, a socket
without Network and an MMIO window without Mmio among them, and prints the
answer of the kernel to each. The selftest and lab profiles carry it, and the
configuration refuses it in any image whose loader is not the development
QEMU one ([`tools/nix/config.nix:164`](../../tools/nix/config.nix#L164 "nonos-capsule-attack"), [`tools/nix/config.nix:182`](../../tools/nix/config.nix#L182 "nonos-capsule-attack"), [`tools/nix/config.nix:334-335`](../../tools/nix/config.nix#L334-L335 "dev-qemu")).

### A hostile Linux program

A Linux program holds no NONOS capabilities. The kernel parks each of its Linux
syscalls for the [Linux personality](glossary-linux-personality.md#linux-personality) to answer
(`redirect` in [`src/process/foreign/trap.rs:28-56`](../../src/process/foreign/trap.rs#L28-L56 "redirect")), and refuses every NONOS
syscall it tries except `MkTtyQuery`, which only describes its own streams
(`MkTtyQuery` in [`src/syscall/contract/cap_table/mk_surface.rs:62`](../../src/syscall/contract/cap_table/mk_surface.rs#L62 "MkTtyQuery")). The
run and terminal roles of the personality hold no Network, and every network service
requires it (`RUN` and `TERMINAL` in
[`src/userspace/capsule_linux/roles.rs:65-72`](../../src/userspace/capsule_linux/roles.rs#L65-L72 "TERMINAL")). The personality is itself a
capsule, so a program that subverts it gets the bits of the personality and no more:
CoreExec, IPC, Memory, Crypto, FileSystem, Debug, two display bits, StoreWrite,
ForeignExec and LocalSign, and Network as well in the install role
(`CAPSULE_REQUIRED_CAPS` and `CAPSULE_OPTIONAL_CAPS` in
[`userland/capsule_linux/Capsule.mk:56-59`](../../userland/capsule_linux/Capsule.mk#L56-L59 "CAPSULE_OPTIONAL_CAPS")).
