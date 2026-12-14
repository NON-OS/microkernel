# nonos_ucsi

`nonos_ucsi` is the OS side (OPM) of the USB Type-C Connector System Software Interface: the mailbox firmware shares with the platform connector manager (PPM), the commands it takes, what they answer, and a session that keeps reading each connector state when the PPM sticks or floods ([`lib.rs:19`](src/lib.rs#L19 "OPM")). It is pure and read-only: the mailbox is reached through the caller [`Ppm`](src/ppm.rs#L20 "Ppm"), and there is no role swap and no alternate mode ([`lib.rs:24`](src/lib.rs#L24 "swap")). Its user is `capsule_acpi` (its `Cargo.toml`); [nonos_ucsi_proofs](../nonos_ucsi_proofs/README.md) runs it against a model PPM.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Start["start: reset and walk"] -->|ports| Running["running session"]
    Running -->|notifications| Storm["rate held"]
    Storm -->|over LIMIT| Quiet["quiet, then read all"]
    Running -->|command sticks| Recover["reset after backoff"]
    Recover -->|walk succeeds| Running
    Recover -->|MAX_RESETS failed| Stopped["session stops"]
    class Start ring3
    class Running ring3
    class Storm ring3
    class Quiet ring3
    class Recover ring3
    class Stopped refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

- One command is CONTROL written and signalled, the CCI polled at most [`POLLS`](src/poll.rs#L26 "POLLS") 100 times, MESSAGE IN read, then ACK_CC_CI; every connector the CCI names on the way is kept, so a change is not lost ([`exchange.rs:17`](src/exchange.rs#L17 "CONTROL")).
- [`start`](src/start.rs#L56 "start") resets the PPM, turns notifications on and reads up to [`MAX_CONNECTORS`](src/start.rs#L32 "MAX_CONNECTORS") 16 ports.
- The session reads [`PER_TICK`](src/session.rs#L29 "PER_TICK") 4 connectors a tick; a stuck PPM is walked again after 5000 ms, then twice that, and given up after [`MAX_RESETS`](src/session.rs#L30 "MAX_RESETS") 3 failed walks ([`recover.rs:17`](src/recover.rs#L17 "reset")).
- More than [`LIMIT`](src/storm.rs#L23 "LIMIT") 32 notifications in a second stops reading them for 2000 ms, then every connector is read once ([`storm.rs:17`](src/storm.rs#L17 "LIMIT")).
- From a Power Delivery charger, source PDOs are read four to a command, at most [`MAX_PDOS`](src/offered.rs#L27 "MAX_PDOS") 7, decoded by [`pdo`](src/pdo.rs#L36 "pdo"), and the RDO is read against the offer it names ([`contract`](src/contract.rs#L37 "contract")).

## What it holds

| File | Holds |
|---|---|
| [`src/layout.rs`](src/layout.rs#L23 "VERSION"), [`src/command.rs`](src/command.rs#L35 "control") | mailbox offsets, CCI, command words |
| [`src/status.rs`](src/status.rs#L50 "status"), [`src/capability.rs`](src/capability.rs#L36 "connector_capability") | replies read field by field |
| [`src/exchange.rs`](src/exchange.rs#L44 "command"), `poll.rs` | one command and its acknowledgement |
| [`src/start.rs`](src/start.rs#L35 "Port"), [`src/session.rs`](src/session.rs#L40 "Session"), `serve.rs`, `recover.rs`, `storm.rs` | the running session |
| [`src/pdo.rs`](src/pdo.rs#L22 "Pdo"), `offered.rs`, `contract.rs` | what a charger offers and what was taken |

## Run it

```
cargo test --manifest-path userland/nonos_ucsi_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); see [nonos_ucsi_proofs](../nonos_ucsi_proofs/README.md).

## Limits

- Every constant is from UCSI 1.2 and USB Power Delivery 3 as recalled; the documents could not be reached and each is marked unverified ([`lib.rs:27`](src/lib.rs#L27 "recalled")).
- Read-only: it never asks for power, swaps roles or enters an alternate mode.
