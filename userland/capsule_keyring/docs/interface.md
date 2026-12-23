# capsule_keyring: microkernel and interface contracts

What the keyring needs from the kernel, and the operations it serves.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x10000038`: IPC (`0x8`), Memory (`0x10`), Crypto
  (`0x20`) and Keyring (`0x10000000`), which every keyring endpoint requires of
  its owner (`required_caps`). The kernel mirror (`src/security/keyring_capsule`)
  requests the same four bits. There is no optional mask. The capsule is the authority for the
  Keyring bit, so it does not hold `Capability::Keyring`; callers do.
- Service `service:4098:keyring`, reply `reply:4099:endpoint.4294967298`.
- The feature `nonos-capsule-keyring` is in `microkernel-keyring`,
  `microkernel-terminal-only` and `microkernel-desktop-offline` (and the desktop
  sets built on it). Init spawns it first in `spawn_after_ramfs`, ahead of
  entropy and crypto (`src/userspace/init/spawn_plan/core.rs`).
- Crypto (`0x20`) is for the two kernel crypto syscalls the capsule drives:
  `crypto_random` (`CryptoRandom`) for generated keys and nonces, and
  `machine_key` (`CryptoMachineKey`) for the machine root the vault derives each
  the key of the record from ([`src/vault/root.rs`](../src/vault/root.rs)). secp256k1 signing and public keys are
  computed in process by `nonos_secp256k1` ([`src/server/secp.rs`](../src/server/secp.rs)), not by a
  kernel call. The kernel holds no user keys and no keyring policy.

## Interface contract

38 ops, all listed in `ALL` in [`src/protocol/ops.rs`](../src/protocol/ops.rs), where a const assertion
(`all_distinct`) fails the build if two share a code. They are served by
[`src/server/dispatch.rs`](../src/server/dispatch.rs):

| Ops | Purpose |
|---|---|
| `OP_STORE`, `OP_RETRIEVE`, `OP_DELETE`, `OP_METADATA`, `OP_COUNT` | caller-owned key records |
| `OP_LOCK`, `OP_UNLOCK` | lock or release one entry the caller owns |
| `OP_LIST` (31) | `[pid u32][key type u8]` -> `[count u32][id u32 each]`: the caller ids of one kind |
| `OP_WALLET_IMPORT`, `OP_WALLET_GENERATE`, `OP_WALLET_GENERATE_HD`, `OP_WALLET_RECOVER`, `OP_WALLET_DERIVE` | create or derive a wallet key: from a 32-byte secret, at random, or from a BIP39 mnemonic (m/44'/60'/0'/0/0) |
| `OP_WALLET_GENERATE_HD` (21) | `[pid u32][now u64][expires u64][ticket u64]` -> `[id u32][24][24 x word index u16]`, or `EINPROGRESS`: the look for words that carry the LONEWOLF tag ended its 200 ms slice without them, ask the same again. A repeated ticket gets the wallet it made and the same words; while that wallet is held another ticket gets `EBUSY` ([`src/server/new_wallet.rs`](../src/server/new_wallet.rs)) |
| `OP_WALLET_ADDRESS`, `OP_WALLET_EXPORT` | the Ethereum address; the raw key, to its owner only |
| `OP_SIGN_TYPED_DATA` | a recoverable EIP-712 signature over an entry of the table of the keyring (`src/server/typed/`); see below |
| `OP_SIGN_NOX_STAKE_APPROVE`, `OP_SIGN_NOX_STAKE`, `OP_SIGN_NOX_UNSTAKE`, `OP_SIGN_NOX_STAKE_LOCKED`, `OP_SIGN_TX` | raw signed EIP-1559 transactions |
| `OP_LIST_WALLET_RAILS` | the wallet rails and their status |
| `OP_VAULT_SEAL`, `OP_VAULT_OPEN`, `OP_SHIELD_MATERIAL`, `OP_SHIELD_SEAL`, `OP_SHIELD_OPEN` | seal, open and shield the account record of the wallet; the wallet only |
| `OP_SIGN_NOX_RECEIPT` (11), `OP_SIGN_NOX_APPROVE` (12) | retired: EINVAL. Both signed for the retired, upgradeable ReceiptSettlement proxy; the numbers stay reserved ([`src/protocol/retired.rs`](../src/protocol/retired.rs)) |
| `OP_SIGN_ETH_TRANSFER` (13), `OP_SIGN_NOX_TRANSFER` (18) | retired: EINVAL. Each signed a plain transfer for any caller and no part of the OS asked for either; the numbers stay reserved |
| `OP_LOCK_SET` (32), `OP_LOCK_CHECK` (33), `OP_LOCK_LOAD` (34), `OP_LOCK_STATE` (35) | the passphrase verifier of the lock screen; see below |
| `OP_ALLOW` (50), `OP_SPEND` (51), `OP_REFUSED` (52) | agent allowances: what an agent may pay in NOX and to whom; see below |

Creating, importing and signing go only to the names that use them
([`src/protocol/callers.rs`](../src/protocol/callers.rs), asked by [`src/server/key_gate.rs`](../src/server/key_gate.rs) before any
handler; anyone else gets `EACCES`):

| Ops | Callers |
|---|---|
| `OP_STORE` | `driver.bt_usb0` (its bond records) |
| `OP_WALLET_GENERATE` | `payment` (the meter) |
| `OP_WALLET_IMPORT`, `OP_SIGN_TX`, `OP_SIGN_TYPED_DATA` | the windows of the wallet, `payment` |
| `OP_WALLET_GENERATE_HD`, `_RECOVER`, `_DERIVE`, the four `OP_SIGN_NOX_STAKE*`/`UNSTAKE` ops | the wallet windows |

Each of these five names owns at most `MAX_KEYS_PER_OWNER` (16) entries,
and a const assertion holds 5 x 16 within `MAX_KEYS` (128), so no other
owner can fill the store and leave the wallet with `ENOSPC`.

Every op that names an owner goes through `resolve_caller` ([`src/server/caller.rs`](../src/server/caller.rs)):
the pid in the request is accepted only when it equals the pid the kernel stamped
on the message, and sender 0 is refused. A frame too short to carry a sequence
number is answered with `EINVAL` under sequence 0.

Key types 10 (`BtBond`, 48 octets) and 11 (`BtLocalIrk`, 17 octets) are kept
for a service name, not a pid ([`src/store/named.rs`](../src/store/named.rs)). Only a process that owns a
name in `BOND_HOLDERS` ([`src/server/bond_gate/rule.rs`](../src/server/bond_gate/rule.rs): `driver.bt_usb0`) may
store them. The reaper leaves them when that pid ends. Before any request is
answered, the records go to whichever pid owns the name now, so a restarted
driver finds its bonds with `OP_LIST`. They last the boot only until
Decision 27.
