# Proving the NØNOS kernel core: the system and the checks before

This page covers what NØNOS is and the checks the repository ran on its own code before the proofs.

## What NØNOS is

NØNOS is an operating system for x86_64 computers. Its kernel is a capability
microkernel written in Rust. The kernel runs in ring 0. Device drivers, the
network stack, the desktop and the apps run in ring 3, each as a signed
capsule. A capsule starts with the capabilities its signed manifest asks for,
cut down by the publisher certificate
([caps_bits.rs:29](../../src/security/capsule_manifest/verify/caps_bits.rs#L29 "within_ceiling"))
and by a ceiling baked into the image
([rule.rs:27](../../src/security/image_ceiling/rule.rs#L27 "gate")), and with nothing else. On machines with Intel VT-d or AMD-Vi enabled, the IOMMU
confines each device DMA to the buffers granted to the driver that claimed
it ([decide.rs:30](../../src/hardware/broker/confine/decide.rs#L30 "Confine")). A boot keeps nothing on a disk unless the person installs
([persist_gate.rs:32](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L32 "may_persist")), and the browser
and terminal reach the network through the Nym mixnet unless the person picks
another route ([choice.rs:65](../../userland/route_choice/src/choice.rs#L65 "Nym")). [The overview](README.md) and [the architecture
page](architecture.md) give the full picture.

![The kernel in ring 0 and everything else in ring 3](../media/diagram-layers.svg)

*Figure 1. The kernel in ring 0 and everything else in ring 3. Source: [`docs/overview/architecture.md`](architecture.md).*

A kernel like this makes a small number of promises that everything else
depends on. A capsule holds only the authority it was admitted with. A system
call reaches its handler only if the caller holds the capability the call
needs. No page is writable and executable at once. One capsule cannot read or
write the memory of another capsule, except through a surface the project chose to
share. These are the properties this account is about.

## The checks that existed before

The repository already checked a great deal about its own code before the work
described here. There are four kinds of check, and Figure 2 shows how they
relate.

![What is proven, and about what](../media/diagram-formal-layers.svg)

*Figure 2. What is proven, and about what. Sources: [`formal/README.md`](../../formal/README.md), [`verification/lean/README.md`](../../verification/lean/README.md).*

When this work started, `verification/lean` held 191 Lean modules with 1,503
theorems in 21,474 lines. Each module models one mechanism. `Nonos.SpawnCaps` proves that the
word `install_caps` puts on a new process is under the publisher ceiling
([SpawnCaps.lean:79](../../verification/lean/Nonos/SpawnCaps.lean#L79 "installed_within_ceiling")).
`Nonos.Dispatch` proves that an unregistered syscall is refused
([Dispatch.lean:35](../../verification/lean/Nonos/Dispatch.lean#L35 "unregistered_denied")). `Nonos.Paging`
proves facts about page permission flags
([Paging.lean:32](../../verification/lean/Nonos/Paging.lean#L32 "subset_refl")). The `Stark` directory proves the
field arithmetic, Merkle binding, FRI folding and constraint soundness that the
attestation verifier rests on. Each theorem in that tree has a counterpart
that checks the code, listed in its README.

Below the Lean layer, Verus and Kani check the bit operations themselves
([`verification/verus/src/capabilities.rs`](../../verification/verus/src/capabilities.rs#L32 "has"), `page_permissions.rs`,
`page_global.rs`, `ipc_lengths.rs`). `verification/extraction` lowers kernel
functions through the rustc MIR with Charon and translates them to Lean with
Aeneas ([README.md:10](../../verification/extraction/README.md#L10-L13 "Charon")); at the start it covered 978 functions in 285 crates. The `userland/*_proofs` crates include the
source files of the kernel itself with `#[path]` and run them on the host with
`cargo test`; `kernel_proofs` alone has more than two thousand tests.

What the tree did not have was a model of the kernel as a whole. Each Lean
module looked at one function. None of them said what happens when spawn,
grant, revoke, map, unmap, IPC, surface sharing and teardown interleave in any
order, which is where the promises above can fail. `formal/` is that model.
