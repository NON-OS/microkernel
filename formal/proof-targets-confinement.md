# Proof targets: extraction E7 and E8, and kernel contracts

Integrity and confinement of `life::run`, the class mask change, and the contracts that have no model yet.

### E7. Integrity and confinement of `life::run`: proved

`NonosExtraction/CapCoreLifeIntegrityRefinement.lean`. Through
`run_refines`, the specification `slot_integrity` and
`authority_confinement` hold of the extracted `life::run`: a successful call
that changes a capability slot of an existing object was made possible by
an acting process holding a capability to it (`run_slot_integrity`, under
`Formal.Cap.Inv` of the state before), and a call keeps every holding inside
a transfer-closed policy that covered the holdings before it
(`run_confined`, under `IpcInv`). `CapCoreLifeBadgeRefinement.lean` adds
`run_badge` (a call keeps `BadgeInv`: a badged capability traces back to a
mint from an unbadged one), `run_label_confined` (holdings stay within a
labelled policy, new objects labelled by their one holder) and
`run_obj_integrity` (notification words, thread levels and memory objects
change only on authority over them). `runs_reachable`
(`CapCoreLifeRunsRefinement.lean`): runs of every entry but create, the last leave included, from a `Ready` state
with a reachable abstraction stay so. Axioms as for `run_refines`.

### E8. The class mask change refines `maskSet`: proved

`NonosExtraction/CapCoreMaskRefinement.lean`, over the extracted
`core::mask::narrow` that `held::set_class_mask` reaches. `narrow_spec`:
from `Good` tables in which a running thread acts on the table, `narrow`
writes the new mask, deletes through `step` every capability it shuts out,
and the result is a chain of `Step.delete`s of that process, each labelled
(`DelChain`), then `Step.maskSet` labelled, leaving that step post state. The kernel writes the
mask before the Deletes and the specification after them; the two orders
agree because a Delete reads no mask (`deletePost_maskSetPost`). Named
premises: the mask stays within the ceiling, and the clock has room for one
tick per slot. `set_mask_refines` (`CapCoreSetMaskRefinement.lean`) carries
it to the whole extracted `set_mask`: not owned, nothing changes; owned, the
chain and `maskSet` end in `absI` of the state after, the one `cancel_gone`
waking the waiters the spec Deletes wake (`cancel_gone_abs`).

## Kernel contracts without a model

### K1. Freeing an address space

`memory::paging::manager::cleanup_address_space_keeping` is an unsafe fn.
Its contract: no CPU runs on the tables of the space or will switch to them,
nothing reads or writes its frames from elsewhere (a foreign guest
supervisor copy), and every frame another process still maps is in `keep`,
sorted. Taking the space out of the manager stops new switches and maps; it
cannot stop a CPU already on it. Its two callers discharge it by argument
(process release after the last thread of the group is off every CPU, under
`without_peer_calls`, with `take_kept` sorted list; the relocation attack
on a space it made and never ran). Open: a model of the paging
manager table and the CPUs' current spaces in which the release order
(finalize, then release) is shown to establish the first clause.
