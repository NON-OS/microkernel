# Syscalls: Foreign processes

Part of [Syscalls](syscalls.md).

### Foreign processes

A supervising capsule that holds `ForeignExec`, such as the [Linux
personality](../overview/glossary-linux-personality.md#linux-personality), uses these to host
programs the kernel has not verified. They exist on x86_64 and aarch64; each
the guest register file of the architecture is in `src/arch/<arch>/guest`, behind
`src/arch/guest.rs`. On riscv64 the `foreign` module is built from
`foreign_absent.rs` instead (`src/process/mod.rs`), and every call in it returns
`ERRNO_NOSYS`, -38 ([`src/process/foreign_absent.rs:26-33`](../../src/process/foreign_absent.rs#L26-L33 "ERRNO_NOSYS")). The register words
`MkForeignContext` and `MkForeignSignal` carry are those of the architecture: on
x86_64 18 words in `struct sigcontext` order, on aarch64 34 (x0 to x30, sp, pc,
pstate), of which only N, Z, C and V are kept from pstate.

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MFSP` | `0x5053464D` | `MkForeignSpawn` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Create a process with no capabilities, supervised by the caller. |
| `MFST` | `0x5453464D` | `MkForeignStart` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Give such a process an entry point and make it runnable. |
| `MFWT` | `0x5457464D` | `MkForeignWait` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Wait for a guest to make a refused syscall; take its registers. Returns the size of the frame; 0, with nothing written, once a message comes to the inbox of the caller (`proc.<pid>`), told once a count so one left unread does not wake it again (`src/process/foreign/wait/wake_rule.rs`); ETIMEDOUT after the timeout. |
| `MFRP` | `0x5052464D` | `MkForeignReply` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Answer one parked guest with the value its `rax` receives. |
| `MFCX` | `0x5843464D` | `MkForeignContext` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Copy the registers of a parked guest out, in `struct sigcontext` order. |
| `MFSG` | `0x4753464D` | `MkForeignSignal` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:80`](../../src/syscall/contract/cap_table/mk_device.rs#L80 "MkForeignSignal") | Answer a parked guest with a context: a signal handler, or its return. |
| `MFIN` | `0x4E49464D` | `MkForeignInterrupt` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:80`](../../src/syscall/contract/cap_table/mk_device.rs#L80 "MkForeignSignal") | Stop a running guest thread at its next timer tick and hand it over parked. |
| `MPMP` | `0x504D504D` | `MkPeerMap` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Back a span of the address space of a guest with fresh frames. |
| `MPCP` | `0x5043504D` | `MkPeerCopy` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Copy bytes between the caller and a guest it supervises. |
| `MPPT` | `0x5450504D` | `MkPeerProtect` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Set the protection of pages a guest already has. |
| `MPRR` | `0x5252504D` | `MkPeerReadRows` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Read rows of guest bytes at a stride in one call, each to the same offset in the buffer of the caller; the bytes between rows are not touched. At most 4096 rows and 1 MiB a call. |
| `MPPN` | `0x4E50504D` | `MkPeerPin` | ForeignExec and GraphicsSurfaceCreate | `can_foreign_exec` and `can_surface_create` [`src/syscall/contract/cap_table/mk_device.rs:99`](../../src/syscall/contract/cap_table/mk_device.rs#L99 "can_surface_create") | Pin the pages of a guest, a whole run from a page boundary, as a surface the group of the guest owns, shared read-only with the compositor and, optionally, a display driver to scan it out; returns its handle. Refused (EPERM) for a reader that serves no `compositor` endpoint or a scanout reader that serves no display driver, a page the guest may run, or a frame another surface or a device holds; EINVAL for a page the guest has no mapping of; ENOMEM when the guests of the caller hold 16 surfaces already. |
| `MPUP` | `0x5055504D` | `MkPeerUnpin` | ForeignExec and GraphicsSurfaceCreate | `can_foreign_exec` and `can_surface_create` [`src/syscall/contract/cap_table/mk_device.rs:99`](../../src/syscall/contract/cap_table/mk_device.rs#L99 "can_surface_create") | Give up a pinned surface: no process attaches it again; a view already mapped keeps its frames until that reader lets go. `MkPeerUnmap` and `MkPeerProtect` over a pinned span unpin it first. |
| `MFTH` | `0x4854464D` | `MkForeignThread` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Start a thread inside a guest, sharing its address space. |
| `MPTL` | `0x4C54504D` | `MkPeerTls` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Set the thread pointer a guest thread wakes with. |
| `MFFK` | `0x4B46464D` | `MkForeignFork` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Make a second process holding the register state of a guest. |
| `MPUN` | `0x4E55504D` | `MkPeerUnmap` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Take pages back from a guest. |
| `MFEX` | `0x5845464D` | `MkForeignExec` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Replace the program a parked guest is running. |
| `MLRN` | `0x4E524C4D` | `MkLinuxRunNet` | none | `is_valid` [`src/syscall/contract/cap_table/mk_device.rs:105`](../../src/syscall/contract/cap_table/mk_device.rs#L105 "is_valid") | Retired: answers EINVAL before any dispatch (`src/syscall/microkernel/retired.rs`). A Linux run is no longer started again with Network; its streams go to net.anon and net.socks5 under a grant those fronts decide (`userland/capsule_linux/design/network-grant.md`). |
| `MFAF` | `0x4641464D` | `MkFamilyFact` | Network | `can_network` [`src/syscall/contract/cap_table/mk_ipc.rs:73`](../../src/syscall/contract/cap_table/mk_ipc.rs#L73 "is_valid") | A fact about the live guest family a ForeignExec holder supervises: whether a digest is among its measurements under the kinds of verification asked (local trailer 1, publisher chain 2, packages drive file 4, passed in `len`), its generation, or the argv of the supervisor as spawn set it. Only the processes registered as `net.anon` and `net.socks5` (`src/syscall/microkernel/family_fact/`). |
| `MSRV` | `0x5652534D` | `MkServeOne` | ForeignExec | `can_foreign_exec` [`src/syscall/contract/cap_table/mk_device.rs:90`](../../src/syscall/contract/cap_table/mk_device.rs#L90 "can_foreign_exec") | Serve the guest listener of this Linux run to one capsule: `linux.serve.<capsule>`, held to that capsule; only the run role, for a capsule and listing key `SERVES` pairs (`src/services/registry/serves.rs`). Returns the port. |

### Crypto

`handle_crypto_random` serves `CRND` in the kernel, at most 4096 bytes a call,
from the generator the entropy capsule seeds, and falls back to the hardware
generator (`src/syscall/dispatch/crypto/random.rs:37-51`). `CKEC` and `CMKY`
also run in the kernel. The hash, AEAD, X25519, HMAC and HKDF calls go to the
crypto capsule, and `map_capsule_error` turns its failures into errnos
([`src/syscall/dispatch/crypto/error.rs:30-47`](../../src/syscall/dispatch/crypto/error.rs#L30-L47 "map_capsule_error")). [Randomness and
cryptography](../security/randomness-and-cryptography.md#the-crypto-system-calls)
follows each call to the code that serves it.

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `CRND` | `0x444E5243` | `CryptoRandom` | none | `true` [`src/syscall/contract/cap_table/crypto.rs:25`](../../src/syscall/contract/cap_table/crypto.rs#L25 "true") | Up to 4096 random bytes. Every process may call it, as getrandom is on every OS (a project decision, 2026-11-02). |
| `CHSH` | `0x48534843` | `CryptoHash` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | Hash a buffer of up to 1 MiB with BLAKE3, SHA-256, SHA-512 or SHA3-256. |
| `CENC` | `0x434E4543` | `CryptoEncrypt` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | Encrypt with ChaCha20-Poly1305 or AES-256-GCM. |
| `CDEC` | `0x43454443` | `CryptoDecrypt` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | Decrypt with ChaCha20-Poly1305 or AES-256-GCM. |
| `CEAD` | `0x44414543` | `CryptoEncryptAad` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | AEAD encrypt with additional data, from a frame. |
| `CDAD` | `0x44414443` | `CryptoDecryptAad` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | AEAD decrypt with additional data, from a frame. |
| `CXPK` | `0x4B505843` | `CryptoX25519Public` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | The X25519 public key for a private key. |
| `CXSH` | `0x48535843` | `CryptoX25519Shared` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | An X25519 shared secret. |
| `CHMC` | `0x434D4843` | `CryptoHmacSha256` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | HMAC-SHA256. |
| `CHKF` | `0x464B4843` | `CryptoHkdfSha256` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | HKDF-SHA256. |
| `CKEC` | `0x43454B43` | `CryptoKeccak256` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | Keccak-256. |
| `CMKY` | `0x594B4D43` | `CryptoMachineKey` | Crypto | `can_crypto` [`src/syscall/contract/cap_table/crypto.rs:36`](../../src/syscall/contract/cap_table/crypto.rs#L36 "can_crypto") | A 32-byte key bound to this TPM and boot state, named by a label. |
