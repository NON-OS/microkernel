## The hardware broker

**Theorem 7 (Bounded, owned DMA; `DmaMap.accepted_*`).** An admitted DMA mapping
is page-aligned and non-empty, its device is claimed by exactly the calling
process, its claim epoch equals the request (so a stale claim cannot be
replayed), and its page count is within the device class limit. No caller can
program a device to transfer outside a window it currently and legitimately
owns.

**Theorem 8 (MSI-X exclusion; `MsixExclusion.no_protected_byte_mapped`).** Let a
requested MMIO mapping be clamped against a protected region $[r_s, r_e)$ by
pulling its end down to $\lfloor r_s \rfloor_P$ on overlap. Then no address the
clamped mapping covers lies in $[r_s, r_e)$: a raw BAR mapping can never reach a
byte of the MSI-X table or PBA, whether the request straddled the region or
began inside it (in which case the safe length is zero).

## The loader and the W^X invariant

**Theorem 9 (Program-header bounds; `ElfPhdr.accepted_table_in_bounds`).** An
accepted non-empty program-header table satisfies $\mathit{off} + s \cdot n \le
|\mathit{image}|$ with $s$ the exact entry size and no address-type overflow, so
every one of its $n$ headers is an in-bounds read.

**Theorem 10 (Bounded relocation writes; `ElfReloc.written_is_aligned_and_covered`,
`aligned_word_in_one_page`, `piece_in_page`).** The loader writes RELATIVE
relocations only, each one eight-byte word; a written word is eight-byte aligned
and lies inside a writable segment, every other place is refused and every other
type writes nothing; an aligned word never crosses a page, and every piece the
store splits a span into stays inside its page, so a relocation writes one
frame.

## Resource allocation and dispatch

**Theorem 10a (Process identifiers; `PidAlloc.chosen_pid_ne_zero`,
`chosen_pid_inactive`).** The identifier the selector returns is never the
reserved value zero and is not already live, and the counter stored back never
wraps to zero, so two processes never share an identifier.

**Theorem 10b (Syscall dispatch; `SyscallRoute.route_unclaimed_is_enosys`,
`route_earlier_shadows`, `route_append_stable`).** Every system call has exactly
one owner, decided by the fixed order of the handler groups: an unclaimed number
is refused with the error sentinel, the first group to claim a number decides the
result, and appending a new subsystem cannot capture a number an existing one
already owns.

## The multisignature and the Wi-Fi trusted path

**Theorem 10c (Threshold authority; `MultiSig.valid_config`,
`threshold_backed_by_distinct_authorized`).** A multisignature configuration is
accepted only as a well-formed $k$-of-$n$ with $1 \le k \le n$ within the signer
cap, a signature is recorded only from an authorized signer who has not already
signed, and a met threshold is therefore backed by at least $k$ distinct
authorized signatures, never by duplicates or outsiders.

**Theorem 10d (WPA2 handshake and replay; `Wpa2Handshake.install_requires_valid_msg3`,
`CcmpReplay.no_redelivery`).** The Wi-Fi supplicant installs keys only on a
message 3 whose integrity code verifies under the derived key and whose nonce
repeats the bound authenticator nonce, and a received packet number is delivered
at most once: once processed, the same number is never fresh again, so a captured
frame replayed cannot advance the connection.

## Memory management

The allocator and page-table invariants underwrite every other guarantee, since
a proof about a mapping is only meaningful if the mapping is what the proof
assumes.

**Theorem 10e (Physical frame allocation; `Buddy`, `Bitmap`).** The buddy
allocator returns an aligned block of the requested order that lies inside the
managed region, and the index of the frame bitmap arithmetic is a bijection between a
frame number and its bit position, so a frame is neither double-allocated nor
lost. Freeing a block restores exactly the bits its allocation cleared.

**Theorem 10f (Reference counting and copy-on-write; `Refcount`, `Cow`).** A
shared page is copied before the first write and never before, and a page whose
reference count reaches zero is reclaimed exactly once; the count is a faithful
tally of the live references, so no page is freed while a mapping still names it
and none leaks after the last is dropped.

**Theorem 10g (Address-space structure; `Vma`, `PageTable`, `Tlb`).** The
virtual-memory-area list holds pairwise-disjoint ranges, so no two regions of an
address space overlap; a page-table walk and its inverse agree; and a
translation-lookaside-buffer entry is invalidated whenever the mapping it caches
is changed, so a stale translation is never observed.

**Theorem 10h (Memory grants; `MemGrant`, `Interval`).** A grant of a memory
region confers access to exactly that interval and no superset, and the
interval algebra the broker uses to decide containment and overlap is sound:
containment is transitive and overlap is symmetric and decidable, so a grant
check cannot be fooled into admitting an out-of-range access.
