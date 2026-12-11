# Design principles: Amnesic by default

Part of [Design principles](design-principles.md).

## Amnesic by default

Every boot is [amnesic](glossary-amnesic-boot.md#amnesic-boot) unless the person chooses to
install, in first-boot setup or from the install entry of the boot menu. With the
`install` key set to false, an image has no setup and no installer at all
(`nonos.toml:22-25`). First-boot setup is the only thing that records the choice
to keep anything (`installFeatures` in [`tools/nix/config.nix:46-49`](../../tools/nix/config.nix#L46-L49 "installFeatures")). When setup
ends, init hands the screen to the installer only if the person chose to
install, or if setup ended without an answer on a boot started from the menu
install entry (`poll` in `src/userspace/init/supervisor/after_setup.rs:17-48`).

A file a program asks to keep goes to the [package store](glossary-linux-personality.md#store),
which is written to the disk as it is, with no encryption (`append` in
[`userland/capsule_vfs/src/blk/store_write.rs:39-84`](../../userland/capsule_vfs/src/blk/store_write.rs#L39-L84 "append")). Qwen models and other
imported files go to a [data volume](glossary-claim-epoch.md#data-volume). On a live stick,
whose disk plan keeps no volume, that volume is held in RAM
(`open_session_volume` in [`src/fs/blockfs_volume/open_machine.rs:49-56`](../../src/fs/blockfs_volume/open_machine.rs#L49-L56 "open_session_volume")). On an
installed disk every sector is sealed with ChaCha20-Poly1305 (`seal` and
`aead_encrypt` in [`src/fs/cryptoblock/seal.rs:23-51`](../../src/fs/cryptoblock/seal.rs#L23-L51 "aead_encrypt")), under a [machine
key](glossary-linux-personality.md#machine-key) the [TPM](glossary-stark-proof.md#tpm) derives for this
machine in this boot state (`KEY_LABEL` in
`src/fs/blockfs_volume/open_machine.rs:17-38`). The kernel can instead seal a
random volume key with a passphrase stretched by Argon2id (`passphrase_volume`
in [`src/fs/blockfs_volume/passphrase.rs:34-49`](../../src/fs/blockfs_volume/passphrase.rs#L34-L49 "passphrase_volume")), but no capsule in this release
asks for one.

Shutting down and restarting, the `AdminShutdown` and `AdminReboot` syscalls,
both run the [ZeroState](glossary-stark-proof.md#zerostate) wipe first (`shutdown` in
[`src/syscall/dispatch/router/admin/shutdown.rs:28-30`](../../src/syscall/dispatch/router/admin/shutdown.rs#L28-L30 "shutdown"), `reboot` in
[`src/syscall/dispatch/router/admin/reboot.rs:29-31`](../../src/syscall/dispatch/router/admin/reboot.rs#L29-L31 "reboot")): the other CPUs are
stopped, then memory is wiped, then the firmware is called (`terminate` in
[`src/security/zerostate/terminate.rs:51-69`](../../src/security/zerostate/terminate.rs#L51-L69 "terminate")). The wipe stops claimed devices and
wipes their DMA buffers before it wipes process memory, kernel stacks,
filesystem caches, the key vault of the kernel, the RAM log and the heap
(`zerostate_shutdown_wipe` in
[`src/security/hardening/memory_sanitization/shutdown_wipe.rs:30-80`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L30-L80 "zerostate_shutdown_wipe")).

The limits: stopping the other CPUs is best effort. On an interrupt controller
that refuses the broadcast, the wipe covers what the running core can reach
(`terminate` in [`src/security/zerostate/terminate.rs:51-55`](../../src/security/zerostate/terminate.rs#L51-L55 "terminate")). Kernel statics
outside the heap are not wiped, the data volume key in `VOLUME` among them
([`src/fs/blockfs_volume/state.rs:35-40`](../../src/fs/blockfs_volume/state.rs#L35-L40 "VOLUME")). A live stick in-memory volume is not
wiped either: `Ram` keeps its sealed sectors in frames outside the heap
(`src/fs/cryptoblock/ram.rs:41-47`).

The desktop can power off through the wipe. Power Off in the menu of the desktop and
the Power key ask "Power off and wipe memory?", and a confirmed answer goes to
`power.off`, which the power capsule serves by asking the kernel for
`AdminShutdown` (`requested` in `userland/capsule_power/src/off/mod.rs`). The
installers restart through the same capsule with `power_restart`
(`on_after_key` in `userland/capsule_install/src/install/event/after.rs`), and
it lets the shell and the two installers alone reboot (`op_allowed` in
`userland/capsule_power/src/off/rule.rs`). A booted check of Power Off found a
secret in RAM 8 times before and 0 times after
(`docs/security/privacy-evidence/2026-10-25/zs/`).

A kernel panic stops the other CPUs, wipes the kernel heap and powers off, but
does not reach process memory (`panic_wipe_and_off` in
`src/security/zerostate/panic_wipe.rs`). Cutting the power, or holding the
power button down, wipes nothing.
