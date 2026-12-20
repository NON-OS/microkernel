# Proving the NØNOS kernel core: W^X and isolation

This page covers the last two of the five properties: W^X preservation and isolation preservation.

### W^X preservation

`wx_preservation` says that W^X holds at boot, that every step preserves it,
and so that no reachable state maps a page writable and executable. Every path
that writes a page-table leaf refuses a writable and executable permission:
`map_page`, `map_page_in_asid` and `update_page_flags` in
`src/memory/paging/manager/`, the ELF segment check, and, since this work,
`AddressSpace::map_page` in `src/process/address_space/ops.rs`. A surface view
is mapped `user_rw` or `user_ro`, which are never executable.

`formal_model::wx_tests` runs every one of the 65,536 `PagePermissions` words
through `is_wx_violation` and `to_pte_flags`, and every `ProtectionFlags`
value through its refusal and its encoder, and checks that no permission that
passes the refusal is encoded as a writable, executable leaf.

### Isolation preservation

![Memory between capsules](../media/diagram-formal-isolation.svg)

*Figure 6. Memory between capsules. Sources: [`formal/Formal/Proofs/Isolation.lean`](../../formal/Formal/Proofs/Isolation.lean), [`src/kernel_core/surface_registry/share/`](../../src/kernel_core/surface_registry/share/).*

The surface registry lets one capsule share a buffer with another. The
compositor depends on it. A model that left it out would prove an isolation the
kernel does not have, so the invariant states the share as an exception and
bounds it.

`isolation_preservation` says that the invariant holds at boot and that every
step preserves it. In a reachable state, two different capsules share a frame
only as views of one surface, and each of them is the owner of the surface or a
receiver the project named. A private frame is mapped in one address space at
one address. Every token is bound to its own capsule. `caps_change_only_by_target`
adds that only an operation aimed at a capsule changes its capabilities.

`formal_model::isolation_tests` runs random sequences of the real share rule
(`share/rule.rs`) and rights rules (`rights_rule.rs`, `rights_attach.rs`)
against a record of who the project ever named, and checks that no view is given
to anyone else and that teardown and release drop the rights they should.
