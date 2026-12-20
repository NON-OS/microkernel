# Network authority: netgrant and the migration

The target authority service, the limits it puts on the Linux personality, and the steps to reach it.

## The target: netgrant

A separate grant service is the target once capabilities exist, for these reasons.

**What it costs.** One more capsule to build, enrol and supervise. One IPC hop per grant, when the personality asks netgrant for the factory of a family. No hop per stream: netgrant holds an unbadged endpoint capability to each front and mints the factory as a badged copy of it, so the personality opens streams on the front directly, exactly as in the interim.

**What it buys.**

- **The fronts go back to their narrow trust.** They carry streams for whoever holds a capability to them, and enforce the destination list attached to a badge. Reading Linux policy, the measured-set read capability and the family binding leave the processes that parse untrusted network input.
- **The decision becomes a separate proof target.** netgrant has no network stack and no parser of network input. `linux_net_grant` becomes its core and can be proved alone, without the onion, TLS and SOCKS code around it.
- **One authority for every network grant.** The installer role holds Network to reach package mirrors ([`src/userspace/capsule_linux/roles.rs:35-49`](../../src/userspace/capsule_linux/roles.rs#L35-L49 "INSTALL")). With netgrant it receives a factory scoped to the mirror hosts; without it, each front would grow a second kind of grant.
- **Revocation replaces the generation.** Ending a family revokes its factory and every stream derived from it through the kernel derivation tree. The generation counter is the interim stand-in for that revocation, and it goes away with `MkFamilyFact`.

**Why the interim does without it.** Without capability transfer netgrant can hand the personality nothing it could use. It would have to proxy every stream, or each front would have to ask it on every open: a hop per stream for no gain in isolation. Placing the decision in the fronts is the right choice for the kernel of the today.

### Target interfaces

```rust
// the endpoint of the netgrant, held by the personality.
enum NetGrantRequest {
    /// A factory for the live family of the sender. `policy` is the policy of the program;
    /// netgrant checks it against the measured set of the family through its read
    /// capability on the measurement table. The destinations of a box run come from the
    /// family object, never from the request.
    Open { policy: Option<Bytes> },
}
enum NetGrantReply {
    Factory { factory: CapHandle }, // a badged copy of a front endpoint
    Refused { errno: i32 },         // EACCES without NET_ANON or with an unproved policy; ENETUNREACH when no route runs
}
// netgrant to a front, on a control endpoint only netgrant holds:
// register the destination list for a badge before handing the factory out.
enum FrontControl {
    Scope { badge: u64, destinations: Option<Vec<Destination>> }, // None: any destination
}
```

Kernel support needed: endpoint badges, capability transfer over IPC, `Revoke`, a read capability on the measurement table (replacing `what = 1` and `what = 3`), revocation of the capabilities of a family when it ends (replacing `what = 2`), and the rule that a Network-class endpoint capability can be copied only into a process whose class mask includes Network ([07-target-object-model.md](07-target-object-model.md)). the class mask of netgrant includes Network; the personality does not, so the personality cannot receive a capability to `net.tcp` from anyone. A factory reaches the personality because it is an endpoint the fronts create without the Network class for this purpose.

## What the personality can and cannot do

| | Today (run.net role) | Interim | Target |
|---|---|---|---|
| Open a direct socket | Yes, it holds Network and can address `net.tcp` | No: the registry rule confines it to the two fronts | No: it holds no capability to any socket service, and netgrant holds none it could pass on |
| Use the network for a guest whose program lacks `NET_ANON` | Yes, if its own check fails, for any guest of that run | No: the front finds no row for the family | No: it has no factory for that family |
| Reach a destination outside the list of a box run | Yes, if its own check fails | No: the front checks the row | No: the front checks the list of the badge |
| Keep a grant after the family ends | n/a | No: the generation no longer matches | No: the factory is revoked |
| Use one guest grant for another guest of the same family | n/a | Yes | Yes. The personality multiplexes its guests, and separating them is its job, as it is for their files. This is the residual trust |
| Restart to gain the network | Yes, through `MkLinuxRunNet` | Not needed: `MkLinuxRunNet`, the `app.linux.run.net` and `app.linux.term.net` roles and the terminal ticket are deleted | As interim |

## Migration

1. **Registry rule.** A ForeignExec holder may address only `net.socks5` and `net.anon`. *Invariant*: no guest stream can leave over Direct or reach a socket service, whatever the personality own code does. *Test*: from the run.net role, a send to `net.tcp` is refused by the kernel.
2. **Kernel facts.** `MkFamilyFact` with its three answers, callable only by the two registered fronts, plus the seal rule above: a measurement that arrives before its family exists is buffered against the supervisor or refused, never dropped. *Invariant*: every program a family runs is in its measured set, and the generation of a family is never reused. *Test*: prove a program before the first guest spawn and check `what = 1` finds its digest; end a family, start another under the same supervisor and check the generation differs; call from any other process and check the refusal.
3. **Grant authority in the fronts.** `userland/linux_net_grant`, linked by `net.anon` and `net.socks5`; grant rows recorded from the facts and checked on every stream open. *Invariant*: the personality own route rule stays in place; the fronts add an independent check. *Test*: a program without `NET_ANON` in its proved policy gets `EACCES` from the front; the stream of a box run to a host outside its list is refused; a stream opened under a grant recorded before the family ended is refused.
4. **Remove Network from the personality.** Remove Network from the personality optional capabilities in `userland/capsule_linux/Capsule.mk`; delete the network roles (src/userspace/capsule_linux/run_net.rs (deleted), src/userspace/capsule_linux/role_term_net.rs (deleted)), `MkLinuxRunNet` and the terminal ticket. *Invariant*: no process in the Linux personality image holds Network. *Test*: `mk_cap_check(personality, Network)` is false in every role.
5. **netgrant, with capabilities.** When endpoints and capability transfer exist ([13-migration-plan.md](13-migration-plan.md), phase 4), netgrant takes the grant decision with `linux_net_grant` as its core; the fronts keep stream service and per-badge destination enforcement; the measured-set query becomes a read capability on the measurement table and family revocation replaces the generation. `MkFamilyFact` and the fronts' grant rows are deleted. *Invariant*: every refusal of step 3 tests still happens, now from netgrant or from the badge check of the front. *Test*: step 3 tests; a front given no control registration for a badge refuses every stream on it.
