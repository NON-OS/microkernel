## Synchronization

Every lock in the kernel carries a proof that it provides the exclusion its
callers assume, which is the property that makes the concurrent reasoning above
valid.

**Theorem 10i (Mutual exclusion; `Spinlock`, `Mutex`, `Ticket`).** At most one
thread holds the lock at any time; a ticket lock additionally serves waiters in
arrival order, so acquisition is fair and starvation-free. The lock and unlock
operations are inverses on the held state.

**Theorem 10j (Sequence lock; `Seqlock`).** The sequence lock even-odd
counter discipline lets a reader detect any writer that overlapped its critical
section, so a torn read is always caught and retried rather than returned. The
kernel `SeqLock` follows it, and so does the clock page, written by `publish`
and read by the C library.

**Theorem 10k (Futex; `Futex`).** The futex wait queue releases waiters in
first-in first-out order and a wake never loses a waiter that was enqueued
before it.

**Theorem 10l (Barriers; `Barrier`).** A barrier releases no participant until
all have arrived, and once released it resets cleanly for the next round, so no
thread races ahead of a phase boundary.

## Concurrent reclamation and lifecycle

**Theorem 10m (Epoch reclamation; `Epoch`).** Under the epoch scheme a fresh
reader always enters the current epoch and never the previous one, so the count
of readers in the old epoch only ever falls; reclamation of that epoch is safe
once the count reaches zero, and a grace period, being a sequence of exits from a
count that never grows, always terminates.

**Theorem 10n (Process teardown; `Reaper`, `Spawn`).** A reaped process releases
every resource it held exactly once, and the spawn admission accumulates only
capabilities the policy authorizes, so a process begins with no authority it was
not granted and ends holding none.

## Interprocess communication and scheduling

**Theorem 10o (Message and endpoint invariants; `Ipc`, `Endpoint`, `Ring`).** A
message accepted for delivery has a length within the endpoint bound, the ring
buffer that carries it never reports full while it can still admit an entry and
never overwrites an unconsumed one, and an endpoint delivers a message only to a
holder of the matching receive authority.

**Theorem 10p (Fair scheduling and rate limiting; `Scheduler`, `Priority`,
`Quota`, `TokenBucket`).** the priority walk of the scheduler selects a runnable
thread of the highest ready class and never starves a lower class indefinitely
under the aging discipline; a quota is a monotone ceiling that admits a request
only while consumption stays under it; and the token-bucket limiter admits
traffic at no more than the configured long-run rate while permitting a bounded
burst.

## Cryptographic structure and key lifecycle

**Theorem 10q (Nonce and randomness discipline; `Nonce`, `Rng`, `Crypto`).** A
composed nonce is injective in its counter within a timestamp, so two draws in
the same interval never collide and the counter is recoverable; the
random-number interface never returns from an uninitialized pool; and the
crypto-facing length and domain invariants the higher layers rely on hold.

**Theorem 10r (Signing-key lifecycle; `SigningKey`, `KeyLifecycle`).** A signing
key is honored only within its validity window and only if it has not been
revoked and its rollback index has not regressed; a key past its window, revoked,
or presenting a stale index is refused, and the per-boot session key and nonce
scope every mint to the boot that issued it.

## Zeroization and residue

**Theorem 10s (No cross-lifetime residue; `Zeroization`, `Zeroize`).** Freed
memory is scrubbed before it can be reallocated, so no byte of a previous
the data of tenant survives into a later allocation; the scrub covers the whole region
and leaves no tail, which is the property the RAM-resident, leave-nothing-behind
model depends on.

## Filesystem, paths, and parsers

**Theorem 10t (Path safety and store operations; `Vfs`, `Path`, `BlockIO`).**
Path canonicalization resolves to a location inside the permitted subtree and the
read-only `/capsules` guard resists slash-smuggling and traversal, so no crafted
path escapes its jail; the block-store operations preserve the on-disk invariant
that an accepted request stays within the device, round-tripping through the
store without corruption.

**Theorem 10u (Network parser totality; `NetParse`, `UsbHid`).** The network and
human-interface parsers are total over hostile input: they terminate without
panic and never read past the frame they were given, on every input, so a
malformed packet or descriptor is rejected rather than able to derail the
handler.

**Theorem 10v (IOMMU mapping discipline; `Iommu`).** An IOMMU mapping, where the
backend is engaged, grants a device access to exactly the pages the broker
authorized and no others, so a device cannot address memory outside a window it
was explicitly given; where the backend is not engaged the guarantee reduces to
the software bounds of Theorem 7, as the scope section records.
