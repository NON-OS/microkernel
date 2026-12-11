# Randomness and cryptography

Use this page to trace where NONOS gets its random bytes, how the kernel stretches and reseeds them, and which code does which cryptography.

## Sources

On x86_64, the loader, the kernel and two capsules read six sources of randomness.

| Source | Read by |
|---|---|
| RDRAND | the `entropy_pool` capsule, the keyring capsule, the kernel generator, the loader, the `CryptoRandom` fallback |
| RDSEED | the keyring capsule, the kernel generator, the loader, the `CryptoRandom` fallback |
| the `entropy_pool` capsule bytes | both generators' seeds, mixed with RDSEED and RDRAND and never counted as enough alone |
| the loader 32-byte seed | the kernel generator, once per boot |
| the EFI_RNG_PROTOCOL of the firmware | the loader, on every architecture; when it answered for the seed the loader hands over, the loader sets handoff bit 18, `RNG_FIRMWARE`, and the kernel counts that seed once |
| TPM2_GetRandom | the kernel, once per boot, only when the CPU has no random instruction and the firmware vouched for no seed |

The [TPM](../overview/glossary-stark-proof.md#tpm) is the last of the boot sources. `init_entropy` takes the CPU instruction, else the firmware seed the loader vouched for, else 32 bytes of `TPM2_GetRandom` (`get_random`, [`src/security/tpm/random.rs:30`](../../src/security/tpm/random.rs#L30 "get_random")), and with none of them it stops the boot ([`src/kernel_core/init/platform/entropy.rs:23-33`](../../src/kernel_core/init/platform/entropy.rs#L23-L33 "TPM2_GetRandom")). The TPM is last on purpose. A discrete TPM answers over the LPC or SPI bus, and anyone with a probe on that bus reads the bytes as they cross it, so on such a machine the seed is only as secret as the board. A firmware TPM inside the CPU package has no such bus. The kernel also asks the TPM for the [machine key](../overview/glossary-linux-personality.md#machine-key), a key derived under a policy over [PCRs](../overview/glossary-linux-personality.md#pcr) 0, 4, 7 and 9 (`BOUND_PCRS`, [`src/security/tpm/machine_key/pcrs.rs:24-27`](../../src/security/tpm/machine_key/pcrs.rs#L24-L27 "BOUND_PCRS")).

`random_u64` reads RDRAND and `entropy_u64` reads RDSEED, and each answers `None` when the CPU lacks the instruction or stays busy through its attempts ([`src/arch/cpu_random/read.rs:46-62`](../../src/arch/cpu_random/read.rs#L46-L62 "entropy_u64")). On x86_64 that is 10 attempts for RDRAND and 100 for RDSEED (`RDRAND_ATTEMPTS`, [`src/arch/x86_64/cpu_random/read.rs:24-25`](../../src/arch/x86_64/cpu_random/read.rs#L24-L25 "RDRAND_ATTEMPTS")). On aarch64 the same two calls read RNDR and RNDRRS, and on riscv64 `random_u64` always answers `None` ([`src/arch/cpu_random/read.rs:29-41`](../../src/arch/cpu_random/read.rs#L29-L41 "random_u64")).

The kernel drives no RNG device of its own. `init_entropy` logs `Entropy: CPU RNG` while the platform comes up, `Entropy: no CPU RNG; the firmware EFI_RNG_PROTOCOL seed` or `Entropy: no CPU RNG; TPM2_GetRandom` when it falls back, and `[FATAL] entropy: no source a device vouches for` before it halts ([`src/kernel_core/init/platform/entropy.rs:27-37`](../../src/kernel_core/init/platform/entropy.rs#L27-L37 "init_entropy")). The `capsule_driver_virtio_rng` [driver capsule](../overview/glossary-dma-pool.md#driver-capsule) claims a virtio-rng device, but no kernel code calls its client, `fill_random` ([`src/hardware/virtio_rng_capsule/client/fill_random.rs:31`](../../src/hardware/virtio_rng_capsule/client/fill_random.rs#L31 "fill_random")).

The loader collects the kernel first seed. `collect_hw_rng_bytes` folds up to `HW_RNG_ITERATIONS`, 32, words into 64 bytes with cycle-counter jitter, each word from RDSEED or, where RDSEED fails, from RDRAND, which an aarch64 loader reads as RNDRRS and RNDR ([`nonos-bootloader/src/entropy/sources.rs:27-74`](../../nonos-bootloader/src/entropy/sources.rs#L27-L74 "collect_hw_rng_bytes"), [`nonos-bootloader/src/entropy/types.rs:25`](../../nonos-bootloader/src/entropy/types.rs#L25 "HW_RNG_ITERATIONS")). `collect_boot_entropy` hashes those bytes with BLAKE3, together with `TSC_JITTER_ROUNDS`, 256, rounds of timer jitter and one more cycle-counter reading, and `collect_boot_entropy_64_with_st` hashes that result again with the real-time clock ([`nonos-bootloader/src/entropy/collector.rs:28-107`](../../nonos-bootloader/src/entropy/collector.rs#L28-L107 "collect_boot_entropy_64_with_st")). `collect_entropy` keeps the first 32 of the 64 output bytes for the [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff) ([`nonos-bootloader/src/boot/prepare/entropy.rs:25-39`](../../nonos-bootloader/src/boot/prepare/entropy.rs#L25-L39 "collect_entropy")). The boot screen names the CPU source it found, as `Entropy source RDSEED, TSC jitter, RTC`, `Entropy source RDRAND, TSC jitter, RTC` or `Entropy source TSC jitter, RTC` (`entropy_source`, [`nonos-bootloader/src/boot/prepare/display.rs:33-41`](../../nonos-bootloader/src/boot/prepare/display.rs#L33-L41 "entropy_source")). The UEFI RNG protocol is read by every loader, x86_64 and aarch64 (`collect_efi_rng`, `nonos-bootloader/src/entropy/strong.rs`). When it answered in the collection that made the kernel seed, the loader sets the `RNG_FIRMWARE` bit of the handoff, and the kernel counts that seed once toward its own (`src/crypto/util/rng/entropy/vouched.rs`).

## Parts

- [The two generators](randomness-generators.md)
- [When a source is missing; the HARDWARE RNG line](randomness-when-missing.md)
- [The two services; who may call them; the crypto system calls](randomness-services.md)
- [Which algorithm is used where; post-quantum code; trust; host tests](randomness-algorithms.md)

## When a source is missing

On [its own page](randomness-when-missing.md#when-a-source-is-missing).

## Who may call them

On [the services page](randomness-services.md#who-may-call-them).

## The crypto system calls

On [the services page](randomness-services.md#the-crypto-system-calls).

## See also

- [Security](README.md)
- [Device secrets and keys](device-secrets-and-keys.md)
- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [Capsule isolation](capsule-isolation.md)
- [TLS and certificate trust](tls-and-certificates.md)
- [Protections and limits](protections-and-limits.md)
- [Syscalls ABI](../abi/syscalls.md)
- [Capabilities ABI](../abi/capabilities.md)
- [IPC](../kernel/ipc.md)
- [IPC services](../userland/ipc-services.md)
- [Boot modes](../install/boot-modes.md)
