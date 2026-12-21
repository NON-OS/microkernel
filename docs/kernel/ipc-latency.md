# IPC and syscall gate: record figures

Every figure on this page is a host measurement of the capability core code and a modelled syscall gate, not a time measured on a booted NONOS kernel.

Part of [IPC](ipc.md).

The figures the kernel IPC and system call paths are held to are measured on
the host by `tools/nonos-launch-bench`. Each phase runs the
source of the kernel itself, mounted by path, so the timed code is the code that ships ([`tools/nonos-launch-bench/src/lib.rs:25`](../../tools/nonos-launch-bench/src/lib.rs#L25 "cap_core")). A host
figure has no trap into the kernel, no scheduler, no guest memory and no
other load: it ranks changes against each other and is the floor a NONOS
boot adds its trap and switch costs to ([`tools/nonos-launch-bench/src/ipc.rs:21-23`](../../tools/nonos-launch-bench/src/ipc.rs#L21-L23 "trap")). It is not a time measured on a NONOS
boot.

## Record

Measured on an Intel Xeon at 2.30 GHz, 4 CPUs, release build, at
`f81dce380d`. The median is over 31 runs; one run is the count shown ([`tools/nonos-launch-bench/src/stats.rs:21-25`](../../tools/nonos-launch-bench/src/stats.rs#L21-L25 "REPEATS")).

| Path | Median | p90 | Count per run | What one unit is |
|---|---|---|---|---|
| IPC call and reply, capability core | 53 ns | 56 ns | 100 000 ([`tools/nonos-launch-bench/src/ipc.rs:36`](../../tools/nonos-launch-bench/src/ipc.rs#L36 "ROUNDS")) | a server receive, a client call, the server poll and reply, the client poll for the reply ([`tools/nonos-launch-bench/src/ipc.rs:74-78`](../../tools/nonos-launch-bench/src/ipc.rs#L74-L78 "receive")) |
| IPC one-way send, capability core | 37 ns | 38 ns | 100 000 ([`tools/nonos-launch-bench/src/ipc.rs:36`](../../tools/nonos-launch-bench/src/ipc.rs#L36 "ROUNDS")) | a server receive, a client send that meets it, the server poll ([`tools/nonos-launch-bench/src/ipc.rs:82-84`](../../tools/nonos-launch-bench/src/ipc.rs#L82-L84 "receive")) |
| Syscall gate, default build | 18.9 ns | | 2 000 000 ([`tools/nonos-launch-bench/src/gate/inputs.rs:28`](../../tools/nonos-launch-bench/src/gate/inputs.rs#L28 "CALLS")) | registry lookup, capability decision, witness and audit name for one call, modelled from its timed parts ([`tools/nonos-launch-bench/src/gate.rs:18-23`](../../tools/nonos-launch-bench/src/gate.rs#L18-L23 "registry")) |
| Syscall gate, token MAC on every call | 322.8 ns | | 2 000 000 ([`tools/nonos-launch-bench/src/gate/inputs.rs:28`](../../tools/nonos-launch-bench/src/gate/inputs.rs#L28 "CALLS")) | as above with `nonos-syscall-token-mac-every-call` |
| `MkTimeMonotonic`, gate and handler | 35.0 ns | | 5 000 000 ([`tools/nonos-launch-bench/src/clock/mod.rs:33`](../../tools/nonos-launch-bench/src/clock/mod.rs#L33 "READS")) | the gate and the handler body, without the trap ([`tools/nonos-launch-bench/src/clock/mod.rs:18-20`](../../tools/nonos-launch-bench/src/clock/mod.rs#L18-L20 "MkTimeMonotonic")) |

The IPC rows run `src/capabilities/core/rendezvous.rs` and its outcome poll
through `tools/nonos-launch-bench/src/ipc.rs`, which checks every outcome,
so a refused step is never timed as a fast one ([`tools/nonos-launch-bench/src/ipc.rs:31`](../../tools/nonos-launch-bench/src/ipc.rs#L31 "rendezvous")). The gate rows are the
`gate` phase of the bench ([`tools/nonos-launch-bench/src/main.rs:39`](../../tools/nonos-launch-bench/src/main.rs#L39 "gate")) and its
`clock` phase ([`tools/nonos-launch-bench/src/main.rs:38`](../../tools/nonos-launch-bench/src/main.rs#L38 "clock")).

## The token MAC on every call

No build profile in `tools/nix/profiles.json` enables
`nonos-syscall-token-mac-every-call`, release or development, so no shipped
image pays that row; the feature is declared in [`Cargo.toml:86`](../../Cargo.toml#L86 "nonos"). A default build checks the MAC of a token once, when
the token is installed, and a token that fails it holds an empty allowlist ([`src/syscall/contract/allowlist/derive.rs:53-58`](../../src/syscall/contract/allowlist/derive.rs#L53-L58 "for_token")); on each
call it checks only expiry and revocation ([`src/syscall/contract/resolver/check_token.rs:26-40`](../../src/syscall/contract/resolver/check_token.rs#L26-L40 "check_token")). The feature adds the MAC to
every call as a guard against kernel memory changed under a live token.

That MAC is `mac64`: one keyed BLAKE3
hash over the 128 byte token material, read to 64 bytes of extended output, two compressions a call ([`src/capabilities/token/material.rs:59-65`](../../src/capabilities/token/material.rs#L59-L65 "mac64"), [`src/capabilities/token/material.rs:28`](../../src/capabilities/token/material.rs#L28 "TOKEN_MATERIAL_SIZE")). Measured in
one run of the gate phase of the bench ([`tools/nonos-launch-bench/src/gate.rs:17-19`](../../tools/nonos-launch-bench/src/gate.rs#L17-L19 "gate")), the MAC takes 302.7 ns and the gate with it
on every call 322.8 ns. Tokens live for one boot: the resolver compares the `boot_session_nonce` of a token with the nonce of the running boot ([`src/syscall/contract/resolver/check_session.rs:30-31`](../../src/syscall/contract/resolver/check_session.rs#L30-L31 "boot_session_nonce")), so
no token outlives the boot that minted it.

## Booted figures

`userland/capsule_spawn_proof/latency.sh` builds a development image with
`spawn_proof`, boots it under QEMU and prints the booted kernel figures, trap
and switch included ([`userland/capsule_spawn_proof/latency.sh:37-40`](../../userland/capsule_spawn_proof/latency.sh#L37-L40 "nonos")): an endpoint call and its reply between two threads of one
process, and MkGetPid through the whole gate, p50 and p90 over 2,000 rounds
each, every round timed alone on the TSC ([`userland/capsule_spawn_proof/src/latency/mod.rs:29`](../../userland/capsule_spawn_proof/src/latency/mod.rs#L29 "ROUNDS"), [`userland/capsule_spawn_proof/src/latency/ipc.rs:62`](../../userland/capsule_spawn_proof/src/latency/ipc.rs#L62 "thread"), [`userland/capsule_spawn_proof/src/latency/gate.rs:17`](../../userland/capsule_spawn_proof/src/latency/gate.rs#L17 "MkGetPid"), [`userland/capsule_spawn_proof/src/latency/clock.rs:36`](../../userland/capsule_spawn_proof/src/latency/clock.rs#L36 "rdtsc")).

```
userland/capsule_spawn_proof/latency.sh
```

It stops without a writable `/dev/kvm` unless `LATENCY_ALLOW_TCG=1` is set: figures under emulation say nothing
about the kernel ([`userland/capsule_spawn_proof/latency.sh:31-34`](../../userland/capsule_spawn_proof/latency.sh#L31-L34 "kvm")). The lines land in `target/latency/latency.log` ([`userland/capsule_spawn_proof/latency.sh:28`](../../userland/capsule_spawn_proof/latency.sh#L28 "OUT")).

## Limits

- The trap and return, the context switch and the copies to and from user
  memory are not in these figures ([`tools/nonos-launch-bench/src/ipc.rs:21`](../../tools/nonos-launch-bench/src/ipc.rs#L21 "trap")). On hardware they add to them.
- One machine, one run. A change smaller than the spread between the median
  and the p90 is not a measured change.
