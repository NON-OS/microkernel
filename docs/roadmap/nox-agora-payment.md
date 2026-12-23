# NOX and the Agora: how payment works

How a buyer pays for what the Agora trades, step by step.

## How payment works

1. Machine bond (`NoxMachineBond`). A machine registers once with a TPM
   quote checked on-chain (P-256 precompile) while running a published
   release: one TPM, one machine. It locks NOX behind everything it signs.
   A machine caught contradicting itself (two statements about one boot, a
   result its own quote contradicts, a lost jury) can be proved wrong
   on-chain by anyone: half the bond goes to the prover, half to honest
   machines. Exit takes 21 days. There is no emission. A machine without a
   bond works fully offline from the market; a bonded one can sell, take
   bounties and sit on juries.
2. Settlement (`NoxWorkSettlement`). One escrow for every paid exchange:
   purchases, packs, pay-per-use and bounties. Payouts are pulled. The fee
   is 10% of each payment, fixed in the code: 50% to bonded machines for
   verified work, 20% to creators by verified install, 30% to the
   address of the team, which only receives.
3. Juries. Five bonded machines, drawn at random weighted by bond, re-run
   the hidden tests or a receipt locally. The majority decides, and the
   loser of a dispute pays.
4. Anonymous proofs, planned and not built. The design: a machine proves
   what a payment or a seat depends on without saying which machine it is:
   that it is bonded, runs a published release, passed the sealed tests, or
   did the work. A bonded machine would be one leaf of a commitment the bond
   contract keeps, and the proof would show membership and a one-time tag
   for the statement, so a machine cannot claim twice for one piece of work
   and is not named by the claim (`formal/Formal/Nox/Anon.lean`). The
   contracts would verify each proof on chain with a Vyper STARK verifier for
   `nox_verify` v4, whose gas is measured and published. The statement this
   needs, a private bonded leaf with a per-context tag, is a new circuit in
   NON-OS/STARKs, not started (row E-7a). Until it exists, the contracts
   identify each machine by its bond id and the signatures of its operator, and
   nothing in NOX is anonymous.

Payments in the Agora are not anonymous: a purchase, a payment channel and
an escrow settle in the open through the NOX contracts, and none of them
passes through a shielded pool. Three shielded pools exist apart from them:

- `nox/vyper/src/NoxShieldPool.vy`, tree height 32, written and tested and
  not deployed; its transfer proof and verifier are not built
  (`docs/security/private-transfers.md`).
- A pool at tree depth 26, deployed on Ethereum mainnet and pinned by
  address, first block and runtime hash in
  `userland/nonos_nox_config/src/deploy/mainnet.rs`; the wallet opens it
  (`userland/capsule_wallet_nonos/src/wallet/shield/`). No other network
  names one (`userland/capsule_wallet_nonos/src/wallet/chain_nets.rs`).
- The Shield pool on Sepolia, in Solidity, reached through landers and with
  a guardian that can pause withdrawals, both operators; development images
  alone have it
  (`docs/security/private-transfers.md`).
