# The Verification Architecture

The layers below are ordered by the strength of the proof-to-code link, weakest
first. Each is re-checked on every push.

**Layer 0 (hygiene).** A static gate scans all production Rust under `src/` and
`userland/` and rejects panic paths (`unwrap`, `expect`, `panic!`), stub macros,
and dead-code markers. This is not a correctness proof; it is a machine-enforced
invariant that the production surface contains no panic path and no stubbed
logic.

**Layer 1 (runnable proofs over real source).** Host crates include the actual
kernel and capsule source unmodified through Rust `#[path]` mechanism and
execute it under `cargo test`, asserting concrete guarantees: VFS store and
path-canonicalization invariants, protocol-codec robustness against hostile
input, caller-attestation rejecting impersonation, and differential and random
fuzz proofs establishing that parsers neither panic nor violate invariants over
millions of inputs. Cryptographic primitives are checked against published
known-answer vectors (FIPS 180-4, FIPS 202, RFC 8439, RFC 8032, and others),
each with tamper rejection.

**Layer 1b (bounded model checking).** Kani harnesses exhaustively check
functions over all inputs within a bound; notably, the untrusted
attestation-trailer deserializer is proven *total*, i.e. it terminates without
panic on every input up to the bound.

**Layer 2 (Lean specification).** The abstract security theorems (§4).

**Layer 2b (Verus refinement).** SMT-checked proofs over the real Rust
semantics that the bit-level implementation satisfies the Lean specification
(§5).

**Layer 2c (mechanical extraction).** Real functions lowered from compiler MIR
into Lean and proven there (§5), the tightest link.

# The Lean Specification Corpus

The corpus expresses each trusted-path invariant as an admissible theorem
(Definition 1). A representative selection is stated formally; each is a theorem
in the named module, verified with $\mathrm{Ax}(T) \subseteq \mathcal{S}$.

## Capability delegation

Capabilities are single bits of an authority word. For words $x, m \in
\mathbb{N}$ define the *submask* relation $x \sqsubseteq m \iff \forall i,\;
\mathrm{testBit}(x,i) \Rightarrow \mathrm{testBit}(m,i)$, and grant
$\mathrm{add}(b, c) = b \lor 2^{c}$.

**Theorem 2 (Delegation confinement; `CapMask.subset_no_extra`).**
For all masks $\mathit{child}, \mathit{parent}$ and every capability index $c$,
$$
  \mathit{child} \sqsubseteq \mathit{parent} \;\wedge\;
  \neg\,\mathrm{has}(\mathit{parent}, c)
  \;\Longrightarrow\; \neg\,\mathrm{has}(\mathit{child}, c).
$$
A delegated authority never carries a capability its grantor lacks; combined
with transitivity of $\sqsubseteq$ (`subset_trans`), authority only ever narrows
along a delegation chain.

**Theorem 3 (Grant is monotone and non-aliasing; `CapMask.has_add_other`,
`add_monotone`).** For $c \neq d$, $\mathrm{has}(\mathrm{add}(b,d), c) =
\mathrm{has}(b, c)$, and $\mathrm{has}(b,d) \Rightarrow
\mathrm{has}(\mathrm{add}(b,c), d)$: granting one capability neither adds nor
removes any other, and never revokes.

## The user/kernel boundary

Let $U = \texttt{0x7FFF\_FFFF\_FFFF}$ be the canonical user ceiling and
$M = 2^{26}$ the maximum copy length. The range check $\mathrm{check}(a, \ell)$
mirrors `src/usercopy/policy.rs` and returns a page span or an error.

**Theorem 4 (Boundary confinement; `UserCopy.accepted_within_user`,
`accepted_nonzero_addr`, `accepted_aligned`).** If $\mathrm{check}(a, \ell)$
accepts with span $[s, e]$ (page bases), then $a \neq 0$, $s \equiv e \equiv 0
\pmod P$, and $e \le U$. Consequently every address the copy will touch lies
strictly inside user space: it can reach neither the null page below nor kernel
memory above.

## Anti-rollback, and a concrete refinement

Let a monotone floor $f \in \mathbb{N}$ record the minimum admissible version.

**Theorem 5 (No rollback; `AntiRollback.no_rollback_after_boot`).** Once a
version $v$ is accepted (so $v \neq 0$ and $v \ge f$) and the floor is raised to
$\max(f, v)$, every strictly smaller version $w < v$ is thereafter refused; the
floor never decreases over any trace (`floor_never_decreases_over_any_trace`).

The abstract statement is connected to the executable branch structure by a
refinement.

**Theorem 6 (Concrete refinement; `AntiRollbackState.refines_abstract`).** Let
$\mathrm{check}_{\mathrm{c}}$ be the four-branch `check_kernel_version` of the
bootloader, with its trust gating (uninitialized-and-no-TPM refuses all;
version zero refused). For an initialized state,
$$
  \mathrm{check}_{\mathrm{c}}(s, v) = \mathsf{ok}
  \;\Longleftrightarrow\;
  \mathrm{Accepts}(\pi(s), v),
$$
where $\pi$ projects the concrete state onto the abstract floor and
$\mathrm{Accepts}$ is the abstract predicate of Theorem 5. Thus the abstract
no-rollback theorem holds of the real control flow of the code.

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
