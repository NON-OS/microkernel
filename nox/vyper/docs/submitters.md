# What a direct submitter reveals

No relayer exists in the set. Every call is sent by the account it
concerns: a buyer pays from its own address, the operator of a machine sends
its own registration and votes, a challenger posts its own stake. Nothing
is sponsored, batched or forwarded. This page lists what each kind of call
makes public, so that a sender can choose which address to send from.

## Every transaction

Ethereum makes public, for any call:

- the sending address, its nonce and its history, including the address
  that first funded it with ETH for gas;
- the block and its timestamp, and to mempool observers the moment of
  broadcast;
- the gas price and limit;
- the full calldata. Events repeat most arguments, indexed for search.

## By role

| Role | Calls | Made public beyond the sender |
|---|---|---|
| buyer | `buy`, `buyEscrowed`, `confirm`, `contest` | the listing, the price, the escrow choice, the payout address |
| channel payer | `open`, `topUp`, `close`; vouchers settled by `settle` | the payee, listing, deposit, expiry and reclaim address; each settled cumulative total |
| listing machine | `list`, `delist` | kind, price model, price, payout address, content and claim hashes, stake, and the signed statement of the operator |
| machine operator | `register`, `reattest` | see below |
| machine operator | `commitVote`, `revealVote`, `attest` | the vote commitment and later the vote; the anchor and digest attested |
| challenger | `challengeScore`, `challenge` | the listing or claim challenged, the fee and stake paid |
| bounty poster | `post`, `openVault` | the reward, the two window ends, the vault commitment, and later the vault hash and key |
| any account | `proveEquivocation`, `proveContradiction`, `warm`, `draw`, `resolve`, `finalize`, `appeal` | the statements proved, the panel drawn, the outcome |

## A machine registration

A registration is the most revealing call in the set. Its calldata and the
`Registered` and `PostureAttested` events show:

- the endorsement key hash and the attestation public key, which identify
  one physical TPM for its life, whichever address registers it;
- the operator and owner addresses;
- the measured image, the release set and the capsule registry root;
- the DMA posture: IOMMU vendor, whether it enforces, the count of
  unconfined grants and of identity-mapped devices;
- the whole TPM quote, including its clock information (clock, reset and
  restart counts), firmware version and qualified signer name;
- the reference block, which dates the quote, and the bond amount.

A reattestation repeats the quote, the posture and the new release. A
bonded machine is a public, persistent identity. An anonymous form of
machine membership is not built.

## Shielded transfers

`NoxShieldPool.settle` takes one record and one proof and can be sent by
any account that holds them. The chain shows the sending address, the
`payee` that receives fee and tip, and the record in calldata: insert and
root indices, the new root, both nullifiers, the three commitments, fee,
tip, asset, amount in, amount out, the counterparty address and the note
ciphertext. A deposit names its sender as counterparty; a withdrawal names
its recipient.

## What no call reveals

- private keys;
- the content of a purchased package, which is identified only by its
  hash;
- the test vault of a bounty, until the poster opens it.

These hold for the account only as far as the sending address is not tied
to its owner by other records, such as an exchange records of who funded
it.
