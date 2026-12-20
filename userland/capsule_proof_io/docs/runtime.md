# capsule_proof_io: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

Spawned once at boot by the verified path. It takes no input, runs the checks in
`_start`, writes one `[SYSCALL-PROOF]` line and exits. It is not restarted and
leaves no open endpoint.

## Failure model

At the first failing check it writes `[SYSCALL-PROOF] FAIL <step>` with `MkDebug`
and exits with the step number (1 to 6). Because Debug is optional, on a kernel
without it `MkDebug` is refused before it reads its arguments: step 3 then gets
`-EPERM`, not `-EFAULT`, the run ends at exit 3, and the FAIL line of that step is
refused too.

## Current implemented surface

The five checks above, in order, in [`src/main.rs`](../src/main.rs). Nothing else: no IPC handler,
no second code path.

## Wire format

None. The capsule exposes no IPC endpoint and defines no message layout. Its
only output is the fixed `[SYSCALL-PROOF]` text line written through `MkDebug`.

## State ownership

Stateless. No heap use beyond the static byte strings; no files, no sessions, no
shared memory.

## Operating rules

- Built from its honest enrollment. `mk/25-attest-refusal.mk` builds
  deliberately broken variants from the same source for the attestation-refusal
  profile; those must be refused by the spawn gate.
- No test or smoke script reads the `[SYSCALL-PROOF]` line; the exit status is
  the signal.
