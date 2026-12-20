# Proving the NØNOS kernel core: the system and the checks before

This page covers what NØNOS is and the checks the repository ran on its own code before the proofs.

## What NØNOS is

NØNOS is an operating system for x86_64 computers. Its kernel is a capability
microkernel written in Rust. The kernel runs in ring 0. Device drivers, the
network stack, the desktop and the apps run in ring 3, each as a signed
capsule. A capsule starts with the capabilities its signed manifest asks for,
cut down by the publisher certificate and by a ceiling baked into the image,
and with nothing else. On machines with Intel VT-d or AMD-Vi enabled, the IOMMU
confines each device DMA to the buffers granted to the driver that claimed
it. A boot keeps nothing on a disk unless the person installs, and the browser
and terminal reach the network through the Nym mixnet unless the person picks
another route. [The overview](README.md) and [the architecture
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
word `install_caps` puts on a new process is under the publisher ceiling.
`Nonos.Dispatch` proves that an unregistered syscall is refused. `Nonos.Paging`
proves facts about page permission flags. The `Stark` directory proves the
field arithmetic, Merkle binding, FRI folding and constraint soundness that the
attestation verifier rests on. Each theorem in that tree has a counterpart
that checks the code, listed in its README.

Below the Lean layer, Verus and Kani check the bit operations themselves
(`verification/verus/src/capabilities.rs`, `page_permissions.rs`,
`page_global.rs`, `ipc_lengths.rs`). `verification/extraction` lowers kernel
functions through the rustc MIR with Charon and translates them to Lean with
Aeneas; at the start it covered 978 functions in 285 crates. The `userland/*_proofs` crates include the
source files of the kernel itself with `#[path]` and run them on the host with
`cargo test`; `kernel_proofs` alone has more than two thousand tests.

What the tree did not have was a model of the kernel as a whole. Each Lean
module looked at one function. None of them said what happens when spawn,
grant, revoke, map, unmap, IPC, surface sharing and teardown interleave in any
order, which is where the promises above can fail. `formal/` is that model.
