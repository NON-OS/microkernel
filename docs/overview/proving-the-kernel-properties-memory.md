# Proving the NØNOS kernel core: W^X and isolation

This page covers the last two of the five properties: W^X preservation and isolation preservation.

### W^X preservation

`wx_preservation` ([Headline.lean:198](../../formal/Formal/Headline.lean#L198 "wx_preservation")) says that W^X holds at boot, that every step preserves it,
and so that no reachable state maps a page writable and executable. Every path
that writes a page-table leaf refuses a writable and executable permission:
`map_page` ([map.rs:78](../../src/memory/paging/manager/mapping/map.rs#L78 "is_wx_violation")), `map_page_in_asid`
([map_in_asid.rs:81](../../src/memory/paging/manager/mapping/map_in_asid.rs#L81 "is_wx_violation")) and `update_page_flags`
([update.rs:37](../../src/memory/paging/manager/protection/update.rs#L37 "is_wx_violation")) in
`src/memory/paging/manager/`, the ELF segment check, and, since this work,
`AddressSpace::map_page` in `src/process/address_space/ops.rs`
([ops.rs:86](../../src/process/address_space/ops.rs#L86 "is_wx_violation")). A surface view
is mapped `user_rw` or `user_ro`, which are never executable
([map_frames.rs:45](../../src/kernel_core/surface_registry/share/map_frames.rs#L45 "user_rw")).

`formal_model::wx_tests` runs every one of the 65,536 `PagePermissions` words
([wx_tests.rs:36](../../userland/kernel_proofs/src/formal_model/wx_tests.rs#L36 "bits"))
through `is_wx_violation` and `to_pte_flags`, and every `ProtectionFlags`
value through its refusal and its encoder, and checks that no permission that
passes the refusal is encoded as a writable, executable leaf.

### Isolation preservation

![Memory between capsules](../media/diagram-formal-isolation.svg)

*Figure 6. Memory between capsules. Sources: [`formal/Formal/Proofs/Isolation.lean:27`](../../formal/Formal/Proofs/Isolation.lean#L27 "Iso"), [`src/kernel_core/surface_registry/share/rule.rs:63`](../../src/kernel_core/surface_registry/share/rule.rs#L63 "may_attach").*

The surface registry lets one capsule share a buffer with another. The
compositor depends on it. A model that left it out would prove an isolation the
kernel does not have, so the invariant states the share as an exception and
bounds it.

`isolation_preservation` ([Headline.lean:268](../../formal/Formal/Headline.lean#L268 "isolation_preservation")) says that the invariant holds at boot and that every
step preserves it. In a reachable state, two different capsules share a frame
only as views of one surface, and each of them is the owner of the surface or a
receiver the project named. A private frame is mapped in one address space at
one address. Every token is bound to its own capsule. `caps_change_only_by_target`
([Headline.lean:219](../../formal/Formal/Headline.lean#L219 "caps_change_only_by_target")) adds that only an operation aimed at a capsule changes its capabilities.

`formal_model::isolation_tests`
([mod.rs:55](../../userland/kernel_proofs/src/formal_model/mod.rs#L55 "isolation_tests")) runs random sequences of the real share rule
([rule.rs:45](../../src/kernel_core/surface_registry/share/rule.rs#L45 "name")) and rights rules
([rights_rule.rs:54](../../src/kernel_core/surface_registry/share/rights_rule.rs#L54 "grant"), `rights_attach.rs`)
against a record of who the project ever named, and checks that no view is given
to anyone else and that teardown and release drop the rights they should.
