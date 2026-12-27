# Nodes and wallets

This page covers the Node.js port, the wallet and the keyring. 0.9.4 adds `nonos_node`, a build of Node.js 26.15.0 on the NONOS C library with V8 jitless, and the wallet of the depth 26 shielded pool, which reads the pool through two hosts and holds what it reads to the pool itself. The keyring gains a developer key, agent allowances, git credentials and the kept release roots. The [NOX and the Agora](nox-and-the-agora.md) page covers the contracts the wallet pays into, and [network and privacy](network-and-privacy.md) covers the routes it reads them over.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    words[recovery words]:::trusted
    wallet[capsule_wallet_nonos]:::ring3
    shield[capsule_shield]:::ring3
    core[shield_pool_wallet]:::ring3
    logs[shield_pool_chain]:::ring3
    hosts[two RPC hosts over Tor or Nym]:::ring3
    pool[pool on mainnet, pinned code]:::trusted
    keyring[capsule_keyring]:::ring3
    allow[nonos_allowance]:::ring3
    strip[kernel consent strip]:::ring0
    refused[payment or read refused]:::refused
    words -->|zeroed once sent| shield
    wallet -->|open, deposit, send, withdraw| shield
    shield -->|session and planned calls| core
    core -->|Pay and Transfer logs| logs
    shield -->|the same request twice| hosts
    hosts -->|logs, root and count| pool
    hosts -->|answers that differ| refused
    wallet -->|frame to sign| keyring
    keyring -->|agent payment| allow
    allow -->|over the limit| refused
    keyring -->|publish digest and nonce| strip
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Node.js (`userland/nonos_node`)

- libuv 1.52.1 builds as a static library for x86_64 and aarch64 on the NONOS C library, with no source patched: every numbered call goes through `syscall(2)` of the C library, and `check-traps.sh` stops the build on any `syscall` or `svc` instruction in an object. [`userland/nonos_node/check-traps.sh:10`](../../../userland/nonos_node/check-traps.sh#L10 "TRAP")
- `build-node.sh` builds node as one static PIE with V8 jitless: no Sparkplug, Maglev, Turbofan or WebAssembly, and no SIGSEGV handler, since MkMmap refuses memory both writable and executable. [`userland/nonos_node/configure.args:17`](../../../userland/nonos_node/configure.args#L17 "jitless")
- The two source tarballs are pinned by sha256 and unpacked only when they match; `linked.py` refuses a configured tree that would link the Turbofan pipeline, a baseline compiler, Maglev, WebAssembly or the trap handler. [`tools/nonos_node/pins.py:28`](../../../tools/nonos_node/pins.py#L28 "VERSION"), [`tools/nonos_node/linked.py:47`](../../../tools/nonos_node/linked.py#L47 "archives")
- A test subset of 3278 of the 5157 files of `test/parallel`, run one Worker per test since NONOS has no fork. [`tools/nonos_node/parallel.py:73`](../../../tools/nonos_node/parallel.py#L73 "kept"), [`userland/nonos_node/test/run-parallel.js:43`](../../../userland/nonos_node/test/run-parallel.js#L43 "run")

### The shielded pool wallet

- `shield_pool_wallet` holds the keys the recovery words open and the pool as they see it; a sync reads the logs through a chain the caller supplies, opens no connection, writes no file, and stops at the last whole page on a reply that is not what it asked. [`userland/shield_pool_wallet/src/session.rs:42`](../../../userland/shield_pool_wallet/src/session.rs#L42 "open"), [`userland/shield_pool_wallet/src/sync.rs:44`](../../../userland/shield_pool_wallet/src/sync.rs#L44 "sync")
- Deposit, private send, insert and withdrawal, the last also as an operation through the EntryPoint that pays its own gas, so the submitting account needs no tie to the wallet. [`userland/shield_pool_wallet/src/deposit.rs:55`](../../../userland/shield_pool_wallet/src/deposit.rs#L55 "deposit"), [`userland/shield_pool_wallet/src/spend.rs:65`](../../../userland/shield_pool_wallet/src/spend.rs#L65 "send"), [`userland/shield_pool_wallet/src/spend.rs:100`](../../../userland/shield_pool_wallet/src/spend.rs#L100 "withdraw_by_operation")
- `shield_pool_chain` reads each `Pay` and `Transfer` log into the event the pool core scans, with no transaction input, and refuses a log of another event or shape. [`userland/shield_pool_chain/src/log.rs:31`](../../../userland/shield_pool_chain/src/log.rs#L31 "Log")
- The pool is named once, by address, first block and the keccak-256 of its whole runtime; the wallet opens only that pool. [`userland/nonos_nox_config/src/deploy/mainnet.rs:32`](../../../userland/nonos_nox_config/src/deploy/mainnet.rs#L32 "MAINNET_SHIELD_POOL"), [`userland/capsule_wallet_nonos/src/wallet/chain_nets.rs:24`](../../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L24 "PoolAt")
- Every read is asked of two hosts and taken only when both agree, the lower head of the two counting; after every read the tree built from the logs is held to the root, count and queue the pool keeps. [`userland/capsule_shield/src/ops/pool_agree.rs:31`](../../../userland/capsule_shield/src/ops/pool_agree.rs#L31 "agreed"), [`userland/capsule_shield/src/ops/pool_anchor.rs:17`](../../../userland/capsule_shield/src/ops/pool_anchor.rs#L17 "pool")
- A sync reads to the head, the lower of the two hosts, and asks the pool counts at that block, so the counts and the logs are of one block. [`userland/shield_pool_wallet/src/sync.rs:68`](../../../userland/shield_pool_wallet/src/sync.rs#L68 "counts"), [`userland/shield_pool_wallet/src/pages.rs:37`](../../../userland/shield_pool_wallet/src/pages.rs#L37 "request_eth_call_at")
- The wallet opens the pool account from the recovery words, zeroed once sent, only on a network that has the pool. [`userland/capsule_wallet_nonos/src/wallet/shield/pool_open.rs:67`](../../../userland/capsule_wallet_nonos/src/wallet/shield/pool_open.rs#L67 "ensure")

### The wallet and NOX

- The wallet buys a work sale through the meter, registers a machine only from its operator account, and lists the shares a publisher has not claimed from ended pool epochs. [`userland/capsule_wallet_nonos/src/wallet/order/work_buy.rs:49`](../../../userland/capsule_wallet_nonos/src/wallet/order/work_buy.rs#L49 "buy_work"), [`userland/capsule_wallet_nonos/src/wallet/intent/machine.rs:49`](../../../userland/capsule_wallet_nonos/src/wallet/intent/machine.rs#L49 "operated")
- A transaction to a configured contract is reviewed only when the chain holds the code its pin names. [`userland/capsule_wallet_nonos/src/wallet/act/review_gate.rs:42`](../../../userland/capsule_wallet_nonos/src/wallet/act/review_gate.rs#L42 "gate_reads")

### The keyring

- A developer key per app, derived from the root of the machine, and a publish sealed only after the person types the code back on the kernel strip, which binds the exact digest and nonce. [`userland/capsule_keyring/src/devkey/derive.rs:43`](../../../userland/capsule_keyring/src/devkey/derive.rs#L43 "keypair"), [`userland/capsule_keyring/src/devkey/consent.rs:34`](../../../userland/capsule_keyring/src/devkey/consent.rs#L34 "ask")
- Agent allowances: an owner lets an agent pay up to a limit of NOX to the recipients it names, bound to a chain and a fee ceiling; the keyring signs an agent payment only if it is a covered NOX `transfer`, and logs each refusal. Allowances end with the run of the keyring. [`userland/capsule_keyring/src/allowance.rs:18`](../../../userland/capsule_keyring/src/allowance.rs#L18 "Allowances live for the run of the keyring"), [`userland/nonos_allowance/src/rule.rs:48`](../../../userland/nonos_allowance/src/rule.rs#L48 "admits"), [`userland/nonos_allowance/src/table.rs:93`](../../../userland/nonos_allowance/src/table.rs#L93 "check"), [`userland/nonos_allowance/src/log.rs:44`](../../../userland/nonos_allowance/src/log.rs#L44 "record")
- Git credentials, sealed across boots; the keyring never prompts, and only asks the kernel whether the workbench holds a grant for that host. [`userland/capsule_keyring/src/gitcred/grant.rs:33`](../../../userland/capsule_keyring/src/gitcred/grant.rs#L33 "granted")
- The release roots the person enrolled are carried between the shell and the kernel, never read; the kernel seal is the only check. [`userland/capsule_keyring/src/roots/kept.rs:61`](../../../userland/capsule_keyring/src/roots/kept.rs#L61 "load")
- One scrub for every secret buffer: a volatile store per element, then a fence. [`userland/capsule_keyring/src/wipe.rs:26`](../../../userland/capsule_keyring/src/wipe.rs#L26 "wipe")

## Changed

- The wallet moved to the depth 26 T2 pool on mainnet, and a payment counts as dropped only when two hosts agree. [`userland/nonos_nox_config/src/deploy/mainnet.rs:32`](../../../userland/nonos_nox_config/src/deploy/mainnet.rs#L32 "MAINNET_SHIELD_POOL"), [`userland/capsule_wallet_nonos/src/wallet/send/sent_judge.rs:103`](../../../userland/capsule_wallet_nonos/src/wallet/send/sent_judge.rs#L103 "Dropped")
- The keyring draws RDRAND and RDSEED only where CPUID reports them. [`userland/capsule_keyring/src/entropy/rdrand.rs:34`](../../../userland/capsule_keyring/src/entropy/rdrand.rs#L34 "has_rdseed")

## Status and limits

Gas does not depend on the machine. From [pin-cost-pool.md](../0.9.4/pin-cost-pool.md), pool `cbbec04` on mainnet, measured by `python3 anvil_gas.py --anvil <anvil>` from `contracts/test`:

| Transaction | Gas |
|---|---:|
| private transfer, first writes | 3,529,811 |
| private transfer, steady state | 3,512,711 |
| withdrawal through handleOps | 3,826,636 |

At `41fa982` the same three were 3,421,304, 3,379,204 and 3,680,544; at the T1 pin `80b986d`, 2,418,976, 2,376,876 and 2,628,275. The pinned T2 proof of `cbbec04` is 70,536 bytes. From [pin-cost.md](../0.9.4/pin-cost.md), pin d3997a7: one verify of `spec/t1` costs 2,256,628 gas with a 51,626 B proof; the wallet transfer proves in 0.456 s at 4 threads and 1.236 s at one, 214 MiB peak, on a 4-core x86_64 host; a browser proves in 2.041 s on four workers.

| Row | Status |
|---|---|
| PF-1, the shielded pool at depth 26 ([proofs.md](../0.9.4/proofs.md)) | open; passes when the wallet makes one transfer on the booted release image; the wasm prover is not yet at T2 |
| PF-4, gas, prove time and memory per pin | open; passes when a phone is measured |
| O-A14, wallet: receive, send, history on a mainnet fork ([os-apps.md](../0.9.4/os-apps.md)) | open |
| O-R6, test262 and the Node core subset | open |
| E-11, no relayer ([privacy.md](../0.9.4/privacy.md)) | written and reviewed |
| SEC-7, a release root removed stays removed ([security.md](../0.9.4/security.md)) | open |
| BOT3, tokens held only in the keyring ([bot.md](../0.9.4/bot.md)) | open |

Not yet working: no node has been built from `build-node.sh` and no part of the port has run on a booted NONOS; the libuv test records (366 of 507 pass for the epoll build) are host predictions, not NONOS results. `fork`, `inotify_init1` and named AF_UNIX sockets are missing, so `child_process`, `fs.watch` and pipes fail. No wallet transfer has been made on a booted image.

## Check it yourself

```sh
python3 -m unittest discover -s tools/nonos_node -t tools -p 'test_*.py'
userland/nonos_node/test/run.sh target/nonos_node
cargo test --manifest-path userland/shield_pool_wallet/Cargo.toml
cargo test --manifest-path userland/shield_pool_chain/Cargo.toml
cargo test --manifest-path userland/shield_pool_proofs/Cargo.toml
cargo test --manifest-path userland/wallet_proofs/Cargo.toml
cargo test --manifest-path userland/allowance_proofs/Cargo.toml
```
