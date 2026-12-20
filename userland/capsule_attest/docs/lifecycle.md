# capsule_attest: lifecycle and failures

How `capsule_attest` starts, serves and fails; part of [capsule_attest](../README.md).

## Runtime lifecycle

1. `_start` initializes the heap.
2. The server enters `run()` on port `4444` with an empty route board.
3. Each loop iteration:
 - `mk_ipc_recv_from`; yield and retry when nothing arrived or the sender
 is pid 0.
 - Route the request with `handlers::route`, passing the pid of the sender and
 the board.
 - Reply to the sender.

## Failure model

- Unknown op: `E_BAD_OP` (-38).
- Bad magic, version or length: `E_BAD_MAGIC`, `E_BAD_VERSION`, `E_BAD_LEN`.
- A reply that would not fit: `E_INVAL`, no partial reply.
- The kernel refusing the process table: `E_INVAL` for the capsule list,
 `V_UNCHECKED` verdicts for the invariants. Never an empty list or a pass.
- A route report from anyone but the right transport: `E_PERM`.
- Heap init failure at boot: exit `1`.
