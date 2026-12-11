# NOX gates: where each one stands

Each item of the NOX brief (E1 to E5) is marked:
- **EXISTS**: in this tree and tested, with the test named;
- **DESIGNED**: specified on the page named, not built;
- **TO BUILD**: neither yet, with what blocks it.

"Tested on the fork" means a local anvil or forge fork of Ethereum mainnet
at block 26,550,773 with the live NOX V3_1 bytecode. Nothing has been
deployed to, or sent on, any network.

## E1 traded goods

| Good | State | Where |
|---|---|---|
| Apps: sealed-test hash and signed receipts per listing | EXISTS on chain (listing `contentHash`, RECEIPT Statements); DESIGNED off chain | `WorkOrders`, `ForkFlows`; JURY-EVIDENCE |
| Skill and model packs: score claims reproducible in deterministic mode | EXISTS on chain (`claimHash`, `challengeScore`, jury); DESIGNED off chain | `WorkDisputes`; JURY-EVIDENCE |
| Bounties: project, sealed tests, NOX reward | EXISTS | `WorkBounties`, `ForkFlows.test_aBountyWonUnderAHiddenVault` |

## E2 NoxMachineBond

| Requirement | State | Where |
|---|---|---|
| TPM quote checked on chain through P-256 | EXISTS; mainnet precompile confirmed. Both raw-nonce quotes and the kernel BLAKE3-bound quote (`registerBound`) | `BondRegister`, `BondBound`, `Blake3`, `Primitives`, `ForkFlows`; TPM-QUOTE |
| Must run a published release | EXISTS (PCR digest is an image the timelock published) | `BondRegister.test_refusesAQuoteOfAnotherImage` |
| One TPM, one machine | EXISTS by EK hash; the AK-to-EK link rests on an accepted enrolment root | `BondRegister.test_oneTpmIsOneMachine`; TPM-QUOTE |
| NOX locked behind listings, claims, jury seats | EXISTS | `BondExit`, `WorkOrders`, `WorkBounties` |
| Equivocation, contradiction, lost jury: half to prover, half to honest bonds | EXISTS | `BondSlash`, `WorkDisputes` |
| 21-day exit, no emission | EXISTS | `BondExit`, `ForkFlows.test_aBondLeavesTwentyOneDaysAfterExit` |
| Real vendor quotes (Infineon, ST, Nuvoton, Intel PTT, AMD fTPM) | TO BUILD: needs the hardware | TPM-QUOTE |
| Class-aware jury draw | TO BUILD (v2) | JURY-EVIDENCE |

## E3 NoxWorkSettlement

| Requirement | State | Where |
|---|---|---|
| One escrow for purchases, packs, pay-per-use, bounties | EXISTS | unit, invariant and fork suites |
| Jury of five by bond weight, majority, dispute loser pays | EXISTS | `WorkDisputes`, `WorkBounties` |
| Hidden test vault unseen until judging | EXISTS (commitment, opened after claims close) | `WorkBounties.test_theVaultMustBeTheOneCommitted` |
| Pull payouts; fee capped at 10%, timelock only; 70/20/10 | EXISTS | `WorkPools`, `Primitives`, halmos `check_feePartsSumExactlyToTheFee` |

## E4 market pieces

| Gate | State | Where |
|---|---|---|
| Payment capsules into the image: a paid install end to end on a mainnet fork | EXISTS end to end on the devnet fork: `tools/paid_install.sh` registers a machine from a kernel-bound quote, lists an app and buys it with real transactions. The receipt of the chain proves it through `nonos_nox_receipt::verify_purchase`, and settle answers the same proof to app.store and the installer as op 13 PURCHASED. The calldata of the meter opens and settles a channel there. Development images carry the meter and settle; a release image needs the release seal (`tools/nix/config.nix`), listed for the release signing ceremony. EXISTS in the OS, tested on the host: a catalogue entry sold under the Work mode (INSTALL-GATE). The store hands it to the wallet, the Buy of the wallet runs the BUY of the meter (op 22), the meter keeps the order and answers OWNED (op 23), and the market install gate reads the listing and that order from the chain (views 80 and 82) before init installs. The gate readers and verdict are also tested against the listingOf of the devnet and orderOf answers after that paid install (`tools/work_reads.sh`, `market_proofs` `abi_v3/work_devnet.rs`). Not walked on an image yet: that needs a network whose shipped deployment table names the work contracts, and the devnet table is compiled only into cargo tests. It waits on the deployment. License and broker (NXL1) are not on this path: vouchers and Work replace them, and retiring them is the maintainers' call. | `tools/paid_install.sh`, `nonos_nox_receipt` `tests/purchase.rs`, `settle_proto` `tests/purchased.rs`, `ForkMeter`; `market_proofs` `abi_v3/work_gate.rs`, `work/tests/gate.rs`, `store_suite/work_sale.rs`, `abi_v3/work_devnet.rs`, `tools/work_reads.sh`; `wallet_proofs` `order_tests/read_work.rs` |
| Publisher flow: key in keyring, payout wallet, a creator publishes and is paid | EXISTS for listing: the publish screen takes a bonded machine, reads it back (view 81), signs the LISTING Statement through keyring entry 4, and sends `list` (kind 21). EXISTS for registration on chain and in the call of the wallet set: `registerBound` accepts the quote a NØNOS kernel signs (BLAKE3 binding recomputed on chain), and the wallet Register call encodes, reviews and confirms it. EXISTS for the pieces around the quote: the HEAD of settle (op 14) gives the refBlock and its hash, `Registration::quote_nonce` folds them, and `nonos_nox_work::Quoted` turns the quote of a NONOSATT v5 document, signature, AK point and posture into the arguments of registerBound. TO BUILD: the screen step itself. It needs the document from a capsule holding AttestRead, and capsule_about already holds it for the Verify screen. Whether the wallet gains AttestRead or asks a dedicated capsule is a capability decision for the lead. It also needs the registrar enrolment proof, imported as a file. | `BondBound`, `Blake3`, `WorkParity`; `wallet_proofs` `intent_tests/work.rs`, `publisher_tests/work.rs`, `publisher_tests/market.rs`; `nonos_nox_work` `tests/quoted.rs`; `settle_proto` `tests/head.rs` |
| Price models free, paid, per use, escrowed, each end to end | EXISTS on the fork | `ForkToken.test_theTokenRefusesZeroAndAFreeSaleSendsNone`, `ForkFlows` |
| Installs weighted by bond or real use; a device farm earns nothing it did not stake | EXISTS: free installs carry no weight, and a wash purchase recovers at most a fifth of its fee | `WorkPools.test_washBuyingRecoversAtMostAFifthOfTheFee`; ECONOMICS |
| Hidden test vaults | EXISTS on chain: settlement vaults opened after claims close, and proof bounties whose tests are sealed to the drawn jurors and never published (PROOF-BOUNTY, sealed tests). EXISTS off chain for the first steps of the juror: its wrap found in the Sealed log, the vault key unwrapped, and the vault checked against its hash and commitment and opened. DESIGNED: unpacking the agents' seal set, running its tests in a box and voting | `WorkBounties`, `ProofSealed`, `ProofSealedPay`, `ProofSealedLimits`; `nonos_nox_chunks` `tests/vault_wrap.rs`; `nonos_nox_work` `tests/sealed.rs`, `tests/vault.rs`; `SealParity`; JURY-EVIDENCE |
| Harbour to Agora, one click, with receipts | TO BUILD: depends on the City and the runtimes' publishing | none yet |

## E5 path

| Step | State | Where |
|---|---|---|
| Legal-question register | EXISTS: 18 questions, all OPEN | LEGAL-QUESTIONS |
| Specs before code | EXISTS | SPEC, INVARIANTS, THREAT-MODEL, TPM-QUOTE, RELEASES, ECONOMICS, GOVERNANCE, AUDIT-SCOPE, JURY-EVIDENCE |
| Tests on a mainnet fork with real NOX | EXISTS: 239 unit, fuzz and invariant (16 invariants), symbolic (5) and SMT (1), fork (26), at 70976172a (INVARIANTS.md, Evidence) | `tools/check.sh` |
| Two audits and a bug bounty | deployer action; the scope is prepared | AUDIT-SCOPE |
| Guarded launch: timelock caps, a pause guardian that cannot move funds, immutable core | EXISTS | `WorkPools`, `BondGuard`; GOVERNANCE |
| P256VERIFY on mainnet; TPM vendor ECC attestation keys | P256 confirmed; vendors TO BUILD | TPM-QUOTE |

## For the deployer

These steps need the deployer and are prepared, not done:
- **Sealing.** Seal the payment capsule (meter) into a release profile;
  today `tools/nix/config.nix` allows it only in development images.
- **Deployment.** Deploy the five contracts with `script/Deploy.s.sol`
  behind a 7-day timelock the Safe drives, and fee-exempt all five on NOX
  (DEPLOY; GOVERNANCE, launch stages 1 to 5).
- **Audits and bounty.** Commission two audits and a bug bounty
  (AUDIT-SCOPE).
- **Legal.** Put the register to counsel (LEGAL-QUESTIONS).
- **Release row E5, all four parts in one place.** Legal review:
  LEGAL-QUESTIONS, each entry open until a named lawyer answers for a named
  jurisdiction. Two audits: AUDIT-SCOPE, the brief, the questions and the
  size of the code each auditor quotes against. Bug bounty: AUDIT-SCOPE
  brief, the deployer setting amounts and venue. Guarded launch: GOVERNANCE
  stages and caps, deployed by DEPLOY. Nothing in E5 is a code task; each
  part is the deployer to commission.
