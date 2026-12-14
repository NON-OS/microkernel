# capsule_keyring

## Role

`capsule_keyring` is the in-memory key store: it keeps key records for the
capsules that own them, holds the wallet Ethereum and NOX keys, signs with
them, and seals the account of the wallet into a vault record that survives a reboot.
It ships and is spawned at init; it is not parked. The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md),
and the wallet page is
[docs/using/wallet.md](../../docs/using/wallet.md).

```text
client capsule (wallet, login, ...)
    |
    | keyring IPC, service:4098:keyring
    v
keyring -- resolve_caller --> in-memory store, 128 keys, 16 per owner
    |                             |
    |                             `-- CryptoMachineKey -> nonos_vault seal
    `-- reply on reply:4099:endpoint.4294967298
```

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
  the key of the record from (`src/vault/root.rs`). secp256k1 signing and public keys are
  computed in process by `nonos_secp256k1` (`src/server/secp.rs`), not by a
  kernel call. The kernel holds no user keys and no keyring policy.

## Interface contract

38 ops, all listed in `ALL` in `src/protocol/ops.rs`, where a const assertion
(`all_distinct`) fails the build if two share a code. They are served by
`src/server/dispatch.rs`:

| Ops | Purpose |
|---|---|
| `OP_STORE`, `OP_RETRIEVE`, `OP_DELETE`, `OP_METADATA`, `OP_COUNT` | caller-owned key records |
| `OP_LOCK`, `OP_UNLOCK` | lock or release one entry the caller owns |
| `OP_LIST` (31) | `[pid u32][key type u8]` -> `[count u32][id u32 each]`: the caller ids of one kind |
| `OP_WALLET_IMPORT`, `OP_WALLET_GENERATE`, `OP_WALLET_GENERATE_HD`, `OP_WALLET_RECOVER`, `OP_WALLET_DERIVE` | create or derive a wallet key: from a 32-byte secret, at random, or from a BIP39 mnemonic (m/44'/60'/0'/0/0) |
| `OP_WALLET_ADDRESS`, `OP_WALLET_EXPORT` | the Ethereum address; the raw key, to its owner only |
| `OP_SIGN_TYPED_DATA` | a recoverable EIP-712 signature over an entry of the table of the keyring (`src/server/typed/`); see below |
| `OP_SIGN_NOX_STAKE_APPROVE`, `OP_SIGN_NOX_STAKE`, `OP_SIGN_NOX_UNSTAKE`, `OP_SIGN_NOX_STAKE_LOCKED`, `OP_SIGN_TX` | raw signed EIP-1559 transactions |
| `OP_LIST_WALLET_RAILS` | the wallet rails and their status |
| `OP_VAULT_SEAL`, `OP_VAULT_OPEN`, `OP_SHIELD_MATERIAL`, `OP_SHIELD_SEAL`, `OP_SHIELD_OPEN` | seal, open and shield the account record of the wallet; the wallet only |
| `OP_SIGN_NOX_RECEIPT` (11), `OP_SIGN_NOX_APPROVE` (12) | retired: EINVAL. Both signed for the retired, upgradeable ReceiptSettlement proxy; the numbers stay reserved (`src/protocol/retired.rs`) |
| `OP_SIGN_ETH_TRANSFER` (13), `OP_SIGN_NOX_TRANSFER` (18) | retired: EINVAL. Each signed a plain transfer for any caller and no part of the OS asked for either; the numbers stay reserved |
| `OP_LOCK_SET` (32), `OP_LOCK_CHECK` (33), `OP_LOCK_LOAD` (34), `OP_LOCK_STATE` (35) | the passphrase verifier of the lock screen; see below |
| `OP_ALLOW` (50), `OP_SPEND` (51), `OP_REFUSED` (52) | agent allowances: what an agent may pay in NOX and to whom; see below |

Creating, importing and signing go only to the names that use them
(`src/protocol/callers.rs`, asked by `src/server/key_gate.rs` before any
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

Every op that names an owner goes through `resolve_caller` (`src/server/caller.rs`):
the pid in the request is accepted only when it equals the pid the kernel stamped
on the message, and sender 0 is refused. A frame too short to carry a sequence
number is answered with `EINVAL` under sequence 0.

Key types 10 (`BtBond`, 48 octets) and 11 (`BtLocalIrk`, 17 octets) are kept
for a service name, not a pid (`src/store/named.rs`). Only a process that owns a
name in `BOND_HOLDERS` (`src/server/bond_gate/rule.rs`: `driver.bt_usb0`) may
store them. The reaper leaves them when that pid ends. Before any request is
answered, the records go to whichever pid owns the name now, so a restarted
driver finds its bonds with `OP_LIST`. They last the boot only until
Decision 27.

### The verifier of the lock screen (32 to 35)

The keyring holds the one verifier the lock screen checks against
(`src/lock/`, wire and record in `userland/nonos_lock`). It never holds the
passphrase: a set or a check derives an Argon2id tag (RFC the second recommended parameters of 9106: 64 MiB, three passes, four lanes; about 0.3 s a check
on a 2.1 GHz Xeon core) under a 16-byte random salt, compares it with the
held tag in constant time, and wipes the request, the derived tag and the
work area. Wrong entries are counted in the record; after three, each next
attempt waits 2 s, doubling to 15 min, and during the wait nothing is
derived (`E_WAIT`).

| Op | Callers | Body | Answer |
|---|---|---|---|
| `OP_LOCK_SET` | `desktop_shell`, `app.setup_wizard` | `pid u32, cur_len u16, new_len u16, cur, new` | the blob to keep; the current one must be right when one is held |
| `OP_LOCK_CHECK` | `desktop_shell` | `pid u32, len u16, passphrase` | 0 and the blob, or `E_WRONG` with the count and the blob, or `E_WAIT` with the count |
| `OP_LOCK_LOAD` | `desktop_shell` | `pid u32, blob` | taken only when none is held (`E_EXIST`); `E_NOENT` when this machine cannot open it |
| `OP_LOCK_STATE` | `desktop_shell` | `pid u32` | held or not, the count, the blob |

The blob is the record sealed with `nonos_vault` under the machine key
(record name `keyring.lock.verifier`). On a machine with no TPM it is the
record in the clear, and a clear blob is taken back only on a machine with no
TPM, so one cannot stand in for a sealed record. The shell keeps the blob on
disk; the keyring keeps nothing. The gate is `src/protocol/lock_callers.rs`,
apart from the creators of the key store, since these callers own no keys. The
the heap of keyring is 16 MiB plus 68 MiB for the work area; when that much is not
to be had it starts with 16 MiB and a set or check answers `E_NOMEM`.

### Agent allowances (50 to 52)

An agent the forge runs pays NOX only through the keyring, and only within
the allowance its owner gave it (`src/allowance.rs`, handlers in
`src/server/handlers/agent.rs`, table, log and wire in
`userland/nonos_allowance`). An allowance names the agent (32 bytes, the
hash its box and task go by), the user key it pays from, a limit in NOX
smallest unit and one to sixteen recipients; at most 32 agents hold one.

| Op | Callers | Body after `pid u32` | Answer |
|---|---|---|---|
| `OP_ALLOW` | the windows of the wallet | `agent[32], key u32, chain u64, max_fee u128, for_ms u64, limit u128, count u8, recipient[20] x count` | none; an agent allowed again keeps what it spent; it expires `for_ms` after the keyring reads it |
| `OP_REVOKE` (53) | the wallet that set the allowance | `agent[32]` | none; `ENOENT` when that wallet set none for it |
| `OP_SPEND` | no one yet (see below) | `agent[32]`, then `OP_SIGN_TX` frame from its chain id on | the signed transaction |
| `OP_REFUSED` | the wallet windows | `from u32` | `count u8`, then `number u32, agent[32], recipient[20], amount u128, why u8` for each refusal numbered `from` or later |

`OP_SPEND` signs only a NOX payment: a transaction to the NOX token contract
of its chain (`nonos_nox_config`), worth no ether, whose data is exactly
`transfer(address,uint256)`. The allowance must name the transaction chain
id, pay more than nothing, carry a priority fee no higher than its max fee
per gas, keep the most it could pay in fees (gas limit times max fee per
gas), added to what its earlier payments could have, within its `max_fee`
ceiling for all of them, name its recipient and have the amount left under
its limit; then it is signed with the key of the user, as the user, and only
once signed are its amount and its fee counted. A payment refused for what it
asked is answered `ENOENT` (no allowance), `EACCES` (a recipient not named),
`EDQUOT` (past the limit) or `EINVAL` (not a NOX transfer, another chain, a fee past the ceiling or a tip past the max fee, or a payment of 0), and kept in the
refusal log, the newest 64, numbered so a reader that kept the last number
knows what it missed. Allowances last the run of the keyring at most: each one
expires at the uptime its `for_ms` set (a spend after it is answered
`ETIME`), a full table of 32 lets go of the expired ones to take a new one,
and the wallet that set one may revoke it. No caller may
`OP_SPEND` yet: the keyring knows a caller by the service name it holds, and
nothing reserves the name of a forge as init reserves the wallets', so it gets a
caller only when a forge capsule ships under a reserved name. The gate is
`src/protocol/allowance_callers.rs`; the proofs are `userland/allowance_proofs`.

### `OP_SIGN_TYPED_DATA` (30)

Request: `pid u32 | key u32 | entry u16 | reserved u16 = 0 | chain_id u64 | n u8 | n x 32-byte words`,
little-endian, the words the EIP-712 encoding of the fields of the entry in order.

Reply, 181 bytes: `signer[20] | domainSeparator[32] | structHash[32] | digest[32] | sig[65]`.

The caller never supplies a type, a domain or a verifying contract: those come
from the table in `src/server/typed/`, which reads each struct, its domain and
the address of the contract on each chain from `nonos_nox_config`. It has three
entries:

- 1, `Voucher` under "NONOS Settlement", callable by the `payment` service. Its
  `payer` field must be the address of the signing key.
- 2, `PublisherBinding`, under "NONOS Bond", callable by the wallet.
- 3, `ReleaseAttest`, under "NONOS Bond", callable by the wallet.

A request is signed only when every one of these holds:

- the caller owns one of the services of the entry;
- `resolve_caller` passes;
- the chain is mainnet or Sepolia;
- the contract of the entry is deployed on that chain;
- every word is a canonical encoding of the type of its field;
- the key is the caller, unlocked and unexpired.

Failures answer `EACCES` for the caller, `ENOENT` for a contract not deployed,
and `EINVAL` for anything else. No contract is deployed yet, so every entry
refuses with `ENOENT`. `wallet_proofs` holds the pure code of the table and pins its
hashes.

`OP_LIST_WALLET_RAILS` returns:

```text
u32 count
repeat count:
  u8  symbol_len
  u8  family
  u16 status
  u32 flags
  u64 chain_id
  u8  contract_address[20]
  u8  symbol[symbol_len]
```

Enabled rails are ETH and NOX. PR is config-required. SAL is a separate Salvium
track and is reported reserved until the native Salvium wallet core capsule is
ported and tested.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x10000038` is the whole authority the capsule asks
for: IPC for `mk_ipc_recv_from`/`mk_ipc_send`, Memory for the heap, Crypto for
`CryptoRandom` and `CryptoMachineKey`, and Keyring to own its endpoints. It holds no device, MMIO, IRQ, DMA, PIO,
filesystem, network, admin or debug capability, and no Keyring bit. The kernel
installs the mask from the verified manifest at spawn; the capsule cannot widen
it.

## Developer key

A development seal builds the keyring with the `dev-publish` feature
(`CAPSULE_DEV_CARGO_FEATURES` in `Capsule.mk`), and only that build has the
developer key code (`src/devkey`, compiled in by `main.rs` and routed by
`server/dispatch.rs` under the feature). A release keyring has no signing
path: it answers ops 60 to 65 as any op it does not know. Their frames, for
the keyring and the Terminal both, are `userland/nonos_devkey`.

- Each app has its own key, Ed25519. Its seed is BLAKE3 `derive_key` under
  the context `NONOS keyring developer key v2 per app`, which no other
  derivation in the tree uses, of the keyring machine root followed by the
  app name with its length before it (`src/devkey/derive.rs`). So the same
  app has the same key on every boot of this machine, two apps of one
  machine have keys that nothing in their listings links, and no other
  capsule or machine can derive any of them. The Marketplace window trusts
  each app key on its own. Nothing keeps a key: it is derived for one op
  and the root, the seed and the private half are wiped after. Its id is
  BLAKE3-256 of the public key; a debug line names only its first 8 bytes.
- Only a Terminal (`app.terminal` to `app.terminal.3`, the name the registry
  says the kernel-stamped sender serves) may ask, and the body names the
  sender pid. No other op opens to a Terminal.
- `OP_DEV_KEY` (60) names an app and answers the 32-byte public key of
  that app. It signs nothing. An app name follows the kernel strip rule:
  1 to 32 bytes of printable ASCII, no quote, no backslash
  (`nonos_devkey::wire::app_named`).
- `OP_DEV_PUBLISH` (61) takes a proposal from `nonos dev publish`, checks it
  strictly (`nonos_dev_listing::summary`: one entry document of this key,
  under `community.`, one release, unsigned), draws a 16-byte nonce from
  seeded entropy, and has the kernel ask the person on its own strip
  (MkWorkbenchConsent ASK_PUBLISH, `src/devkey/consent.rs`), under the key
  of the app the proposal names. That name is read once from the proposal:
  the key is derived from it, the strip shows it and the kept ask holds
  it, and a proposal whose listing names another app is refused before
  the kernel is asked. The strip shows the app, the
  release number (the 16 hex digits of the release id) and the digest of
  the proposal, approved only by the code typed back. It keeps the proposal
  with the ticket and the time it asked, at most four at once
  (`src/devkey/pending.rs`, behind a lock) and one at a time for each
  asker; a full table, or an asker with one waiting, drops asks older than
  75 s, longer than a code stands on the strip, with no kernel call, and
  else answers EBUSY. It answers EINPROGRESS with the ticket.
- `OP_DEV_PUBLISH_DONE` (62) is polled by the Terminal that asked, and by no
  other pid. It asks the kernel (APPLY_PUBLISH) for that ticket, digest and
  nonce: EINPROGRESS while the code stands; on approval it seals the kept
  proposal, never bytes from the poll, and answers the index; a decline or
  a lapse drops the ask and signs nothing. The kernel writes the decision
  record of every ask; the keyring line is a debug echo.
- `OP_DEV_PUBLISH_WITHDRAW` (63) is sent by the Terminal that asked when it
  stops waiting (Ctrl+C or its 70 s bound): the kernel takes the ask off the
  strip (WITHDRAW_PUBLISH) and the kept proposal is dropped, so nothing is
  left there to approve. No other pid may take it back.
- `OP_DEV_QUOTE` (64), ADR 0003, takes the app, the caps its program
  requires, the receipt of its build and its trailer. The keyring has the
  kernel quote that receipt for the public key of the app
  (MkWorkbenchConsent QUOTE_PUBLISH, on a development kernel alone), puts
  the document in link 7, keeps the quoted receipt for the asker and
  answers only its BLAKE3-256, never the document (`src/devkey/quote.rs`).
  A proposal whose anchor 3 is that hash is asked on the strip with the
  quote byte set, and the strip says the release carries a TPM quote; any
  other proposal wipes the kept receipt and is asked without it.
- `OP_DEV_QUOTED` (65) hands that receipt to its asker once, and only after
  the person approved that very ask; else EACCES. A refusal, a
  withdrawal, another ticket or 75 s without a step wipes it
  (`src/devkey/kept.rs`, four at most, one for each asker).
- The index serial is the keyring own: `max(now_ms, last + 1)`. The last
  one given restarts each boot, so the Agora must refuse a listing whose
  serial is not above the last it holds for that key.

Open: the caller identity by its measured capsule, not the registry name
alone; rotation, a new key of an app under a `v3` context with a revocation
note the Agora honours, which does not exist yet.

## Privacy and persistence

Key records live only in capsule memory and are gone at reboot. The one
exception is the account of the wallet: `OP_VAULT_SEAL` returns a blob sealed by
`nonos_vault` under a key derived per record from the machine root, which the
wallet keeps itself. Only the wallet may seal or open it: `may_use_vault`
accepts a sender only when it owns one of `app.nonos_wallet`,
`app.nonos_wallet.1` or `app.nonos_wallet.2` (`src/server/vault_gate/rule.rs`).
After each request the receive buffer is wiped (`src/server/wipe.rs`,
`src/server/zeroize.rs`).

## Runtime lifecycle

Spawned once at init through the verified path, first of the after-ramfs
capsules. It registers `service:4098:keyring`, looks up the wallet pids with
`MkServiceLookup` for the vault gate, then loops: `MkIpcRecvFrom` for a request
with its sender pid, dispatch, `MkIpcSend` for the reply, `MkYield` between
turns. A reaper (`src/server/reap.rs`) runs every two seconds while requests
arrive, and before any request when the store is full, using `MkPidAlive` to
drop the keys of owners that ended. On a fatal setup failure it calls `MkExit`.

## Failure model

Oversized or malformed frames, an unknown op, an unauthorized caller or a
signing or vault backend failure return explicit protocol errors
(`src/protocol/errno.rs`). A key answers only the pid that stored it; a request
from any other pid is refused rather than served. A dead or restarted capsule is
reported to clients with an errno of its own by the kernel path.

## Current implemented surface

The 31 ops above, served by the handlers under `src/server/handlers/`, over the
store in `src/store/` (128 keys, 16 per owner, `MAX_KEY_SIZE` 256 bytes). EIP-712
and EIP-1559 encoding live under `src/server/eip712/` and `src/server/eip1559/`;
RLP under `src/server/rlp/`; the vault under `src/vault/`. Nothing else.

## Wire format

Every request carries an 8-byte header: a `u32` sequence number and a `u16` op
(`HDR_LEN = 8`, `src/protocol/types.rs`), then the payload of the op. The reply echoes
the sequence number and carries a status with the result bytes. A frame shorter
than the header is answered `EINVAL` under sequence 0. The kernel reply endpoint
is `0x1_0000_0002`, distinct from ramfs, entropy and crypto so concurrent
in-flight requests cannot cross-route.

## State ownership

The capsule owns the whole key store in its own memory: up to `MAX_KEYS` (128)
records, at most `MAX_KEYS_PER_OWNER` (16) per owner. It owns no persistent
state. The sealed vault blob is owned and stored by the wallet, not here. No key
is ever mirrored into kernel service state.

## Operating rules

- Hold one owner to `MAX_KEYS_PER_OWNER` of `MAX_KEYS`, so no program can starve
  every other program of a slot.
- Drop the keys of an owner that ended, each wiped as its own delete would have;
  checked every two seconds while requests arrive, and before any request when
  the store is full (`src/server/reap.rs`, `src/store/ended.rs`). Records kept
  for a name stay, for the next owner of the name.
- Only the owner of a `BOND_HOLDERS` name stores key types 10 and 11.
- `unlock` and its locking twin act only on an entry the caller owns.
- Only the wallet pids may seal or open the vault.
- Never mirror keys into kernel service state; wipe the receive buffer after
  each request.

## Release target

0.9.2.

## Release evidence

`userland/wallet_proofs` (`keyring_owner_tests.rs`) runs the real store on the
host: the per-owner share and the dropping of ended owners' keys, with the vault
gate rule exercised there too. `keyring_bond_tests.rs` covers records kept by
name: refused through `OP_STORE` plain path, kept past their pid, adopted by
the next owner of the name, listed per kind, and the per-owner share across a
restart. The static gate `nonos-ci/run-static-checks.sh`
runs `scripts/check_mirror_caps.py` over the capability word of the spawn mirror.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x38`, Keyring bit absent.
- [ ] `ALL` lists every op and `all_distinct` holds (no shared code).
- [ ] `keyring_owner_tests.rs` passes: per-owner cap, ended-owner reaping and
      the vault gate rule.

## Explicit non-goals today

No hardware secure element or remote sync. The passphrase of the lock screen is
entered in the trusted band of the shell and only checked here. The vault blob is stored
by the wallet, not here. The capsule serves no on-disk key file.

## Verification

- Build: `make -B nonos-mk-keyring`; sign through the shared capsule rules.
- Host proofs: `userland/wallet_proofs` (`keyring_lock_tests.rs` for the lock
  verifier and its gate), `userland/lock_proofs` and `userland/devkey_proofs`
  for the developer key.
- Static gate: `bash nonos-ci/run-static-checks.sh`, including the mirror
  capability check.
