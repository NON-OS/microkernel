# Legal questions

Questions the reference contracts raise, with the facts of the code they
depend on. None is a legal conclusion, and none has a recorded answer from
counsel.

## Facts

- $NOX is an existing ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`.
  At implementation `0x961df76e76c4455fb7580A5E0330F03e4C07d409` it has no
  upgrade, blacklist, pause or mint function; its Safe can only lower the
  0% buy and 3% sell tax on the listed pair. These contracts mint nothing.
- The contracts have no owner and no upgrade path. A timelock can change
  the fee (at most 10%), the jury fees, the registry stake, the minimum
  bond, the caps, the accepted releases and enrolment roots. A guardian can
  pause new inflows and revoke releases. Neither can move a balance
  ([GOVERNANCE.md](GOVERNANCE.md)).
- Machines lock NOX as a bond. A machine proven to equivocate or
  contradict its attestation, or that loses a jury, loses its whole bond:
  half to whoever proved it, half to the other active bonds.
- Jurors are bonded machines drawn at random by bond. They are paid from
  jury fees, from the 70% work-pool share of the protocol fee in
  proportion to seats on the winning side, and from the seats forfeited by
  jurors on the losing side.
- Creators are paid the price of what they sell, plus a share of the 20%
  creator pool in proportion to the fees their listings paid.
- 10% of each fee is credited to a treasury address fixed at deployment.
- The contracts hold buyer funds in escrow, prepaid channel deposits and
  bounty rewards, and release them by rule, by the confirmation of the buyer or
  by a jury verdict.

## Questions

| Id | Question |
|---|---|
| G1 | Which person or entity, if any, is the operator or issuer of the contracts, given immutable code? Does deploying them, or holding the timelock, make a party one? |
| S1 | Is NOX, as used here (bond, payment, fee share), a security, investment contract, financial instrument or regulated crypto-asset? Do the pool shares change the answer? |
| S2 | Does a bonded machine share of other machines' slashed bonds make the bond an investment with an expectation of profit from others' efforts? |
| S3 | Does the treasury share of fees create obligations for whoever controls the treasury address? |
| M1 | Is holding buyer funds in escrow and bounties, then paying sellers or solvers, money transmission, a payment service or e-money? Does it matter that no person controls the escrow? |
| M2 | Do pay-per-use channels (prepaid deposit, signed vouchers, settlement) count as stored value or a payment instrument? |
| M3 | Who, if anyone, owes sanctions screening or travel-rule duties when the contracts screen no address? |
| L1 | Is forfeiting a whole bond for equivocation, contradiction or a lost jury an enforceable penalty? What terms must a machine owner accept at registration? |
| L2 | Is a random jury of bonded machines deciding a dispute an arbitration, and can a party take its result to court? |
| L3 | Who is liable when a juror machine votes wrongly through a software fault and the verdict slashes an honest machine? |
| T1 | How is each flow taxed and who reports it: sale proceeds, jury pay, pool shares, slashing gains and losses, bounty rewards? |
| C1 | What consumer-protection duties (withdrawal rights, refunds, disclosures) attach to paid installs sold to consumers, and to whom? |
| C2 | What must be shown to a buyer before a purchase: the token tax, the slashing rules, the absence of a refund path outside escrow? |
| P1 | Who owns a bounty solution, what licence does a sold pack carry, and is a fine-tuned adapter a derivative of its base model? |
| P2 | Does publishing the vault key of a settlement bounty at judging time create a disclosure obligation or IP loss for the poster? |
| D1 | Are EK hashes, attestation keys and machine ids personal data? On-chain records cannot be erased. |
| E1 | Are the TPM attestation and P-256 verification code subject to export controls? |
| A1 | What may be said about the contracts in public material, and what disclaimers are required? |
