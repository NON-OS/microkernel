# capsule_proof_io: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x18`: IPC (`0x8`) and Memory (`0x10`), and
  `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, for the line that is its output.
  The kernel mirror (`src/userspace/capsule_proof_io/spawn.rs`) requests
  `Capability::IPC | Capability::Memory` and adds Debug only in a kernel built
  with `capsule-serial-debug`.
- Service `service:4500:proof_io`, reply `reply:4501:endpoint.proof_io.reply`,
  declared for the manifest; the capsule serves no IPC.
- The feature `nonos-capsule-proof-io` is in `microkernel-desktop-offline` and
  in most single-capsule and smoke profiles, so nearly every image spawns it.
- `mk/25-attest-refusal.mk` builds broken variants of it from its honest
  enrollment for the attestation-refusal test profile, which boots the spawn
  gate against them.

## Interface contract

The capsule serves no IPC. It is spawned once, makes a fixed sequence of
syscalls from CPL 3 ([`src/main.rs`](../src/main.rs)), and exits. In order:

1. `MkTimeMillis` (`mk_time_millis`) answers 1024 times without an error.
2. An unknown syscall tag (`0x21444142`) returns `-ENOSYS` (`-38`).
3. `MkDebug` (`mk_debug`) with a bad pointer returns `-EFAULT` (`-14`).
4. `MkDebug` with a 257-byte line, one past its 256-byte limit, returns
   `-EINVAL` (`-22`).
5. Four retired tags (`CryptoSign`, `DebugLog`, `AdminModLoad`, the old
   `GraphicsSurfaceCreate`) each return `-ENOSYS`.
6. `MkJob` (`mk_job`), which the capsule, having no children, must never be
   allowed to use:
   - a pid wider than 32 bits, and ops 0 and 3, return `-EINVAL` (`-22`);
   - stop and continue on pid 1, a stop on its own pid, and a stop on a pid
     nothing holds, all return `-EPERM` (`-1`), the one answer for every pid
     that is not the child of the caller (docs/kernel/job-control-stop.md).

It then writes `[SYSCALL-PROOF] PASS ...` with `MkDebug` and exits 0.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18` is the whole authority the capsule asks for: IPC
and Memory. Debug is optional (`0x100`) and present only on a
`capsule-serial-debug` kernel. The kernel installs the mask from the verified
manifest at spawn; the capsule cannot widen it, and it holds no storage,
network, graphics or device capability.

## Privacy and persistence

The capsule emits fixed lines only. It reads no user data, persists nothing and
holds no secrets.
