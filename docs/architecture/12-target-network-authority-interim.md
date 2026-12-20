# Network authority: the design and the interim fronts

The shape of the design, and how the anonymity fronts carry the network authority until netgrant exists.

## Design

The shape: **the kernel supplies facts, and a userland authority decides and grants.** The kernel never parses a Linux policy, and the personality never holds Network.

It arrives in two stages:

- **Interim, on the current IPC.** This stage is implemented first. The two anonymity fronts, `net.anon` and `net.socks5`, are themselves the grant authority. They share one pure decision crate, `userland/linux_net_grant`, and read the facts they need through one kernel call, `MkFamilyFact`. There is no separate grant service: with no capability object to hand over today, a separate service would add a capsule to enrol and an IPC hop on the way to every stream.
- **Target, once capabilities exist.** A separate grant service, **netgrant**, makes the decision and hands the personality a capability; the fronts keep only the enforcement. The reasons, weighed against the extra hop and the extra capsule, are in "The target: netgrant" below.

The registry rule, the kernel facts and the removal of Network from the personality are common to both stages.

## Interim: the anonymity fronts as the authority

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
  participant P as personality
  participant K as kernel
  participant F as net.anon or net.socks5
  P->>F: grant request (policy, or box run)
  F->>K: MkFamilyFact(sender, 1 or 3)
  F->>K: MkFamilyFact(sender, 2)
  F->>F: record row (supervisor, generation, policy digest or box destinations)
  P->>F: open stream (host, port)
  F->>K: MkFamilyFact(sender, 2)
  F->>F: row present, generation live, destination allowed
  F-->>P: stream
```

### The facts the kernel supplies

One call, `MkFamilyFact(pid, what, ptr, len)` with tag `MFAF`. Only the process registered as `net.anon` or `net.socks5` may make it. `pid` names the supervisor of a guest family; a front takes it from the kernel-stamped sender of the request it is serving, never from a payload. The call answers three questions:

| `what` | Answer | Use |
|---|---|---|
| 1 | Whether a given digest is in the measured set of the live family, and its kind there: program, policy or local build | A policy grant is accepted only for a policy proved for a program the family runs; the kind tag, kept only in the table of the kernel, stops a policy digest from passing as a program digest or the reverse ([15-decisions.md](15-decisions.md)) |
| 2 | the generation of the live family: a monotonic `u64` the kernel sets when it reserves the family, never reused | Every grant row records it; a row whose generation is no longer live is dead, so no grant outlives its family, and a reused pid or a new family under the same supervisor cannot inherit one |
| 3 | The personality argv as the kernel set it at spawn | Read only for the `--box` destinations of a box run |

Each answer is a fact in the sense of [05-trusted-computing-base.md](05-trusted-computing-base.md): the kernel observed or assigned it itself and reports it without interpretation. The argv is fixed at spawn from the request of the spawner, and the personality cannot change it afterwards.

### The decision the fronts make

- **Grant rows.** Each front keeps rows of `(supervisor pid, family generation, scope)`, where the scope is either a policy digest or the destination list of a box.
  - A **policy grant** is recorded only if the policy names `NET_ANON` and its digest passes `what = 1` against the live family. It carries no destinations, because `NET_ANON` itself names none: the policy grants the anonymity networks and names no host.
  - A **box grant** takes its destinations from the kernel-set argv (`what = 3`), never from the personality request.
- **Every stream open is checked.** The front finds the row for the sender, asks for the live generation (`what = 2`) and refuses unless it equals those of the row. For a box row it refuses a destination outside the list.
- **One decision, two fronts.** Both fronts link `userland/linux_net_grant`, a crate with no I/O that holds the row type and the checks, so the two cannot decide differently, and the crate is tested on the host.
- **Never Direct.** The personality maps the system Direct default to Nym for guests (`userland/capsule_linux/src/linux/net/guest_route.rs:17-33`). The registry rule below makes that hold whatever the personality code does: the traffic of a guest can reach only the two anonymity fronts.

### The registry rule

A ForeignExec holder may address only `net.socks5` and `net.anon`, never the other nine network services listed at [`src/services/registry/policy.rs:26-38`](../../src/services/registry/policy.rs#L26-L38 "NETWORK_SERVICES"). This is the kernel enforcement in the interim, and it holds independently of the grant rows.

### The rule this design follows, and the seal gap

A fact the kernel records must never be silently dropped because it arrived before its container existed. The seal recorded nothing for a program proved before its family was reserved: `measured()` does nothing when the caller has no family yet ([`src/process/foreign/seal/absorb.rs:72-76`](../../src/process/foreign/seal/absorb.rs#L72-L76 "measured")), and the family is reserved only at guest spawn (`src/process/foreign/spawn_guest.rs:32`). When the personality proves a program before its first guest spawn, the measured set of a sealed run omits the main program. A front that checks a policy against that set would then refuse a correctly proved program, or, with a different ordering bug, accept a family whose set is incomplete. The kernel side therefore either refuses a measurement it cannot attribute (fail closed) or buffers it against the supervisor until the family exists; it never discards it. In the personality, a program is therefore proved only after its guest family exists.

### Interfaces

```rust
// Kernel fact call, before the object model. Tag MFAF.
// Callable only by the process registered as net.anon or net.socks5; any other caller is refused.
// `pid` is the supervisor of the family, taken by the front from the kernel-stamped sender.
fn mk_family_fact(pid: u32, what: u32, ptr: *mut u8, len: usize) -> Result<usize, Errno>;
//   what = 1   in: a 32-byte digest     answer: whether it is in the measured set of the live family, and its kind (program, policy, local)
//   what = 2   out: u64                 the generation of the live family; ESRCH when pid supervises no live family
//   what = 3   out: bytes               the argv of the supervisor as the kernel set it at spawn

// userland/linux_net_grant: the row both fronts keep and check.
struct GrantRow {
    supervisor: u32,   // kernel-stamped sender pid of the personality
    generation: u64,   // MkFamilyFact what = 2 when the row was recorded
    scope: Scope,
}
enum Scope {
    Policy { digest: [u8; 32] },               // NET_ANON policy whose digest passed what = 1; any destination
    Box { destinations: Vec<Destination> },    // from the kernel-set argv --box
}
// On every stream open: a row for the sender exists, its generation equals what = 2 now,
// and for Scope::Box the destination is in the list. Otherwise EACCES.
```

The exact encodings of the arguments of the call and answers are in `abi/syscalls.toml` and the ABI documentation; the table above states what each answer means.

### What the fronts are now trusted for

This widens the fronts' trust. Before, `net.anon` and `net.socks5` were trusted to carry streams over their networks for capsules holding Network. In the interim they also decide whether a Linux family may use the network at all: they read a Linux policy, hold the grant rows, and may read kernel family facts that no other process can. A bug in `linux_net_grant` grants the network to a family that should have none. A memory-safety bug in either front, which parse untrusted input from relays and servers and also carry other capsules' streams (the Nym stream of an install goes through `net.socks5`), now also reaches the grant table.

What bounds it: the grant decision is a small shared crate with no I/O; `MkFamilyFact` only reads; the registry rule keeps guests off every other network service whatever the fronts decide; and the fronts hold no device, file or TPM authority.
