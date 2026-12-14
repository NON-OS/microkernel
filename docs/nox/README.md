# NOX contracts and the OS

NOX is the on-chain economy of NONOS: thirteen Vyper contracts in `nox/vyper/src` (a machine bond,
a work settlement with a fixed 10% fee, a jury, registries, an escrow, a bounty, an anchor, a TPM
challenge and a STARK verifier) that hold the existing $NOX token and deploy no token of their own.
None of them is deployed on any network, and none has been audited
([nox/vyper](../../nox/vyper/README.md)). These pages say what the OS asks of them and how the
mainnet deployment is prepared, not done.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    wallet[Wallet and meter capsules] -->|sign kinds by selector| proto[settle_proto tables]
    proto -->|calls and views| settle[capsule_nox_settle]
    settle -->|Nym or Tor| chain[Vyper set, not deployed]
    chain -->|pull and send whole| token[NOX token]
    plan[deploy_plan.py] -->|thirteen creations, fork only| chain
    lean[Fee.lean] -->|spec of the split| chain
    plan -->|treasury in config| refused[Refused]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class wallet,proto,settle ring3
    class lean trusted
    class refused refused
```

## How it works

- **The set and its order.** The deploy plan creates thirteen contracts in a fixed order from one
  fresh deployer, so the deployer and its nonce give every address
  ([`ORDER`](../../nox/vyper/tools/deploy_plan.py#L76 "ORDER")). It refuses a configuration that
  names a treasury: what a treasury would receive is burned
  ([`deploy_plan.py:157`](../../nox/vyper/tools/deploy_plan.py#L157 "treasury")).
- **The token.** The plan reads $NOX at its mainnet address
  ([`NOX_MAINNET`](../../nox/vyper/tools/deploy_plan.py#L90 "NOX_MAINNET")); the OS pins it by
  proxy, implementation and code hash
  ([`pin_matches`](../../userland/nonos_nox_config/src/pin_check.rs#L31 "pin_matches")). A
  payment must arrive whole, or `nox_flow.vy` reverts
  ([`nox_flow.vy:37`](../../nox/vyper/src/nox_flow.vy#L37 "fee charged")).
- **The fee.** One tenth of a payment, rounded down
  ([`fee_split.vy:16`](../../nox/vyper/src/fee_split.vy#L16 "FEE_DIVISOR")); 30% of it to the team
  address, 20% to creators and the rest to work
  ([`fee_split.vy:37`](../../nox/vyper/src/fee_split.vy#L37 "team")). The Lean specification states
  the same split and proves its bounds
  ([`Fee.lean:37`](../../formal/Formal/Nox/Fee.lean#L37 "parts"),
  [`fee_bounds`](../../formal/Formal/Nox/Fee.lean#L51 "fee_bounds")); release row E-5 records that
  halmos holds the compiled split to `Fee.lean` ([privacy rows](../release/0.9.4/privacy.md)).
- **How the OS reaches the chain.** Every call goes through two tables of `settle_proto`: the
  kinds the wallet and meter may sign, by selector
  ([`kinds.rs:17`](../../userland/settle_proto/src/kinds.rs#L17 "INTENT")), and 48 views, by
  number ([`VIEWS`](../../userland/settle_proto/src/views.rs#L42 "VIEWS")). `capsule_nox_settle`
  broadcasts over Nym or Tor and holds no key ([os-contracts](os-contracts.md)).

## Pages

| Page | What it holds |
|---|---|
| [What the OS needs on chain](os-contracts.md) | the token, how the OS reaches the chain, ABI differences between the OS and the Vyper set, constants |
| [OS features and their contracts](os-features.md) | ten features (machine bond, paid installs, channels, escrow and juries, release attestation, package escrow, release publication, anchors, bounties, private payments), each with its contract, NOX flows and trust |
| [Mainnet dossier](mainnet-dossier.md) | the inputs the deployment needs, parameters, the fork dry run with sizes and gas per contract, what is open |
| [Deploying on mainnet](mainnet-deploy.md) | the steps in order with commands, the addresses NONOS reads, the rehearsal on a fork, the checklist |

Related: the contract set itself, [nox/vyper](../../nox/vyper/README.md); the market users see,
[the Agora](../userland/agora/); the fee proof,
[`formal/Formal/Nox/Fee.lean`](../../formal/Formal/Nox/Fee.lean#L23 "FEE_BPS").

## Interfaces

| Command, from `nox/vyper` | What it does |
|---|---|
| `python3 -I tools/verify_deployment.py plan CONFIG.json "$RPC_URL"` | reads $NOX, deploys the set in a local fork only, checks every pairing; writes the plan ([deploy](mainnet-deploy.md)) |
| `python3 -I tools/mainnet_dossier.py CONFIG.json 1` | the hashes anyone can recompute from the tree ([dossier](mainnet-dossier.md)) |
| `python3 -I tools/deploy_rehearsal.py http://127.0.0.1:8547 rehearsal/` | the whole deploy page against a local anvil fork, with no key ([deploy](mainnet-deploy.md)) |

## Limits

- Not deployed, not audited. Mainnet waits for two independent audits, a legal review and the
  decision of the deployer (row E-10, open, [privacy rows](../release/0.9.4/privacy.md)).
- The mainnet configuration values are not in the tree; each is an owner decision
  ([dossier](mainnet-dossier.md)).
- Rows E-1, E-2, E-4, E-5, E-6, E-7, E-7a, E-10 and E-13 are open; E-12 is built on a local
  mainnet fork only, not on chain ([privacy rows](../release/0.9.4/privacy.md)).
- NOX claims no anonymity until the membership statement of row E-7a exists
  ([privacy rows](../release/0.9.4/privacy.md)).

## Check it yourself

```
cd nox/vyper && pip install --require-hashes -r compiler.lock && tools/run_tests.sh
cd formal && lake build Formal.Nox.Fee
```
