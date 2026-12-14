# Trust in the Agora

A buyer in the Agora relies on three things the code enforces: a seller is a bonded machine whose whole bond goes to anyone who proves it signed a contradiction; a dispute is decided by five bonded machines drawn at random, voting by commit and reveal; and a review is bound to the install receipt of the machine that wrote it. None of it is anonymous yet: every machine is a public bond id and every review names its key.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    opener[settlement, registry or TPM challenge]:::trusted
    jury[NoxJury]:::trusted
    bond[NoxMachineBond]:::trusted
    jurors[five drawn machines]:::ring3
    prover[any account with signed statements]:::ring3
    verdict[verdict to the opener]:::trusted
    slashed[machine slashed]:::refused
    opener -->|open a panel| jury
    jury -->|draw by warmed bond| bond
    bond -->|seats| jurors
    jurors -->|commit, then reveal| jury
    jury -->|three of five decide| verdict
    verdict -->|claim does not hold| slashed
    prover -->|equivocation or contradiction| slashed
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## Juries of five

- A panel is opened by the settlement or a client contract, with up to 9 machines excluded ([`nox/vyper/src/jury_draw.vy:29`](../../../nox/vyper/src/jury_draw.vy#L29 "open")). Anyone draws it: five distinct jurors by the bond draw weights, seeded by the RANDAO mix of the draw block proved by its header ([`nox/vyper/src/jury_verdict.vy:43`](../../../nox/vyper/src/jury_verdict.vy#L43 "draw")).
- Panel size 5, majority 3 ([`nox/vyper/src/jury_state.vy:17`](../../../nox/vyper/src/jury_state.vy#L17 "SIZE")). Jurors commit within 2 days and reveal in the next 2 ([`nox/vyper/src/jury_votes.vy:29`](../../../nox/vyper/src/jury_votes.vy#L29 "commitVote"), [`nox/vyper/src/jury_votes.vy:49`](../../../nox/vyper/src/jury_votes.vy#L49 "revealVote")).
- A first decision can be appealed for 2 days against a deposit of 5 seat locks ([`nox/vyper/src/jury_appeal.vy:32`](../../../nox/vyper/src/jury_appeal.vy#L32 "appeal")). A juror that does not reveal the outcome forfeits up to one seat lock to those that did ([specification-jury.md](../../../nox/vyper/docs/specification-jury.md)).
- New panels need at least 25 machines with draw weight ([`nox/vyper/src/NoxJury.vy:60`](../../../nox/vyper/src/NoxJury.vy#L60 "MIN_JURY_MACHINES")), and a machine counts at most six minimum bonds of weight ([`nox/vyper/src/bond_state.vy:362`](../../../nox/vyper/src/bond_state.vy#L362 "DRAW_CAP_MULT")).

On the OS side, `nonos_nox_work` names the next juror step of a panel ([`userland/nonos_nox_work/src/jury_step.rs:58`](../../../userland/nonos_nox_work/src/jury_step.rs#L58 "step")), signs it only under a jury duty the owner grants once ([`userland/nonos_nox_work/src/jury_duty.rs:55`](../../../userland/nonos_nox_work/src/jury_duty.rs#L55 "duty_allows")), and picks the vote on a sealed-tests bounty by running the hidden tests on each revealed solution ([`userland/nonos_nox_work/src/jury_judge.rs:81`](../../../userland/nonos_nox_work/src/jury_judge.rs#L81 "judge")).

## Slashing

Anyone holding two signed statements with the same machine, kind, subject and sequence but different bodies calls `proveEquivocation` ([`nox/vyper/src/bond_slash.vy:182`](../../../nox/vyper/src/bond_slash.vy#L182 "proveEquivocation")); a statement naming an attestation the machine never made, or another release, goes to `proveContradiction` ([`nox/vyper/src/bond_slash.vy:203`](../../../nox/vyper/src/bond_slash.vy#L203 "proveContradiction")). The settlement, the registry and the TPM challenge slash on a verdict through `slashFor` ([`nox/vyper/src/bond_slash.vy:224`](../../../nox/vyper/src/bond_slash.vy#L224 "slashFor")). Each takes the whole bond:

[`nox/vyper/src/bond_slash.vy:91-94`](../../../nox/vyper/src/bond_slash.vy#L91-L94 "half")

```python
    bond_state.totalBonded -= m.bond
    half: uint256 = m.bond // 2
    bond_reward._credit(prover, half)
    bond_reward._distribute(m.bond - half)
```

The other half is spread over active bond, or burned when none is active ([economics](../../../nox/vyper/docs/economics.md)). The endorsement key of a slashed machine registers again only under a fresh id, with a fresh bond ([`nox/vyper/src/bond_state.vy:172`](../../../nox/vyper/src/bond_state.vy#L172 "_free_key")).

## The TPM challenge

No list admits machines. Anyone may pay the jury fee and ask whether a bonded machine runs in a genuine TPM; five other machines check that its endorsement certificate chains to a pinned vendor root and that it answers TPM2_ActivateCredential ([`nox/vyper/src/tpm_challenges.vy:41`](../../../nox/vyper/src/tpm_challenges.vy#L41 "challenge")). Three votes of not genuine slash it, half to the challenger; a failed or split panel burns the fee and leaves the machine as it was ([`nox/vyper/src/tpm_challenges.vy:81`](../../../nox/vyper/src/tpm_challenges.vy#L81 "onVerdict")). Once per 7,200 blocks anyone may open a challenge with no fee on a machine drawn by weight, so every machine is checked without a challenger ([`nox/vyper/src/tpm_audit.vy:38`](../../../nox/vyper/src/tpm_audit.vy#L38 "audit")).

## Reviews

A review is an NRV1 record: stars and words about one release, naming the BLAKE3 of the install receipt of the writer, signed by the Ed25519 review key of that machine ([abi/review.md](../../../abi/review.md)). The reader takes every field strictly or refuses the whole record ([`userland/nonos_review/src/read.rs:32`](../../../userland/nonos_review/src/read.rs#L32 "read")). The receipt is keyed by a secret drawn from the seed of the review key, so another machine cannot make it ([`userland/capsule_market/src/reviews/writer.rs:42`](../../../userland/capsule_market/src/reviews/writer.rs#L42 "receipt")). The City carries 32 reviews an hour from one peer and 256 from all ([`userland/city_agora/src/carry.rs:18`](../../../userland/city_agora/src/carry.rs#L18 "PER_PEER")); the market keeps 40 a listing and 512 in all ([`userland/capsule_market/src/reviews/book.rs:28`](../../../userland/capsule_market/src/reviews/book.rs#L28 "PER_LISTING")). Each attack on reviews and what stops it is in [Agora threats](../../security/agora-threats.md#reviews).

## Takedown

| What ends | How | Code |
|---|---|---|
| a release that does not rebuild | a jury refutes its claim on the release registry; INSTALL_READY then answers not ready | [`withdrawn.rs:27`](../../../userland/capsule_market/src/install_ready/withdrawn.rs#L27 "withdrawn") |
| a release row on chain | the operator of its active machine withdraws it, for good | [`NoxListingRegistry.vy:135`](../../../nox/vyper/src/NoxListingRegistry.vy#L135 "withdraw") |
| new purchases of a listing | `delist` by the machine operator; existing orders stand | [`settle_listings.vy:97`](../../../nox/vyper/src/settle_listings.vy#L97 "delist") |
| a developer key on this machine | Stop trusting, taken only from the desktop shell | [`untrust_local.rs:31`](../../../userland/capsule_market/src/server/handlers/untrust_local.rs#L31 "handle") |

A takedown waits on the chain: until the market has read the claim, the install is not held back, and a refutation is seen within 30 minutes ([Agora threats](../../security/agora-threats.md#what-is-not-stopped)).

## What the chain reveals

No relayer exists: each call is sent by the account it concerns ([submitters.md](../../../nox/vyper/docs/submitters.md)).

| Party | Public on chain |
|---|---|
| any sender | address, nonce and history, the address that funded it with gas, block and time, the full calldata |
| buyer | the listing, the price, the escrow choice, the payout address |
| seller | kind, price model, price, payout address, content and claim hashes, stake, and the signed statement of the operator |
| bonded machine | the endorsement key hash and attestation key, which identify one TPM for its life; operator and owner; measured image and release set; DMA posture; the whole quote with its clock and firmware fields |

What no call reveals: private keys, the content of a purchased package (named only by its hash), and a bounty vault until its poster opens it.

## What is not anonymous yet

- A machine is a public, persistent identity: until the anonymous statement exists, the contracts know each machine by its bond id and its operator signatures. The statement, a private bonded leaf with a per-context tag, is row E-7a, not started ([nox-agora.md](../../roadmap/nox-agora.md), [`formal/Formal/Nox/Anon.lean`](../../../formal/Formal/Nox/Anon.lean)).
- Payments settle in the open; none passes through a shielded pool.
- A review names its key, so the reviews of one machine are linked; version 2 of the record would close this with the same proof.
- A user limits linkage only by funding a fresh address for each use, from an address not already tied to them.

## Limits

- A party holding most machines with draw weight decides juries; the draw cap and TPM challenges bound how fast it gets there, not whether ([threat-model.md](../../../nox/vyper/docs/threat-model.md)).
- If no one draws with a header proof for 128 blocks, the block hash seeds the draw, and the builder of that block could seat its own machines.
- A stolen operator key can sign statements that slash its own machine.
- A juror that leaks sealed tests is not caught on chain.
- Rows E-3 (juries on a booted image), E-7 and E-7a are open ([privacy.md](../../release/0.9.4/privacy.md#nox-and-the-agora)).

## Check it yourself

```sh
(cd nox/vyper && python3 -m pytest -q tests/test_jury.py tests/test_tpm_challenge.py tests/test_disputes.py)
cargo test --manifest-path userland/nonos_review/Cargo.toml
cargo test --manifest-path userland/city_agora/Cargo.toml
cargo test --manifest-path userland/nonos_nox_work/Cargo.toml
```
