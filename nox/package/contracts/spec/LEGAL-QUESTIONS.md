# Legal questions for NOX work settlement

Status: open register, kept from the first day of the work. Nothing here is
a legal conclusion. Each entry is a question a qualified lawyer must answer
for a named jurisdiction before the feature it gates goes live, with the
facts the lawyer needs. An answer is recorded with the name of the lawyer, firm,
date and the jurisdiction it covers; until then the entry stays OPEN and the
gate it names stays shut.

Jurisdictions to cover first: United States (federal and the states where
contributors or the operating entity sit), European Union (MiCA and the
member state of any operating entity), United Kingdom, Switzerland,
Singapore. The maintainers decide whether others are added.

## Facts every answer depends on

- NOX is an existing ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`.
  Its contract has a transfer fee, a blacklist and pause switches that a 3/5
  Safe controls (`abi/NOX_WORK_V1.md` §2). The new contracts mint nothing.
- The new contracts are immutable. A timelock can change the fee (at most
  10%), deposit caps and accepted releases. A guardian can pause new
  deposits; nobody can move a balance it was not credited.
- Machines lock NOX as a bond. A machine that provably lies loses its whole
  bond: half to whoever proved it, half to the other bonded machines.
- Jurors are bonded machines drawn at random; they are paid from jury fees
  and from 70% of the protocol fee, in proportion to seats served.
- Creators are paid the price of what they sell, plus a share of 20% of the
  fee in proportion to the fees their listings generated.
- 10% of the fee goes to a treasury address fixed at deployment.
- Everything runs on users' machines; the project operates no server in the
  payment path. Who, if anyone, is the "operator" is itself question G1.

## Register

| Id | Question | Gates | State |
|---|---|---|---|
| G1 | Which person or entity, if any, is the operator or issuer of the marketplace and the contracts, given immutable code deployed by a project Safe? Does deploying, or holding the timelock, make that party one? | everything | OPEN |
| S1 | Is NOX, as used here (bond, payment, fee share), a security, investment contract, financial instrument or crypto-asset of a regulated class? Does the work-pool and creator-pool share change the answer? | E2, E3 launch | OPEN |
| S2 | Does a bonded machine share of other machines' slashed bonds make the bond an investment with an expectation of profit from others' efforts? Would paying the honest half to the treasury instead change that? | E2 slashing | OPEN |
| S3 | Does the treasury 10% of fees, held by the Safe, create obligations for the Safe signers (fiduciary, disclosure, tax)? | E3 fees | OPEN |
| M1 | Does escrowing buyer funds for escrowed purchases and bounties, then paying sellers or solvers, constitute money transmission, payment services or e-money in each jurisdiction? Does it matter that no person controls the escrow? | E3 escrow, bounties | OPEN |
| M2 | Do pay-per-use channels (prefunded deposit, signed vouchers, settlement) need a licence as stored value or payment instruments? | E3 channels | OPEN |
| M3 | Are sanctions screening and travel-rule duties owed, and by whom, when the contracts cannot screen and the blacklist of the token is controlled by the Safe? | all payments | OPEN |
| L1 | Is forfeiting a whole bond for equivocation, contradiction or a lost jury an enforceable contractual penalty, or an unenforceable penalty clause, in each jurisdiction? What terms must a machine owner accept at registration? | E2 slashing | OPEN |
| L2 | Is a random jury of bonded machines deciding a dispute an arbitration? Does it need to meet arbitration law (notice, hearing, appeal), and can a party take the result to court? | E3 juries | OPEN |
| L3 | Who is liable if a juror machine votes wrongly because of a software fault rather than intent, and the result slashes an honest machine? | E3 juries | OPEN |
| T1 | How is each flow taxed and who reports it: sale proceeds, jury pay, pool shares, slashing gains and losses, bounty rewards? Does any party have withholding or information-reporting duties? | E3 launch | OPEN |
| C1 | What consumer-protection duties (withdrawal rights, refunds, disclosures) attach to paid installs of apps and packs sold to consumers, and to whom? | E4 paid installs | OPEN |
| C2 | What must the Marketplace show before a purchase: the token fee and blacklist, the control of the Safe over NOX, the slashing rules, the absence of any refund path outside escrow? | E4 paid installs | OPEN |
| P1 | Do bounty test vaults, model packs and skill packs raise IP or licensing questions (who owns a solution, what licence a pack carries, whether a LoRA adapter is a derivative of its base model licence)? | E1 packs, bounties | OPEN |
| P2 | Does publishing the decryption key of the test vault of a bounty at judging time create any disclosure obligation or IP loss the poster must be warned about? | E3 bounties | OPEN |
| D1 | Do TPM endorsement-key hashes, attestation keys and on-chain machine ids count as personal data (GDPR and equivalents)? On-chain records cannot be erased; what follows? | E2 registration | OPEN |
| E1 | Are TPM attestation and the P-256 verification code subject to export controls in any jurisdiction the project ships from? | E2 | OPEN |
| A1 | What may the project say about the contracts in public material (no "secure", "safe", "audited" until true), and what disclaimers are required? | any publication | OPEN |

## How an answer is recorded

Under the id of the question, add: the jurisdiction, the answer in the lawyer
words or a faithful summary they approved, the conditions it depends on,
the lawyer and firm, the date, and which gate it opens. A partial answer
(one jurisdiction) opens the gate only for that jurisdiction.
