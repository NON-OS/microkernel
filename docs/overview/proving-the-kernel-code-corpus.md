# Proving the NØNOS kernel core: growing the corpus

This page covers how the corpus of proofs grows.

## Growing the corpus

The same work added to the two older trees.

`verification/lean` gained nine modules, each about code that had no Lean
model:

- `GrantEnvelope`, the grant rule and its envelope. It proves that no
  sequence of passing grants takes a process past its envelope and keeps the
  counterexample to the old rule as a theorem.
- `SecretLog`, the spawn rule that withholds Debug from a holder of keys,
  input or a device secret. It removes Debug and nothing else, and only from
  such a holder.
- `ProfileTrim`, the boot profile trim. No capsule keeps Network on an
  offline boot, and the secret bits pass through untouched.
- `ImageCeilingGate`, the image ceiling gate. It admits a request exactly
  when nothing is over the ceiling, and names only forbidden bits.
- `AllowlistBits`, its allowlist bitmaps. The derived list answers
  exactly what the capability tables answered, for every slot and both
  launcher answers.
- `ShareRights`, the surface share rights. Teardown and release drop the
  rights they should, a receiver view always comes from a recorded right, and
  no surface exceeds its receiver limit.
- `InheritBound`, what a process the kernel creates inherits. None starts
  with Admin or any other bit the ambient set forbids.
- `ResolverChain`, the five checks of the resolver. A stale epoch, a foreign ASID
  or a token from another boot is refused.
- `WordSet`, the bit-set lemmas the others share.

On 2026-12-19 the corpus holds 198 modules and 1,586 theorems (`lean_specification` in `verification/evidence/EVIDENCE.json`), `RevokeBound` among them for the revoke rule below.

The extraction tier grew through `tools/extraction/sweep.py`. The script
builds a crate around a kernel file, lowers it with Charon, translates it
with Aeneas and keeps the file only if every stage succeeds. Run over 196
candidate files, it kept 117. Nine of those produced Lean that does not
type-check and two collided with an existing crate name, so 106 were added.
Each new crate regenerates from the kernel source without a byte of
difference. The sweep took the tier from 285 crates and 978 extracted functions to 391
and 1,169, and the whole project builds with no `sorry`. Deleting kernel code
that nothing called later retired the crates that mirrored it, so on
2026-12-20 the tier has 341 crates and 1,040 functions, every one named by a
theorem ([`tools/ratchets/proven_floors.py:28-81`](../../tools/ratchets/proven_floors.py#L28-L81 "FLOOR")). Six library
functions that Aeneas leaves opaque in the new crates are listed in
`verification/extraction/ASSUMPTIONS.md` with what each one models.

Several of the new crates carry rules this page is about, and their proofs go past the generated ones. Nine boolean rules have closed forms proven, with the security property each implies: no unconfined DMA in a production image, a hardened boot never shares an isolation group, keeping never turns off within a boot, an unmap always invalidates the IOMMU caches. Fifteen more rules carry properties proven on the extracted code. The
hardware broker always clears Bus Master when a driver claims a device, and
memory decoding too for a port-only claim. Decoding is off while a BAR is
sized. A wiped device leaves with no function reset pending and no snoop
bypass. A range whose end overflows 64 bits is treated as touching the
interrupt and device windows, so it is refused. A capsule that does not hold
a device reads its base address as zero. A command ring is never both empty
and full, and page-table address fields never carry a flag bit.
`CapabilityGrantRuleRefinement` proves that the extracted `may_grant` and
`within_envelope` compute exactly the `GrantEnvelope` model for all 64-bit
inputs. `ImageCeilingRuleRefinement` proves the same of the
extracted `over`. The theorems about the models therefore hold of the code
rustc compiles for the kernel.
