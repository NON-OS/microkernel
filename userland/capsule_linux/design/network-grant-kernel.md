# Network grant: the kernel, facts and plumbing

What the kernel does for a family network grant: it reports facts and carries plumbing, and knows nothing about Linux; part of [A guest family network, granted without Network](network-grant.md).

## Kernel: facts and plumbing, nothing about Linux

1. **`MkFamilyFact(pid, what, ptr, len)`**, tag `MFAF`, one new call.
   - `what = 1`: is the 32-byte digest at `ptr` among the measurements the
     kernel recorded for the live guest family `pid` supervises, under one of
     the kinds in `len`? 1 or 0. The list is the seal
     (`src/process/foreign/seal/family_rows.rs`), filled only by
     `MkLocalVerify` and `MkCapsuleVerify` acceptances, and beside each entry
     the kernel keeps which of the two accepted it (`seal/kind.rs`: LOCAL 1,
     PUBLISHER 2). The kinds are not in the record: M, the list and the seal
     are byte for byte what they were. `len` 0, or naming a kind the kernel
     does not keep, is EINVAL.
   - `what = 2`: the generation of the live guest family `pid` supervises,
     or 0 for none. Each family the kernel reserves is numbered from 1 and
     no number is given twice (`seal/generation.rs`, set in `seal/open.rs`
     `reserve`). It is not the seal salt or trace start, which never leave
     the kernel, and not the seal number, which a live family does not have.
   - `what = 3`: `pid` argv as the kernel set it at spawn, NUL-separated,
     copied to `ptr` up to `len`; its length. Only the spawn path writes a
     the argv of the process (`capsule_spawn` admit, the terminal slots' admit, both
     before its first instruction); no system call does, so neither the
     personality nor a guest can change it.
   - Callers: only the processes registered for `net.anon` and
     `net.socks5`, and they also need Network (EPERM otherwise). `pid`
     must hold ForeignExec (ESRCH otherwise), so the argv of no other capsule is
     ever read through it.
   - The kernel parses nothing: no policy, no box, no Linux format. It
     answers about bytes it already holds.
2. **The registry rule** (`src/services/registry/policy.rs`,
   `src/syscall/microkernel/ipc/send_caps.rs`). An endpoint that needs
   Network still needs it, with one exception: a holder of ForeignExec may
   send to `net.anon` and `net.socks5` without Network, and to no other
   network service. `net.tcp`, `net.ip`, `net.udp`, `net.dns`,
   `net.dhcp.client`, `net.core`, `net.l2`, `net.sockets` and `net.nym`
   stay closed to it. So Nym/Tor-only is the rule of the kernel, not the
   those of personality. The rule is one function, `caps_admit`, applied by every
   capability check a send passes, each through its rule in
   `registry/send_rule.rs`: the endpoint (`send_caps.rs`), the gate of
   every endpoint the receiving process serves (`peers_inbox.rs`), which a
   send by name and a send by pid both take, and the last check of the route
   before the message is queued (`ipc/kernel_ipc.rs`), which says a refusal
   on serial as `[ROUTE-DENY]` with the pid, the target, what it needs and
   what it holds. The process of each front serves its front name and its reply
   inbox, which needs IPC alone; any other endpoint it served would still
   need its own capabilities.

The sender pid every IPC frame carries is stamped by the kernel. A guest
holds no capability and sends nothing, so the sender of a frame is the
supervisor itself: the pid of the supervisor is the key of the family, and no further
pid-to-family lookup is needed.
