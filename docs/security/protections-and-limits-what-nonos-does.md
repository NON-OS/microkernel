# Protections and limits: What NONOS does not address

Part of [Protections and limits](protections-and-limits.md).

## What NONOS does not address

| Threat | Why it is not covered | Where to look |
|---|---|---|
| Device DMA on a machine with no remapping unit in service | a Standard boot takes the no-IOMMU posture narrowed to an allowlist: one storage controller and one display controller may be claimed unconfined, each of which may reach all of memory, and every other bus-master claim is refused with its reason, said on the `[IOMMU] posture=dma-allowlist` line; only the red "no DMA protection" entry of the boot menu lets every claim go ahead (`posture=dma-unconfined`); the boot says which in the attestation, on the splash and in About; Hardened and Air-Gapped refuse every such claim and stop the boot; otherwise a claim goes unconfined only under the development opt-in `nonos-dev-unconfined-dma`, which a release build refuses. VT-d and AMD-Vi are both driven in every [build profile](../overview/glossary-boot-root-record.md#build-profile) | `verdict` (`src/hardware/broker/confine/decide.rs`), `decide` (`src/memory/iommu/no_iommu.rs`), `nonos-dma-unconfined-posture` (`Cargo.toml`) |
| DMA from a device firmware reserved memory for, while no driver has claimed it | it keeps exactly those ranges (RMRR on VT-d, IVMD on AMD-Vi), one to one; every other unclaimed device is blocked, and a device found through ACPI gets no domain | `reserved_domain` (`src/arch/x86_64/iommu/unit/bringup/domain.rs`), `give_reserved` (`src/arch/x86_64/iommu/amd_vi/reserved.rs`) |
| A device that raises interrupts it should not by writing MSI messages, on a machine whose IOMMU does not remap interrupts | its claim is refused unless the kernel is built with the development opt-in `nonos-dev-unremapped-interrupts`, or a Standard boot has taken the no-IOMMU posture above, and then its messages reach the CPUs as written; with remapping on (VT-d, or AMD-Vi), every line goes through an entry for its own source and anything else is refused | `admit` (`src/hardware/broker/confine/interrupts.rs`) |
| Reading RAM after a power cut, a forced power-off or a kernel panic | a power cut and a forced power-off run no code; a panic stops the other CPUs, wipes the kernel heap and powers off, but does not reach process memory, whose frames it cannot find without the locks the panic may hold | `panic` (`src/boot/panic/handler.rs`), `panic_wipe_and_off` (`src/security/zerostate/panic_wipe.rs`) |
| The data volume key, the token MAC key and a live boot in-memory volume left in RAM after an orderly shutdown | the wipe covers the heap, stacks and process memory, not kernel statics such as the ones holding these keys, nor the frames that hold the in-memory volume | `VOLUME` (`src/fs/blockfs_volume/state.rs:25-30`), `Ram` (`src/fs/cryptoblock/ram.rs:41-47`) |
| A probe on the bus between the CPU and a discrete TPM | the TPM session is unbound and unsalted, with no parameter encryption, so the [machine key](../overview/glossary-linux-personality.md#machine-key) crosses the bus in the clear | `build_start` (`src/security/tpm/machine_key/session.rs:17-49`) |
| Malicious firmware, SMM code or a management engine | it runs below the kernel; NONOS can neither inspect nor contain it, and the PCR binding only notices a changed measurement | `BOUND_PCRS` (`src/security/tpm/machine_key/pcrs.rs:21-24`) |
| An older signed kernel on a machine with no TPM, or after the TPM is cleared | with no floor to read, every entry but Hardened and Air-Gapped boots with rollback protection off; a cleared TPM starts the floor again at 0 | `Floor::Unprotected` (`nonos-bootloader/src/boot/crypto/rollback/floor.rs:52-58`) |
| A changed bootloader on a machine with no TPM, or one that hands the kernel no TCG log, which any loader can do | the kernel can only hash the loader file the loader handed over, so the check rests on the word of the loader; the boot goes on and the verdict says self-reported | `self_reported` (`nonos-boot-measure/src/gate/verdict.rs:60-75`) |
| A whole image sealed with other keys, booted with Secure Boot off | the loader holds the kernel only to keys compiled into that loader, and only Secure Boot checks who signed the loader; such an image gets another machine key and opens no data sealed under this one | `resolve_public_key` (`nonos-bootloader/build.rs:135-158`) |
| Putting back an older copy of the data volume or of a sealed record | sectors are bound to their LBA, not to a version, and sealed records carry no counter | `AAD_PREFIX` (`src/fs/cryptoblock/seal.rs:43-46`), `userland/nonos_vault/src/lib.rs` |
| A capsule that misuses the capabilities it was granted | a capability says what kind of thing a capsule may do, not who it may do it with; only the capsule named in `PEERS` is held to a list | `PEERS` (`src/services/registry/peers.rs:17-31`) |
| A capsule holding `Crypto` deriving a machine key another capsule uses | the kernel does not tie a label to a capsule; it refuses the labels of only the kernel. With `FileSystem` as well, such a capsule can derive the vault root and open the wallet sealed records under `/data`; the Linux personality, Settings and the Terminal hold both | `is_user_label` (`src/security/tpm/machine_key/kernel_label.rs:42-45`) |
| An attacker who takes over the code of a capsule, for example through a memory bug in it | authority follows the process, not the code: tokens are bound to a pid, address space and boot, and `subject_measurement` is always zero, so the attacker gets every bit the capsule holds | `new_token` and `mint` (`src/process/caps/locked.rs:54-57`, `src/process/caps/mint.rs:38-55`) |
| A memory bug in the kernel, used by someone who knows its layout | the kernel image sits at the same address on every boot, since nothing calls the KASLR code; and the compiler adds no stack canaries. The kernel stack each process makes its system calls on does sit above an unmapped guard page (on aarch64, the unmapped half of its stack-window slot), so an overrun faults instead of running into the next allocation (NKA-2026-032) | `randomize_layout_from_kaslr` (`src/memory/layout/manager/kaslr_ops.rs:110-118`), `allocate_kernel_stack` (`src/kernel_core/process_spawn/kernel_stack.rs:44-56`) |
| Speculative-execution and other side channels between capsules | on x86_64 IBRS, STIBP and SSBD are set where the CPU has them on every CPU, the boot CPU at init and each AP during its bring-up; each system call entry fills the return stack buffer and writes IBRS again only on a part with legacy IBRS, since enhanced IBRS set once covers every entry; a switch to a different process than the CPU last ran issues IBPB and refills the return stack buffer; IBRS is not cleared on the way back to user mode; every return to user mode clears the CPU store, fill and load-port buffers with VERW where the CPU reports MD_CLEAR: the syscall return through `kernel_exit`, and every iretq stub directly before its iretq, after the last register is restored; the L1D flush is never issued, and KPTI is not implemented, so Meltdown-affected parts are not mitigated; cache, timing and power channels are not addressed | `kernel_entry_mitigations` (`src/security/hardening/spectre_mitigations/hooks.rs:25-40`), `decide`, `apply_on_this_cpu` and `entry_rewrite` (`src/security/hardening/spectre_mitigations/cpu_apply.rs:34-63`), the AP call (`src/smp/ap/user_setup.rs:40`), `switch_barrier` (`src/security/hardening/spectre_mitigations/switch.rs:33-41`, called from `src/arch/x86_64/context/switch/dispatch.rs`), `VERW_TO_USER` (`src/arch/x86_64/asm/verw.inc:28-33`) and `verw_to_user!` (`src/security/hardening/spectre_mitigations/mds.rs:48-52`), the syscall exit (`src/arch/x86_64/syscall/manager/entry.rs:41`), `enable_mitigations` (`src/security/hardening/spectre_mitigations/enable.rs:28-60`) |
| Files persisted to the capsule store, read straight from the disk | the store is written as given; only records a capsule seals itself are protected | `sys_store_write` (`src/syscall/microkernel/store_write.rs:24-42`) |
| Capsule diagnostics on the [serial console](../overview/glossary-rollback-index.md#serial-console), in the qemu and dev profiles | those profiles keep `capsule-serial-debug`, which standard, hardened and airgapped drop; there the kernel prints the debug text of a capsule, the Linux personality among them, since `LINUX_CAPS` names `Debug` on every build, unless it comes from a run the Terminal started (its `linux` command or a Qwen tier), whose lines go only to its window | `debugFeatures` and `profiles` (`tools/nix/config.nix`), `LINUX_CAPS` (`src/userspace/capsule_linux/spawn.rs:39-43`), `sys_mk_debug` and `is_private_run` (`src/syscall/microkernel/debug.rs`) |
| The console lines of the kernel kept in memory, on standard, qemu and dev images | the first and the last 64 KiB the kernel writes to its console are kept for the Terminal `log`, and the shutdown wipe does not clear them; hardened and airgapped drop `nonos-log-tail` and keep none | `keep` (`src/sys/serial/tail.rs`), `tailFeatures` (`tools/nix/config.nix`) |

Other limits are stated on the pages that cover them. What a network observer
sees on each route is on [Privacy networks](../using/privacy-network.md), and
what the two anonymity transports lack is on [How the Nym and Tor transports
are built](anonymity-transports.md). What TLS does not check, revocation and
name constraints among them, is on [TLS and certificate
trust](tls-and-certificates.md). What the bootloader checks is on [Boot chain
and signatures](boot-chain-and-signatures.md). On x86_64 every byte capsules
draw with `CryptoRandom` is stretched from RDRAND alone, and a machine where no
hardware source answers the kernel gets its token key and boot session nonce
from the cycle counter; [Randomness and
cryptography](randomness-and-cryptography.md#when-a-source-is-missing) gives
both.

## The build profile matters

The build profile an image was built with decides what it can ever do.
`tools/nix/config.nix` defines them, and `nonos.toml` picks one, `standard` by
default.

| Profile | Security posture from the profile definition |
|---|---|
| `standard` | every driver, the desktop, first-boot setup and the installer; built without `capsule-serial-debug`, so no capsule writes to the serial console; the kernel keeps its own console lines in memory for `log` |
| `hardened` | the standard system with [loader policy](../overview/glossary-linux-personality.md#loader-policy) `production`, keeping none of the console lines of the kernel in memory, and with no boot that goes on without an IOMMU or shares an isolation group |
| `airgapped` | hardened, with no network driver, stack or online program compiled in |
| `qemu` | the desktop for virtual machines; the host sees everything the guest does |
| `dev` | the development loader policy and path-only attestation; never sealed for release |
| `core` | the microkernel and its base capsules, no desktop |

The profile `drop` list is taken out of the features of the kernel at build time,
so a dropped feature is absent from the binary rather than switched off at run
time. [Build profiles](../build/profiles.md) has the details.
