# capsule_proof_io: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x18`: IPC (`0x8`) and Memory (`0x10`), and
  `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, for the line that is its output
  ([Capsule.mk](../Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS"),
  [Capsule.mk](../Capsule.mk#L21 "CAPSULE_OPTIONAL_CAPS")). The kernel mirror
  (`src/userspace/capsule_proof_io/spawn.rs`) requests `Capability::IPC | Capability::Memory`
  and adds Debug only in a kernel built with `capsule-serial-debug`
  ([`spawn.rs:57-59`](../../../src/userspace/capsule_proof_io/spawn.rs#L57-L59 "requested_caps")).
- Service `service:4500:proof_io`, reply `reply:4501:endpoint.proof_io.reply`
  ([Capsule.mk](../Capsule.mk#L14-L15 "CAPSULE_SERVICE_ENDPOINT")), declared for the manifest;
  the capsule serves no IPC.
- The feature `nonos-capsule-proof-io` is in `microkernel-desktop-offline`
  ([`Cargo.toml:1174`](../../../Cargo.toml#L1174 "nonos")) and in most single-capsule and smoke
  profiles (90 feature lists in `Cargo.toml` name it). Init spawns it only in a kernel built with
  `capsule-serial-debug`, since its third step needs Debug
  ([`entry.rs:59-65`](../../../src/userspace/init/entry.rs#L59-L65 "proof_io"),
  [`entry.rs:179-181`](../../../src/userspace/init/entry.rs#L179-L181 "feature")).
- `mk/25-attest-refusal.mk` builds broken variants of it from its honest enrollment for the
  attestation-refusal test profile, which boots the spawn gate against them
  ([`25-attest-refusal.mk:1-4`](../../../mk/25-attest-refusal.mk#L1-L4 "spawn"),
  [`25-attest-refusal.mk:31-33`](../../../mk/25-attest-refusal.mk#L31-L33 "ATTEST_REFUSAL_STAMP")).

## Interface contract

The capsule serves no IPC. It is spawned once, makes a fixed sequence of syscalls from CPL 3
([`main.rs:78-124`](../src/main.rs#L78-L124 "_start")), and exits. In order:

1. `MkTimeMillis` (`mk_time_millis`) answers 1024 times without an error
   ([`main.rs:80-84`](../src/main.rs#L80-L84 "mk_time_millis")).
2. An unknown syscall tag (`0x21444142`) returns `-ENOSYS` (`-38`)
   ([`main.rs:87`](../src/main.rs#L87 "BAD_TAG")).
3. `MkDebug` with a bad pointer returns `-EFAULT` (`-14`)
   ([`main.rs:93`](../src/main.rs#L93 "MDBG_TAG")).
4. `MkDebug` with a 257-byte line, one past its 256-byte limit, returns `-EINVAL` (`-22`)
   ([`main.rs:99`](../src/main.rs#L99 "MDBG_TAG")).
5. Four retired tags (`CryptoSign`, `DebugLog`, `AdminModLoad`, the old
   `GraphicsSurfaceCreate`) each return `-ENOSYS`
   ([`main.rs:36-40`](../src/main.rs#L36-L40 "MDBG_TAG"), [`main.rs:104-107`](../src/main.rs#L104-L107 "RETIRED")).
6. `MkJob` (`mk_job`), which the capsule, having no children, must never be allowed to use
   ([`main.rs:57-74`](../src/main.rs#L57-L74 "job_refused")):
   - a pid wider than 32 bits, and ops 0 and 3, return `-EINVAL` (`-22`);
   - stop and continue on pid 1, a stop on its own pid, and a stop on a pid nothing holds,
     all return `-EPERM` (`-1`), the one answer for every pid that is not the child of the
     caller ([job control](../../../docs/kernel/job-control-stop.md)).

It then writes `[SYSCALL-PROOF] PASS ...` through the debug line and exits 0
([`main.rs:117`](../src/main.rs#L117 "PASS"), [`main.rs:124`](../src/main.rs#L124 "mk_exit")). The
aarch64 build runs its EL0 probes between the two
([`main.rs:118-123`](../src/main.rs#L118-L123 "target_arch")).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18` is the whole authority the capsule asks for: IPC and Memory.
Debug is optional (`0x100`) and present only on a `capsule-serial-debug` kernel
([`spawn.rs:59`](../../../src/userspace/capsule_proof_io/spawn.rs#L59 "serial_debug_cap")). The
kernel installs the mask from the verified manifest at spawn; the capsule cannot widen it, and
it holds no storage, network, graphics or device capability.

## Privacy and persistence

The capsule emits fixed lines only ([`main.rs:41-47`](../src/main.rs#L41-L47 "PASS")). It reads
no user data, persists nothing and holds no secrets.
