# IPC and syscall gate: record figures

Every figure on this page is a host measurement of the code of the capability core and a modelled syscall gate, not a time measured on a booted NONOS kernel.

Part of [IPC](ipc.md).

The figures the kernel IPC and system call paths are held to, measured on
the host by `tools/nonos-launch-bench`. Each phase runs the source of the kernel, mounted by path, so the timed code is the code that ships. A host
figure has no trap into the kernel, no scheduler, no guest memory and no
other load: it ranks changes against each other and is the floor a NONOS
boot adds its trap and switch costs to. It is not a time measured on a NONOS
boot.

## Record

Measured on an Intel Xeon at 2.30 GHz, 4 CPUs, release build, at
`f81dce380d`. The median is over 31 runs; one run is the count shown.

| Path | Median | p90 | Count per run | What one unit is |
|---|---|---|---|---|
| IPC call and reply, capability core | 53 ns | 56 ns | 100 000 | the receive of a server, the call of a client, the server poll and reply, the poll of the client for the reply |
| IPC one-way send, capability core | 37 ns | 38 ns | 100 000 | the receive of a server, a client send that meets it, the poll of the server |
| Syscall gate, default build | 18.9 ns | | 2 000 000 | registry lookup, capability decision, witness and audit name for one call, modelled from its timed parts |
| Syscall gate, token MAC on every call | 723.4 ns | | 2 000 000 | as above with `nonos-syscall-token-mac-every-call` |
| `MkTimeMonotonic`, gate and handler | 35.0 ns | | 5 000 000 | the gate and the handler body, without the trap |

The IPC rows run `src/capabilities/core/rendezvous.rs` and its outcome poll
through `tools/nonos-launch-bench/src/ipc.rs`, which checks every outcome,
so a refused step is never timed as a fast one. The gate rows are the
bench `gate` phase (`tools/nonos-launch-bench/src/gate.rs`) and its
`clock` phase.

## The token MAC on every call

No build profile in `tools/nix/profiles.json` enables
`nonos-syscall-token-mac-every-call`, release or development, so no shipped
image pays the 723.4 ns row. A default build checks the MAC of a token once, when
the token is installed (`src/syscall/contract/allowlist/derive.rs`,
`fn for_token`), and a token that fails it holds an empty allowlist; on each
call it checks only expiry and revocation
(`src/syscall/contract/resolver/check_token.rs`). The feature adds the MAC to
every call as a guard against kernel memory changed under a live token.

That MAC is `mac64` (`src/capabilities/token/material.rs`): two keyed BLAKE3
hashes over the 128 byte token material, the second with a 4 byte suffix, on
the portable BLAKE3 of the kernel with no SIMD. That is five BLAKE3 compressions a
call. One keyed BLAKE3 over the same material with a 64 byte extended output
is two, and tokens live for one boot (`boot_session_nonce`), so the form can
change without a migration. That change, measured with the gate phase of the bench,
is the open row for a cheaper per-call MAC.

## Measuring again

```
cargo run --release --manifest-path tools/nonos-launch-bench/Cargo.toml -- .
```

The `ipc` table is the last one printed. A change to the rendezvous of the core,
the gate or the clock path records its new figures here, with the commit
measured at and the machine.

## Booted figures

`userland/capsule_spawn_proof/latency.sh` builds a development image with
`spawn_proof`, boots it under KVM and prints the figures of the booted kernel, trap
and switch included: an endpoint call and its reply between two threads of one
process, and MkGetPid through the whole gate, p50 and p90 over 2,000 rounds
each, every round timed alone on the TSC
(`userland/capsule_spawn_proof/src/latency`).

```
userland/capsule_spawn_proof/latency.sh
```

It stops without a writable `/dev/kvm`: figures under emulation say nothing
about the kernel. The lines land in `target/latency/latency.log`; a run
figures are recorded here with the machine and the commit, as the host ones
are.

## Limits

- The trap and return, the context switch and the copies to and from user
  memory are not in these figures. On hardware they add to them.
- One machine, one run. A change smaller than the spread between the median
  and the p90 is not a measured change.
