# NOX contracts: what a direct submitter reveals

No relayer exists in the NOX set, and none is planned. Every call is sent
by the account it concerns: a buyer pays from their own address, a
the operator of the machine signs its own registration and votes, a challenger posts
its own stake. Nothing is sponsored, batched or forwarded. This page lists
what each kind of call makes public. A user can then decide which address
to send from, and what that address already links to. Release item E-11.

## What every transaction shows

Whatever the call, Ethereum makes these public:

- **Sender.** The sending address, its nonce, and therefore its whole
  history: every earlier transaction and the address that first funded it
  with ETH for gas.
- **Timing.** The block and its timestamp, and to mempool watchers the
  moment of broadcast and the node it reached first.
- **Gas.** The gas price and limit chosen. The fee choices of the wallet can set
  its users apart from other senders.
- **Arguments.** The full calldata, so every argument in clear. Events
  repeat most arguments, indexed for search.

The NØNOS wallet sends through the private route the user selects (Tor or
Nym) to the RPC endpoint, never directly. That hides the user IP
address from the endpoint. It does not hide anything above from the chain.

## By role

| Role | Call | Made public beyond the sender |
|---|---|---|
| holder | `NoxClaim.claim` | the address, its snapshot balance and that it claimed; anyone may submit the call, so the claiming address need not be the one that pays gas |
| holder | `transfer`, `approve` | sender, receiver or spender, amount |
| buyer | `buy`, `buyEscrowed`, `confirm`, channel `open`, `topUp`, `close` | the listing bought, price, escrow choice, payee, deposit, expiry; for a channel, each settled cumulative total |
| creator | listing through its machine | kind, price model, price, payout address, content and claim hashes |
| machine operator | `register`, `reattest` | see below |
| machine operator | statements, votes | each EIP-712 statement it signs; as a juror, a vote commit and later the vote |
| challenger | release or score challenge | the challenged claim or listing, the stake and fee paid |
| poster | `post`, `openVault` | the reward, the claim and reveal deadlines; the hash of the test vault, and later its key |
| anyone | slash proofs, `warm`, `draw`, `resolve`, `finalize` | the statements proved, the panel drawn, the outcome |

## A machine registration

A registration is the most revealing call in the set. Its calldata and the
`Registered` and `PostureAttested` events show:

- **Fixed identifiers.** The TPM endorsement key hash and its attestation
  public key. Each identifies one physical TPM, which stays recognisable
  for its life whatever address registers it.
- **Addresses.** The operator address that signs for the machine, and the
  address its bond returns to.
- **What it runs.** The boot image, the capsule set (`release_set`), and
  the registry root of the capsules running.
- **Device isolation.** The IOMMU vendor, whether it enforces, and the
  count of unconfined grants and identity-mapped devices.
- **The TPM quote.** It is passed whole, so its clock info (the TPM
  clock, reset count and restart count), its firmware version and the
  qualified signer name are public too.
- **Time and bond.** The reference block, so roughly when the quote was
  made, and the bond amount.

A re-attestation repeats the quote, posture and new release. Operators who
need their machines unlinkable should know that, under the current design,
a bonded machine is a public, persistent identity. The anonymous
membership statement (E-7a) is the planned alternative: a private bonded
leaf and a per-context tag in place of the machine id.

## Shielded transfers

A transfer inside the shielded pool reveals far less than the calls above.
What it does reveal depends on how it is submitted. A sender may submit its
own transfer, or hand it to an open aggregator that batches many transfers
into one proof. `docs/security/private-transfers.md` sets out what each
route makes public, including the submitting address, the batch it joins
and the gas it pays. This page does not repeat it.

## What no call reveals

- **Wallet keys.** the private keys of the wallet.
- **Purchased content.** A bought the content of the package is identified only by
  its hash.
- **Network address.** the IP address of the user, when the private route is
  used.
- **The test vault.** the hidden test vault of a bounty stays hidden until the
  poster opens it.

These hold only if the sending address is not otherwise tied to the user,
for example by a centralised exchange records of who funded it.
