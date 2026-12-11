# NOX contracts

This page states which NOX contracts exist, which are the target, and what
each earlier dependency became. The full specification of the target set is
`nox/vyper/docs/specification.md`; this page is the map between versions.

## 1. The token

There is one token, $NOX, the ERC-20 at
`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`. Every version below holds it;
none deploys a token of its own and no holder claims or swaps anything.

Since block 26,574,147 the token runs its final implementation
(`0x961df76e76c4455fb7580A5E0330F03e4C07d409`): no upgrade path, no
blacklist, pause or fee setter; its 3-of-5 Safe
(`0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc`) can only lower the buy and
sell tax. The target set requires it:
`nox/vyper/tools/deploy_plan.py` refuses mainnet $NOX until the code behind
its proxy matches the final implementation pinned code hash and its
upgrade path is closed, both read on chain. The token source, proofs and the Safe steps
are published with the upgrade in NON-OS/SmartContracts.

## 2. The target: the Vyper set

Seven contracts in `nox/vyper/src`, Vyper 0.4.3, with no owner, admin,
pause, proxy or setter: every parameter is a constant or an immutable set at
construction, checked by `tools/check_no_privilege.py` and by halmos on
every selector, and the call graph of the deployment is proved in
`formal/Formal/Nox/Deploy.lean`.

| Contract | Role |
|---|---|
| `NoxV4Openings`, `NoxV4Verifier` | the STARK verifier of `nox_verify` v4 proofs; `RELEASES_FUNDS` is False, so no contract moves funds on its answer |
| `NoxQuoteCheck` | the TPM quote, its binding to the kernel measurement and the DMA posture |
| `NoxMachineBond` | one TPM, one machine: bonds in $NOX, slashes by proof, the jury draw weights |
| `NoxWorkSettlement` | listings, paid and escrowed purchases, pay-per-use channels, disputes, bounties and the fee pools |
| `NoxJury` | panels of five bonded machines, commit and reveal |
| `NoxReleaseRegistry` | release digests attested by machines that rebuilt them, challengeable |

Every payment carries a 10% fee, fixed in code and proved in `Fee.lean`:
50% to bonded machines by verified work, 20% to creators by verified
install, 30% to one team address that only receives. Payouts are pulled.

## 3. The previous version: v1

v1 is the reward and fee system deployed in 2026: eight Solidity contracts
under AccessControl, whose every role the Safe holds. Evidence was checked
off chain (Groth16 over BLS12-381, 192-byte proofs, 7 public inputs, a
5-contributor ceremony), and the contracts settled from authorizer-signed
Merkle roots. v1 stays deployed and governed by the Safe; the target set
does not call it.

## 4. Each v1 dependency and its replacement

| v1 dependency | Who controlled it | Replacement in the target set |
|---|---|---|
| Groth16 verification off chain, trusted-setup ceremony | the AUTHORIZER, who signed what passed | the STARK verifier on chain, no trusted setup (`NoxV4Verifier`) |
| `NoxZkCircuitRegistry`, circuits by MAINTAINER | the Safe | the verifier and quote check pinned by code hash at construction |
| `NoxContributionRegistry`, receipts submitted by AUTHORIZER | the Safe | releases attested by bonded machines and challengeable by anyone (`NoxReleaseRegistry`) |
| `NoxRewardRootManager`, epoch roots signed by AUTHORIZER | the Safe | pools paid by verified work and verified installs, in weekly epochs, with no signer |
| `NoxRewardPool`, pausable, governance emergency path | the Safe | settlement pools with pull payouts and a held-funds cap that doubles yearly by time alone |
| `NoxCapsuleRegistry`, publish fee to the treasury | the Safe | signed listings backed by stake locked from the machine bond |
| `NoxPublisherBond`, slashed by a SLASHER timelock | the Safe | machine bonds slashed only by proof or by the jury |
| `NoxMarketplaceSettlement` | the Safe | `NoxWorkSettlement`: paid, escrowed and pay-per-use |
| `NoxTreasury`, the fee router | the Safe | the fixed 50 / 20 / 30 split in `fee_split.vy` |
| DEFAULT_ADMIN, MAINTAINER, AUTHORIZER, PAUSER, SLASHER | the Safe | none: no role exists |
| $NOX with its Safe powers | the Safe | the same $NOX in its final implementation, live since block 26,574,147 |

### v1 interface to the off-chain tooling

The Rust tools in this repository are the source of truth for every
identifier.

Contribution types (the enum order is part of the interface):

    CEREMONY_ROUND        trusted-setup contribution, from the transcript
    FLEET_VERIFICATION    full-fleet pairing-check run (57/57 report)
    RUNTIME_BOOT          QEMU boot log with enforced [ZK-ATTEST] ok lines
    HARDWARE_BOOT         same evidence from real hardware
    CIRCUIT_AUDIT         written audit of the attestation circuit
    CAPSULE_AUDIT         written audit of a capsule
    CAPSULE_BUILD         reproducible capsule build with a verified trailer

Identifier derivations (blake3 derive-key, 32-byte outputs):

    circuit_id  = blake3_derive_key("NONOS:NOX:ZK:CIRCUIT:v1",
                    circuit_name || vk_sha256 || transcript_sha256
                    || be64(policy_epoch))
    evidence    = ceremony: blake3_derive_key("NONOS:NOX:ZK:RECORD:v1",
                    contribution_record_json)
                  work: blake3_derive_key("NONOS:NOX:ZK:EVIDENCE:v1",
                    kind_string || artifact_bytes)
    receipt_id  = ceremony: blake3_derive_key("NONOS:NOX:ZK:RECEIPT:v1",
                    circuit_id || evidence || lowercase_address || be32(round))
                  work: blake3_derive_key("NONOS:NOX:ZK:RECEIPT:v1",
                    circuit_id || evidence || lowercase_address
                    || kind_string || be64(epoch))
    verifier_hash = blake3_derive_key("NONOS:NOX:ZK:VERIFIER:v1",
                    receipt_id || evidence || "PASS")

Claim leaf (must match nox-merkle byte for byte):

    leaf = keccak256(keccak256(abi.encode(
        address contributor,
        bytes32 receiptId,
        bytes32 circuitId,
        uint256 amount,
        uint256 epoch,
        bytes32 poolId)))

Proofs are OpenZeppelin sorted-pair keccak256 (MerkleProof.verify
compatible). The double keccak is the OZ standard-tree leaf convention.

Receipt schemas: abi/nox_zk_contribution_receipt.schema.json (ceremony) and
abi/nox_zk_work_receipt.schema.json (all other kinds). chain_id is 1.

## 5. What is not claimed

v1 does no on-chain proof verification and its pools pay only what was
deposited into them. The target set has not been audited and is not
deployed; its verifier gives 78 provable bits, below the 100 at which it
would be allowed to release funds.

### v1 deployment (Ethereum, chainId 1)

Deployed, roles transferred, every address read back from chain.
Custody: the 3/5 Safe holds DEFAULT_ADMIN and every operational role on
all eight contracts; the deployer EOA holds nothing.

    Safe (3/5)                 0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc
    NOX token (pre-existing)   0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA
    NoxZkCircuitRegistry       0x6DFfb5D99cd0dcD3B37B1C62E8eF6C4C4142b2E7
    NoxContributionRegistry    0x6d7e47c3f5ba68C3eD92FDca2D1818ef5Fd67CD4
    NoxRewardRootManager       0xfc2dC45fa4273bedF3FBfDD6C9992e21DbdcA9f0
    NoxRewardPool              0xF31540565074a12E3327145592aB6118029880fD
    NoxTreasury                0x056cD20Fb4ec1f5A4b14eD227ba1908D4340734c
    NoxCapsuleRegistry         0x05527a86Fe152839935F0BE163F304dD330BD228
    NoxPublisherBond           0x2bA3b28Fa3765Bcb568FEfB25789A31861F42E9e
    NoxMarketplaceSettlement   0xEb84F1a40512fF91978baAa43750eb8fdAA51C90

Merkle byte parity is proven both directions: the contracts repo settles
claims generated by its JS tool against the pool logic, and this repo
nox-merkle produces the identical root for the same claims. Before any
NOX is funded the Safe runs the contracts repository launch checklist
(fee exemptions, unbonding period vs slasher delay, parameters, fund and
route, first epoch root) and registers the canonical circuit entry from
target/nox/circuit.json in NoxZkCircuitRegistry.
