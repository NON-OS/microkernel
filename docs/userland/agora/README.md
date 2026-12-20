# The Agora and NOX

The Agora is the market of NONOS: one machine sells what it built or learned (an application, a skill pack, a model pack, the solution to a bounty) and another machine pays for it in $NOX through a fixed set of Vyper contracts. What the contracts guarantee is written in their code: no owner, pause, proxy or setter; a fee of exactly one tenth of each payment, split 50/20/30; every seller a bonded machine that loses its whole bond to anyone who proves it lied; and disputes decided by five bonded machines drawn at random. No contract of the set is deployed on any network, and nothing in this section moves real funds.

## Status first

- No Agora contract is deployed. The Vyper set "is not deployed on any network and has not been audited" ([nox/vyper/README.md](../../../nox/vyper/README.md)); it holds the existing $NOX token and deploys no token of its own ([`nox/vyper/src/fee_split.vy:44`](../../../nox/vyper/src/fee_split.vy#L44 "split")).
- Every run recorded for 0.9.4 was on a local fork of Ethereum mainnet or a local devnet, with the real NOX bytecode ([nox-and-the-agora.md](../../release/0.9.4-what-is-new/nox-and-the-agora.md)). A listing was bought and the seller paid on a fork of block 26,571,166 (`nox/vyper/tests/test_fork_market.py`, row E-12 of [privacy.md](../../release/0.9.4/privacy.md#nox-and-the-agora)).
- Mainnet comes only after two independent audits, a legal review and the decision of the deployer (row E-10, open).
- The Vyper set has no mainnet addresses, so the OS pins none for it (row E-13, open). These pages name no contract address.
- Nothing in NOX is anonymous yet: the anonymous membership statement (row E-7a) is not started ([trust.md](trust.md#what-is-not-anonymous-yet)).

| Row | What it gates | Status ([privacy.md](../../release/0.9.4/privacy.md#nox-and-the-agora), [gates](../../release/0.9.4-gates-city.md)) |
|---|---|---|
| E1 | contract suites: unit, fuzz, invariant, symbolic, mainnet fork | built: 459 test functions in `nox/vyper/tests`, 19 symbolic checks |
| E-1 | machine bonds registered with a TPM quote | open; a fork run with a software TPM is recorded, below |
| E-2 | settlement: purchases, packs, pay-per-use, bounties, escrow | open |
| E-3 | juries of five re-run hidden tests | contracts built; open on a booted image |
| E-4 | paid installs and creator payouts | open |
| E-5 | no privileged function; fee split 50/20/30 exact | open; 0 findings from both checks over all 67 sources |
| E-6 | releases accepted only by reproduced builds | open |
| E-7, E-7a | anonymous STARK proofs on chain | open; E-7a not started |
| E-8 | fuzzing and symbolic checks on the bytecode | in progress |
| E8 | every listing of software a machine built carries a receipt `nonos-verify` accepts offline | open: a receipt `nonos dev publish` quotes passes all seven links, noted as quoted at publish by a key not certified |
| E-10 | mainnet after two independent audits | open |
| E-12 | a listing bought, installed and paid on the fork | built on a local fork; the wallet install on the fork open |

The E-1 evidence, in the words of its row: at block 26,628,980 (2026-12-14) the devnet flows on a mainnet fork register a swtpm 0.7.3 TPM on a quote it made, answer five jurors by TPM2_ActivateCredential and keep its bond; the registration from a booted image, with its quote made by the kernel, is open ([privacy.md](../../release/0.9.4/privacy.md#e-1-machine-bonds)).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    dev[nonos dev on the seller machine]:::ring3
    keyring[keyring developer key]:::trusted
    market[market service]:::ring3
    wallet[wallet and meter]:::ring3
    bond[NoxMachineBond]:::trusted
    settle[NoxWorkSettlement]:::trusted
    jury[NoxJury, five machines]:::trusted
    gate[install gates]:::trusted
    refused[install refused]:::refused
    dev -->|proposal| keyring
    keyring -->|sealed local index| market
    wallet -->|register with a TPM quote| bond
    wallet -->|list, buy, open channel| settle
    settle -->|lock stake, slash| bond
    settle -->|contest, score, bounty| jury
    market -->|verdict and gates| gate
    gate -->|a gate fails| refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## What can be sold

The roadmap names four goods ([nox-agora.md](../../roadmap/nox-agora.md)). On chain a listing carries a `kind` from 1 to 4 and a price model: 0 free, 1 paid, 2 per use, 3 escrowed ([`nox/vyper/src/settle_listings.vy:16`](../../../nox/vyper/src/settle_listings.vy#L16 "FREE")); `list` refuses a kind of 0 or above 4 ([`nox/vyper/src/settle_listings.vy:85`](../../../nox/vyper/src/settle_listings.vy#L85 "bad listing")). The wallet lists catalogue apps as kind 1 ([`userland/capsule_wallet_nonos/src/wallet/publish/work_flow.rs:50`](../../../userland/capsule_wallet_nonos/src/wallet/publish/work_flow.rs#L50 "KIND_APP")).

| Good | Contents | Basis for trust |
|---|---|---|
| applications | software a machine built | sealed-test hash and receipt chain on the listing |
| [skill packs](../../../abi/skill_pack.md) | adapters, task templates, sealed test suites | scores re-checkable in deterministic mode; a score can be challenged before a jury |
| model packs | models laid out for Tide: expert maps, prefetch plans, codecs | quality and speed measured on the published benchmark |
| bounties | a project, hidden tests and a NOX reward | judged by five machines re-running the hidden tests |

A bounty is not a listing: it is posted with `post` and paid by a jury verdict ([`nox/vyper/src/settle_bounties.vy:86`](../../../nox/vyper/src/settle_bounties.vy#L86 "post")).

## Pages

| Page | What it covers |
|---|---|
| [Build and list](build-and-list.md) | `nonos dev`, the developer key, the sealed local listing, the receipt chain, the install gates, listing on chain |
| [Earning](earning.md) | the machine bond, `list` and `buy`, the fee and its split, the pools, channels, escrow, contests and bounties |
| [Trust](trust.md) | juries of five, slashing, the TPM challenge, NRV1 reviews, takedown, what the chain reveals |

Related pages: [OS features and their contracts](../../nox/os-features.md), [what the OS needs on chain](../../nox/os-contracts.md), [the Marketplace window](../../using/marketplace.md), [Agora threats](../../security/agora-threats.md), and the contract documents in `nox/vyper/docs`.

## Limits

- No deployment, no addresses, no audit (E-10, E-13 open).
- No end-to-end sale on a booted image: E3, E4, E5 and E6 of [the gates](../../release/0.9.4-gates-city.md) are open.
- The quote of a bond is not yet made by the kernel, and `check_slash_three_covered` has no solver pass ([nox-and-the-agora.md](../../release/0.9.4-what-is-new/nox-and-the-agora.md)).
- A listing made with `nonos dev publish` lives on the machine that built it and installs nowhere else ([build-and-list.md](build-and-list.md#limits)).

## Check it yourself

From `nox/vyper`, as its README gives them:

```sh
python3 -I tools/check_no_privilege.py src/*.vy
python3 -I tools/check_reentrancy.py src/*.vy
tools/run_tests.sh pytest.log
```

The Lean model of the fee builds from `formal/` with `lake build`.
