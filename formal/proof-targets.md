# Proof targets

Theorem statements for the extracted kernel, each marked proved or open,
with its module, its premises and the live caller that makes it matter. A
proof is accepted only when `lake build` in its project has zero errors and its
`#print axioms` shows nothing beyond `propext`, `Classical.choice` and
`Quot.sound` (formal/: `scripts/check_axioms.sh`; extraction:
`tools/ratchets/stated_axioms.py`). A statement may not be weakened to make it
provable: change it here first, with the reason, and have it reviewed again.

## Parts

- [Extraction E1 to E4: the ACPI gate, slices, RAM runs and revoke](proof-targets-extraction.md)
- [Extraction E5 and E6: create, and thread members](proof-targets-create-members.md)
- [Extraction E7 and E8, and kernel contracts without a model](proof-targets-confinement.md)

## Spec (formal/Formal/Cap)

The specification targets, F1 to F6, are on [their own page](proof-targets-spec.md).
