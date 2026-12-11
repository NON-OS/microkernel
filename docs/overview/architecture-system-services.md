# Architecture: System services

Part of [Architecture](architecture.md).

## System services

System services are capsules that other capsules reach by name over IPC: the
[file store](glossary-dma-pool.md#file-store) (`vfs`, `ramfs`), keys and randomness
(`keyring`, `entropy`, `crypto`), settings (`policy`), attestation (`attest`),
the network stack (`net.core` and `net.sockets` on the desktop images), the
anonymity transports (`net.nym`, `net.anon`, `net.socks5`), audio, input
routing, and the display (`compositor`, `wm`, `desktop_shell`). Init, which runs
in the kernel, starts them in a fixed order: ramfs, the core services, the
display core, the drivers, vfs, the network, the desktop, the market and the
apps (`run_init` in [`src/userspace/init/entry.rs:21-49`](../../src/userspace/init/entry.rs#L21-L49 "run_init")). When a service on its
watch list of 30 names ends, init starts it again (`WATCHED` in
[`src/userspace/init/supervisor/watch_rule.rs:28-70`](../../src/userspace/init/supervisor/watch_rule.rs#L28-L70 "WATCHED")), at most 8 times
(`DEFAULT_MAX_RESTARTS` in [`src/services/lifecycle/state/constants.rs:20`](../../src/services/lifecycle/state/constants.rs#L20 "DEFAULT_MAX_RESTARTS")).
Drivers, apps, setup, the installer and the Linux personality end on purpose, so
the list leaves them out. Reaching any of the 11 services that carry traffic off
the machine takes the Network bit as well as IPC (`NETWORK_SERVICES` in
[`src/services/registry/policy.rs:26-52`](../../src/services/registry/policy.rs#L26-L52 "NETWORK_SERVICES")).

[IPC services](../userland/ipc-services.md) lists them with their
[endpoints](glossary-dma-pool.md#endpoint), [IPC](../kernel/ipc.md) covers the kernel
side, and [How the Nym and Tor transports are
built](../security/anonymity-transports.md) covers `net.nym` and `net.anon`.

## Apps

Apps are capsules as well: the terminal, files, the text editor, settings, the
browser, the wallet, the marketplace, the media players and the rest of the
desktop. So is each command-line tool the Terminal starts, such as `tokei` or
`csview`. At spawn, an app [capability word](glossary-boot-root-record.md#capability-word)
holds the required bits its [manifest](glossary-linux-personality.md#manifest) declares, plus
those of its optional bits the spawning code allows, and nothing else
(`install_caps` in [`src/security/capsule_manifest/verify/caps_bits.rs:45-47`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45-L47 "install_caps")).
The kernel installs the word at spawn from the verified manifest
(`spawn_verified` in
[`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:27-35`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L27-L35 "spawn_verified")). On an
Air-Gapped, Safe Mode or Recovery boot, the [spawn gate](glossary-rollback-index.md#spawn-gate)
starts no network driver or service and takes Network from every other capsule
(`check` and `caps` in
[`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:31-60`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L31-L60 "check")).

[Using NONOS](../using/README.md) covers the apps from the keyboard, with
[Everyday apps](../using/apps.md) and [Command-line
tools](../using/command-line-tools.md) for the small ones. [The capsule
model](../userland/README.md) and [Manifests and
capabilities](../userland/manifests-and-capabilities.md) cover them from the
code, and [Writing an app](../userland/writing-an-app.md) builds one.

## Linux personality and Linux programs

The Linux personality, `userland/capsule_linux`, runs unmodified x86_64 Linux
programs. It is the only capsule that holds `ForeignExec`, the right to create a
process the kernel has not verified, build its address space and answer the
calls it makes (`userland/capsule_linux/Capsule.mk:4-9`,
[`src/capabilities/types/defs.rs:69-71`](../../src/capabilities/types/defs.rs#L69-L71 "DeviceSecret")). A Linux program holds no NONOS
capabilities. When it makes a syscall, the kernel parks the call as a
`ForeignFrame` and wakes the personality to answer it (`redirect` in
[`src/process/foreign/trap.rs:28-56`](../../src/process/foreign/trap.rs#L28-L56 "redirect")). A call the personality does not serve gets
ENOSYS and a log line with its number (`unserved` in
[`userland/capsule_linux/src/linux/serve/unserved.rs:23-43`](../../userland/capsule_linux/src/linux/serve/unserved.rs#L23-L43 "unserved")). Only the
the install role of the personality asks for Network; the run and terminal roles do not,
and every network service requires that bit (`INSTALL`, `RUN` and `TERMINAL` in
[`src/userspace/capsule_linux/roles.rs:65-72`](../../src/userspace/capsule_linux/roles.rs#L65-L72 "TERMINAL")). A Linux program read from the
store runs only if the proof kept beside it verifies (`resolve` in
[`userland/capsule_linux/src/linux/call/spawn/exec_resolve.rs:46-66`](../../userland/capsule_linux/src/linux/call/spawn/exec_resolve.rs#L46-L66 "resolve")).

[Linux personality](../userland/linux-personality.md) says which Linux syscalls
are served and which are refused, and [Linux
programs](../using/linux-programs.md) covers running them.
