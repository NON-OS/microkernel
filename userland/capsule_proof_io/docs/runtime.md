# capsule_proof_io: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

Spawned once at boot by the verified path, in a `capsule-serial-debug` kernel
([`entry.rs:179-181`](../../../src/userspace/init/entry.rs#L179-L181 "feature")). It
takes no input, runs the checks in `_start`, writes one `[SYSCALL-PROOF]` line and exits
([`main.rs:78-124`](../src/main.rs#L78-L124 "_start")). It is not restarted and leaves no open
endpoint.

## Failure model

At the first failing check it writes `[SYSCALL-PROOF] FAIL <step>` through the debug line and
exits with the step number, 1 to 6 ([`main.rs:81-115`](../src/main.rs#L81-L115 "debug_line")).
Because Debug is optional, on a kernel without it the debug call is refused before it reads its
arguments: step 3 then gets `-EPERM`, not `-EFAULT`, the run ends at exit 3, and the FAIL line
of that step is refused too. That is why init starts it only where Debug is granted
([`entry.rs:59-62`](../../../src/userspace/init/entry.rs#L59-L62 "proof_io")).

## Current implemented surface

The six checks above, in order, in [`src/main.rs`](../src/main.rs). On x86_64 nothing else: no
IPC handler. The aarch64 build adds its EL0 probes after the PASS line
([`main.rs:118-123`](../src/main.rs#L118-L123 "target_arch")).

## Wire format

None. The capsule exposes no IPC endpoint and defines no message layout. Its only output is the
fixed `[SYSCALL-PROOF]` text line ([`main.rs:41-47`](../src/main.rs#L41-L47 "PASS")).

## State ownership

Stateless. No heap use beyond the static byte strings; no files, no sessions, no shared memory.

## Operating rules

- Built from its honest enrollment. `mk/25-attest-refusal.mk` builds deliberately broken
  variants from the same enrollment for the attestation-refusal profile; those must be refused
  by the spawn gate ([`25-attest-refusal.mk:31-33`](../../../mk/25-attest-refusal.mk#L31-L33 "ATTEST_REFUSAL_STAMP")).
- The exit status is the signal, and the aarch64 boot checks also read the line
  ([`firmware_checks.py:40`](../../../scripts/aarch64_boot_checks/firmware_checks.py#L40 "SYSCALL_PROOF")).
