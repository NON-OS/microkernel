# capsule_keyring: lock screen, allowances and typed data

Three groups of operations in detail: the verifier of the lock screen, agent allowances and `OP_SIGN_TYPED_DATA`.

## The verifier of the lock screen (32 to 35)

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
| `OP_LOCK_LOAD` | `desktop_shell` | `pid u32, blob` | taken only when none is held (`E_EXIST`); `E_NOENT` when this machine cannot open it; `E_BUSY` when the TPM did not give the key this time, and the shell stays locked and hands it over again |
| `OP_LOCK_STATE` | `desktop_shell` | `pid u32` | held or not, the count, the blob |

The blob is the record sealed with `nonos_vault` under the machine key
(record name `keyring.lock.verifier`). On a machine with no TPM it is the
record in the clear, and a clear blob is taken back only on a machine with no
TPM, so one cannot stand in for a sealed record. The shell keeps the blob on
disk; the keyring keeps nothing. The gate is [`src/protocol/lock_callers.rs`](../src/protocol/lock_callers.rs),
apart from the creators of the key store, since these callers own no keys. The
the heap of keyring may grow to 16 MiB plus 68 MiB for this work area and 64 MiB for a backup's
([`userland/capsule_keyring/src/backup/mod.rs:44`](../src/backup/mod.rs#L44 "HEAP_WITH_BACKUP")), mapped only as it is used; when
that much is not to be had it starts with 16 MiB and a set or check answers `E_NOMEM`.

## The encrypted backup (70 to 74)

The wallet's backup of the recovery words ([nonos_backup](../../nonos_backup/README.md)). `OP_BACKUP_SEAL`
takes the caller's pid, the wallet, a four-byte fingerprint and the password; the keyring reads the words it
holds for that wallet, draws a fresh salt and starts the file
([`userland/capsule_keyring/src/backup/mod.rs:66`](../src/backup/mod.rs#L66 "seal")). `OP_BACKUP_CHECK` takes a file and the password
and starts opening it once, to say whether it holds those words
([`userland/capsule_keyring/src/backup/mod.rs:91`](../src/backup/mod.rs#L91 "check")). Both answer at once: the Argon2 runs on a
worker thread ([`userland/capsule_keyring/src/backup/slot.rs:70`](../src/backup/slot.rs#L70 "start")), so the lock screen and every
other caller are answered while it runs. `OP_BACKUP_POLL` answers `EAGAIN` until it is done, then the outcome,
and the file when one was made, to the program that started it alone
([`userland/capsule_keyring/src/backup/mod.rs:105`](../src/backup/mod.rs#L105 "poll")). One job runs at a time; another asked meanwhile
answers `EBUSY`.

`OP_BACKUP_OPEN` starts opening a file to restore the wallet in it
([`src/backup/restore.rs:35`](../src/backup/restore.rs#L35 "open")). When it opens, the keyring holds the words for the
caller and the poll answers with their first address, the day of the save and whether they carry the LONEWOLF
tag ([`src/backup/restore.rs:51`](../src/backup/restore.rs#L51 "offer")). `OP_BACKUP_TAKE` with 1 stores that wallet as one
recovered from typed words, answering with the id it has when it is held already, so a repeated request makes no
second one ([`src/server/take_backup.rs:30`](../src/server/take_backup.rs#L30 "take")); with 0 it wipes the words. They are
wiped too when the caller ends. There is no count of wrong passwords and no lockout: each try costs the Argon2
the file asks for. All five are the wallet's alone, behind the vault gate and its three names. The words leave
the keyring only inside the file.

## The history key (75)

`OP_HISTORY_KEY` takes the caller's pid and a wallet and answers the 32 bytes that seal the history that wallet
keeps on the disk ([`src/server/history_key.rs:24`](../src/server/history_key.rs#L24 "derive")): an HMAC-SHA512
under the secret of the account, cut to its first half. It opens that history alone and says nothing of the
secret. It is the wallet's alone, behind the vault gate and its three names.

## The addresses of further accounts (76)

`OP_WALLET_ADDRESSES` takes the caller's pid, a wallet, a first index, a count of at most 20 and a path, and answers
the address of each of those accounts ([`src/server/words_addresses.rs:34`](../src/server/words_addresses.rs#L34 "addresses")). The wallet asks
the chain which of them were used and derives only those. No key is kept or answered. It is the wallet's alone,
behind the vault gate and its three names.

## Agent allowances (50 to 52)

An agent the forge runs pays NOX only through the keyring, and only within
the allowance its owner gave it ([`src/allowance.rs`](../src/allowance.rs), handlers in
[`src/server/handlers/agent.rs`](../src/server/handlers/agent.rs), table, log and wire in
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
[`src/protocol/allowance_callers.rs`](../src/protocol/allowance_callers.rs); the proofs are `userland/allowance_proofs`.

## `OP_SIGN_TYPED_DATA` (30)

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
