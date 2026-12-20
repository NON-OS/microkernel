# capsule_attest: contracts and authority

What `capsule_attest` asks of the kernel, the interface it serves and the authority it holds; part of [capsule_attest](../README.md).

## Microkernel contract

- `MkIpcRecvFrom` on port `4444` reads queries with the pid of the sender.
- `MkIpcReply` answers the sender.
- `MkProcStat` reads the process table: every pid spawn name, state and,
 because this capsule holds AttestRead, its capability mask.
- `MkTimeMillis` reads the monotonic clock for `OP_PROOF_BOOT` and the route
 reports' ages.
- `MkYield` when nothing arrived.

## Interface contract

| Op | Value | Purpose |
|---|---|---|
| `OP_HEALTHCHECK` | 0x0001 | liveness ping |
| `OP_PROOF_SUMMARY` | 0x0002 | product name, tagline and version |
| `OP_PROOF_INVARIANTS` | 0x0003 | each invariant name, claim and mechanism, then a verdict (holds, broken, unchecked) and the counts behind it |
| `OP_PROOF_BOOT` | 0x0004 | monotonic boot ms and a fixed bootloader label |
| `OP_PROOF_CAPSULE_LIST` | 0x0005 | every running process name and capability mask, from one read of the process table |
| `OP_ROUTE_REPORT` | 0x0006 | a transport posts its route report |
| `OP_PROOF_ROUTE` | 0x0007 | the latest report from each transport, with its age; any caller may ask |

`OP_ROUTE_REPORT` takes who sent it from the kernel, not from the message: the
the pid of the sender from the IPC layer, then that pid spawn name and mask from the
process table. The board accepts a report about Nym only from `net.nym` and
about Tor only from `net.anon`, each holding Network
(`userland/route_proof/src/authorize.rs`). Reports name no relay, gateway or
key.

`OP_PROOF_BOOT` returns the string "NONOS bootloader (hybrid Ed25519 +
ML-DSA-65)" as written in the source; it does not read the verdict of the loader.
The boot attestation record of the kernel, `MkBootAttest`, is read by About and the
installer, not by this capsule.

## Authority

`Capsule.mk` declares `CAPSULE_REQUIRED_CAPS := 0x80000019`:

| Bit | Capability | Purpose |
|---|---|---|
| 0x01 | CoreExec | `MkExit`, the only way it ends |
| 0x08 | IPC | receive and reply on port 4444 |
| 0x10 | Memory | reply buffers |
| 0x80000000 | AttestRead | see the mask of every process through `MkProcStat`, which shows other processes' masks only to a holder of AttestRead or ProcessControl |

`Debug` is absent on purpose: the capsule reports the SECRETS NOT LOGGED
invariant and has no log surface of its own. It holds no Network.
