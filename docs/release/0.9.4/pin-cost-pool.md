# 0.9.4 pin cost: the pool transaction

Part of [the pin cost](pin-cost.md), row PF-4 of [proofs.md](proofs.md). Each figure names the machine it
was measured on and the command that measured it.


NON-OS/shielded-pool `cbbec04`, the pool on mainnet
([`userland/nonos_nox_config/src/deploy/mainnet.rs:32`](../../../userland/nonos_nox_config/src/deploy/mainnet.rs#L32 "MAINNET_SHIELD_POOL")): the T2 set, its DEEP
step drawing a coefficient for each column at z and another at gz. From
`contracts/test`, `python3 anvil_gas.py --anvil <anvil>` sends the state
titanoboa built for each call set to a fresh anvil chain (Osaka), the same
calldata as a transaction, and holds the two figures equal; the figures are
the gas record NON-OS/shielded-pool keeps at that commit.

| Transaction | Gas |
|---|---:|
| private transfer, first writes | 3,529,811 |
| private transfer, steady state | 3,512,711 |
| withdrawal through handleOps | 3,826,636 |

At `41fa982`, the pool before it, the same three were 3,421,304, 3,379,204
and 3,680,544, measured on a 4-core Intel Xeon at 2.10 GHz. At the T1 pin
`80b986d` they were 2,418,976, 2,376,876 and 2,628,275: the T2 proof of
`41fa982` was 70,116 bytes against 51,626, for 141.4 proven bits against
100.24. The pinned T2 proof of `cbbec04` is 70,536 bytes.
