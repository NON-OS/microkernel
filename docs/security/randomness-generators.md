# Randomness and cryptography: the two generators

Part of [Randomness and cryptography](randomness-and-cryptography.md).

## Two generators

The kernel runs two ChaCha20 generators. The fast generator serves `CryptoRandom` to [capsules](../overview/glossary-boot-root-record.md#capsule), and the kernel generator, `GLOBAL_RNG`, serves the keys and nonces of the kernel itself. Both take their seeds from `collect_seed_entropy_secure`, which mixes RDSEED and RDRAND with the bytes the `entropy_pool` capsule has sent ([`src/syscall/dispatch/crypto/random.rs:30-36`](../../src/syscall/dispatch/crypto/random.rs#L30-L36 "GLOBAL_RNG")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    RDRAND["RDRAND"] --> EP["entropy_pool"]
    EP --> HB["held bytes, health-tested"]
    HB --> SP["seed pool"]
    RDRAND --> SP
    RDSEED["RDSEED"] --> SP
    SP --> FG["fast generator"]
    FG --> CR["CryptoRandom"]
    CR --> CAPS["capsules"]
    SP --> KG["kernel generator"]
    SEED["loader seed"] --> KG
    KG --> KEYS["kernel keys and nonces"]
```

Every seed of either generator hashes the CPU RDSEED and RDRAND words with the capsule held bytes, and the loader seed reaches only the kernel generator.

### The fast generator

`fill` keeps a 32-byte ChaCha20 key and a block counter, and answers each request with keystream under an all-zero nonce ([`src/security/entropy_capsule/fast.rs:26-50`](../../src/security/entropy_capsule/fast.rs#L26-L50 "chacha20_block")). After every request it runs `chacha20_block` once more and takes the next key from that block, which the caller never sees, so a key read out of memory later does not reveal earlier output ([`src/security/entropy_capsule/fast.rs:69-71`](../../src/security/entropy_capsule/fast.rs#L69-L71 "chacha20_block")).

It takes its first seed on the first request, and a new one once `RESEED_AFTER`, 1 MiB, has been served since the last ([`src/security/entropy_capsule/fast.rs:30`](../../src/security/entropy_capsule/fast.rs#L30 "RESEED_AFTER")). Each new key is SHA-256 over a domain string, the old key and a `collect_seed_entropy_secure` seed; when no seed can be made it keeps serving on its ratcheted key ([`src/security/entropy_capsule/fast.rs:49-61`](../../src/security/entropy_capsule/fast.rs#L49-L61 "collect_seed_entropy_secure")).

Before it takes its lock, `fill` calls `poll`. That drains the capsule answers that have landed, then sends a request for `ASK_BYTES`, 256, bytes when one is due, and never waits for the answer ([`src/security/entropy_capsule/client/ask.rs:33-65`](../../src/security/entropy_capsule/client/ask.rs#L33-L65 "ASK_BYTES")). One request is out at a time, a reply counts only for that request from the capsule it went to, and a request unanswered for `GIVE_UP_MS`, 2 s, is given up ([`src/security/entropy_capsule/client/ask_rule.rs:22-50`](../../src/security/entropy_capsule/client/ask_rule.rs#L22-L50 "GIVE_UP_MS")).

Each answer goes through the SP 800-90B repetition count and adaptive proportion tests, at a claimed 4 bits per byte: 6 equal bytes in a row, or 62 of the first byte in a 512-byte window, is an alarm ([`src/crypto/util/rng/entropy/health.rs:23-29`](../../src/crypto/util/rng/entropy/health.rs#L23-L29 "CLAIMED_BITS")). The first 1024 bytes, and the first 1024 after an alarm, are tested and dropped, and an alarm drops what is held ([`src/crypto/util/rng/entropy/accumulator.rs:44-61`](../../src/crypto/util/rng/entropy/accumulator.rs#L44-L61 "feed")). Up to 64 bytes are held until a seed takes them, and they count for at most 16 of its 32, so RDSEED and RDRAND must answer for the rest (`enough`, [`src/crypto/util/rng/entropy/credit.rs:30-32`](../../src/crypto/util/rng/entropy/credit.rs#L30-L32 "enough")).

`handle_crypto_random` requires the `Crypto` [capability](../overview/glossary-boot-root-record.md#capability), refuses a null buffer or a request of 0 bytes or more than 4096 with `EINVAL`, and fills a kernel buffer from `fill` before copying it out ([`src/syscall/dispatch/crypto/random.rs:35-45`](../../src/syscall/dispatch/crypto/random.rs#L35-L45 "handle_crypto_random")). Linux programs reach it only through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality): its `getrandom` hands out at most 256 bytes a call, and its random devices read through `crypto_random` too ([`userland/capsule_linux/src/linux/call/thread.rs:47-55`](../../userland/capsule_linux/src/linux/call/thread.rs#L47-L55 "getrandom"), [`userland/capsule_linux/src/linux/call/thread.rs:47`](../../userland/capsule_linux/src/linux/call/thread.rs#L47 "getrandom")).

On x86_64 the capsule source is RDRAND. Its `fill` checks CPUID leaf 1, ECX bit 30, and gives up a request after 32 failed attempts on one 64-bit word instead of using a weaker source ([`userland/capsule_entropy/src/pool/source/x86_64.rs:23-44`](../../userland/capsule_entropy/src/pool/source/x86_64.rs#L23-L44 "fill")). The capsule serves at most `MAX_RANDOM_BYTES`, 4096 bytes, a request, and answers `EMSGSIZE` above that and `EIO` when the source fails ([`userland/capsule_entropy/src/server/handlers/getrandom.rs:22-37`](../../userland/capsule_entropy/src/server/handlers/getrandom.rs#L22-L37 "EMSGSIZE")). It keeps four counters and no samples (`Pool`, [`userland/capsule_entropy/src/pool/types.rs:26-31`](../../userland/capsule_entropy/src/pool/types.rs#L26-L31 "Pool")). Its reseed operation checks the length, at most 256 bytes, counts the call with `record_reseed` and mixes nothing in ([`userland/capsule_entropy/src/server/handlers/reseed.rs:37-39`](../../userland/capsule_entropy/src/server/handlers/reseed.rs#L37-L39 "record_reseed")).

On aarch64, a [preview port](../architectures/aarch64.md), and on every other architecture but x86_64, the capsule draws its bytes with `crypto_random`, which is `CryptoRandom` itself ([`userland/capsule_entropy/src/pool/source/kernel.rs:27-29`](../../userland/capsule_entropy/src/pool/source/kernel.rs#L27-L29 "fill"); the aarch64-only source file it replaced is gone), so what it sends back is the output of the fast generator, counted like any capsule bytes. `fill` no longer waits for the capsule, so the call of the capsule does not meet a lock its requester holds. This path was not run on aarch64 in this release.

### The kernel generator

`ChaChaRng` is a ChaCha20 generator with a 64-byte block ([`src/crypto/util/rng/csprng.rs:25-36`](../../src/crypto/util/rng/csprng.rs#L25-L36 "ChaChaRng")), due for a reseed after `RESEED_INTERVAL`, 1,048,576 blocks or 64 MiB ([`src/crypto/util/rng/csprng.rs:39-40`](../../src/crypto/util/rng/csprng.rs#L39-L40 "RESEED_INTERVAL")). `init_rng` seeds it from `collect_seed_entropy_secure` ([`src/crypto/util/rng/global/init.rs:56-83`](../../src/crypto/util/rng/global/init.rs#L56-L83 "collect_seed_entropy_secure")). That function hashes four words each from RDSEED and RDRAND, the capsule held bytes, 16 cycle-counter jitter samples, the stack pointer and a counter into one SHA-256, and fails unless the CPU words and the capsule bytes, counted for at most 16, come to 32 (`collect_seed_entropy_secure`, [`src/crypto/util/rng/entropy/collect/pool.rs:38-76`](../../src/crypto/util/rng/entropy/collect/pool.rs#L38-L76 "collect_seed_entropy_secure")).

Byte draws go through `draw`. Once the interval has passed it reseeds with a fresh `collect_seed_entropy_secure` seed hashed together with 32 bytes of its own output, and when the sources cannot answer it keeps its state and asks again on the next draw ([`src/crypto/util/rng/global/reseed.rs:23-39`](../../src/crypto/util/rng/global/reseed.rs#L23-L39 "collect_seed_entropy_secure")). `random_u64` takes words straight from the generator and never reseeds it ([`src/crypto/util/rng/global/generate.rs:78-89`](../../src/crypto/util/rng/global/generate.rs#L78-L89 "random_u64")).

On x86_64 the boot seeds it in three steps:

1. Near its end, `init_core_systems` calls `apply_boot_seed`, which hands the handoff to `log_entropy`. That applies the loader seed, when it is not all zeros, with `seed_from_bootloader`, then wipes it from the handoff with `wipe_boot_seed` ([`src/entry/security.rs:50-68`](../../src/entry/security.rs#L50-L68 "seed_from_bootloader")). `seed_from_bootloader` XORs the seed with a fresh local seed and the clock, and seeds or reseeds the generator with the result ([`src/crypto/util/rng/global/seed.rs:54-92`](../../src/crypto/util/rng/global/seed.rs#L54-L92 "seed_from_bootloader")).
2. `init_core_systems` then ends in `init_platform_baseline` ([`src/boot/main/core_init/init_core_systems.rs:72`](../../src/boot/main/core_init/init_core_systems.rs#L72 "init_platform_baseline")). That logs which CPU source answers, draws the 16-byte boot session nonce with `init_boot_session_nonce`, then the 32-byte [capability token](../overview/glossary-boot-root-record.md#capability-token) key with `init_token_signing_key` ([`src/kernel_core/init/platform/token_signing_key.rs:22-26`](../../src/kernel_core/init/platform/token_signing_key.rs#L22-L26 "init_token_signing_key")). Both draw with `get_bytes_secure`, which fails when the generator is not seeded, and either failure stops the boot. With no loader seed, the first draw tries to seed the generator with `init_rng`.
3. `init_core_services` calls `init_rng` again and [stops the boot](../overview/glossary-amnesic-boot.md#boot-stop) if it fails ([`src/kernel_core/init/entry/init_core_services.rs:44-46`](../../src/kernel_core/init/entry/init_core_services.rs#L44-L46 "init_rng")).

On aarch64 the order differs: `microkernel_init` runs `init_core_services`, and with it `init_rng`, before `init_platform_baseline` draws the nonce and the key ([`src/kernel_core/init/entry/microkernel_init.rs:64-83`](../../src/kernel_core/init/entry/microkernel_init.rs#L64-L83 "init_platform_baseline")).

`get_bytes_secure`, which draws the token key and the session nonce ([`src/security/boot_session.rs:38-39`](../../src/security/boot_session.rs#L38-L39 "get_bytes_secure")), XORs the output of the generator with one RDSEED or RDRAND word for every 8 bytes ([`src/crypto/random_api/basic.rs:46-50`](../../src/crypto/random_api/basic.rs#L46-L50 "get_bytes_secure"), `mix_hardware_entropy` in [`src/crypto/random_api/hardware_mix.rs:22-47`](../../src/crypto/random_api/hardware_mix.rs#L22-L47 "mix_hardware_entropy")). The data volume draws a fresh 12-byte nonce for each sector with `fill_random_bytes` ([`src/crypto/random_api/hardware_mix.rs:22-23`](../../src/crypto/random_api/hardware_mix.rs#L22-L23 "mix_hardware_entropy")), and the PQClean code gets its randomness from the same generator through `nonos_randombytes` ([`src/crypto/pqclean_support/random.rs:28-36`](../../src/crypto/pqclean_support/random.rs#L28-L36 "nonos_randombytes")).

The keyring, which makes wallet keys, XORs 32 bytes from `CryptoRandom` with 32 bytes it reads from RDSEED or RDRAND itself, and fails only when both sources fail (`gather_secret`, [`userland/capsule_keyring/src/entropy/gather.rs:33-64`](../../userland/capsule_keyring/src/entropy/gather.rs#L33-L64 "gather_secret")). A TLS client draws its X25519 key share, its client random and its session id with `crypto_random` (`client_flight`, [`userland/nonos_tls/src/client_flight.rs:24-37`](../../userland/nonos_tls/src/client_flight.rs#L24-L37 "client_flight")), and its P-256 key share the same way (`generate`, [`userland/nonos_tls/src/p256_share.rs:27-30`](../../userland/nonos_tls/src/p256_share.rs#L27-L30 "generate")).
