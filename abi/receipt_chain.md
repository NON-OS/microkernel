# NRC v1: the receipt chain

A receipt says how a program came to be running on a machine. It goes from
the tests a person approved to the TPM quote of the machine that ran it.
Each step names the one before it by hash. Change any byte, and the step
that byte belongs to stops checking, and so does every step after it.

The byte layout is in [receipt_chain.toml](receipt_chain.toml). It is the
fifth shared interface, beside the engine ABI (`engine.toml`), the task
graph (`task_graph.md`), the event log (`event_log.md`) and the payment ABI
(`NOX_WORK_V1.md`). These are its users:

- the agent loop and `nonos dev build` write it;
- `nonos-verify <receipt>` checks it, and the Agora runs that check before
  every install;
- the proofs panel and the seals of the city open it.

## 6. What this is not

Link 4 says which theorems held for this source tree and on which
assumptions. It does not say the kernel is correct beyond those theorems,
and no reader may present it that way.

The inference records of Link 3 prove AI work by re-execution. In deterministic
mode (`engine.toml`), a machine of the same CPU class re-runs the record and
gets the same token stream. This is not a zero-knowledge proof of inference.
No reader, page or message may call it one.

A receipt shows that this happened once, not that it is happening now. Its
only challenge is `L6`, made from its own links: no nonce from the reader,
no epoch, and no TPM clock or reset count compared. An old receipt checks
as well today as on the day it was made. A reader that needs freshness, such
as an install check made online, asks the machine for a new quote over its
own nonce and checks that quote; it never takes a receipt as proof of what
runs now.

## Parts

- [1 to 3. The seven links, their encoding, and the chain](receipt_chain_format.md)
- [4 and 5. What a checker does, and proof bundles](receipt_chain_checks.md)
