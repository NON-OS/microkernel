# capsule_keyring: runtime and release

Privacy and persistence, the lifecycle, the failure model, the wire and state, the operating rules and the release gates.

## Privacy and persistence

Key records live only in capsule memory and are gone at reboot. The one
exception is the account of the wallet: `OP_VAULT_SEAL` returns a blob sealed by
`nonos_vault` under a key derived per record from the machine root, which the
wallet keeps itself. Only the wallet may seal or open it: `may_use_vault`
accepts a sender only when it owns one of `app.nonos_wallet`,
`app.nonos_wallet.1` or `app.nonos_wallet.2` ([`src/server/vault_gate/rule.rs`](../src/server/vault_gate/rule.rs)).
After each request the receive buffer is wiped ([`src/server/wipe.rs`](../src/server/wipe.rs),
[`src/server/zeroize.rs`](../src/server/zeroize.rs)).

## Runtime lifecycle

Spawned once at init through the verified path, first of the after-ramfs
capsules. It registers `service:4098:keyring`, looks up the wallet pids with
`MkServiceLookup` for the vault gate, then loops: `MkIpcRecvFrom` for a request
with its sender pid, dispatch, `MkIpcSend` for the reply, `MkYield` between
turns. A reaper ([`src/server/reap.rs`](../src/server/reap.rs)) runs every two seconds while requests
arrive, and before any request when the store is full, using `MkPidAlive` to
drop the keys of owners that ended. On a fatal setup failure it calls `MkExit`.

## Failure model

Oversized or malformed frames, an unknown op, an unauthorized caller or a
signing or vault backend failure return explicit protocol errors
([`src/protocol/errno.rs`](../src/protocol/errno.rs)). A key answers only the pid that stored it; a request
from any other pid is refused rather than served. A dead or restarted capsule is
reported to clients with an errno of its own by the kernel path.

## Current implemented surface

The 31 ops above, served by the handlers under `src/server/handlers/`, over the
store in `src/store/` (128 keys, 16 per owner, `MAX_KEY_SIZE` 256 bytes). EIP-712
and EIP-1559 encoding live under `src/server/eip712/` and `src/server/eip1559/`;
RLP under `src/server/rlp/`; the vault under `src/vault/`. Nothing else.

## Wire format

Every request carries an 8-byte header: a `u32` sequence number and a `u16` op
(`HDR_LEN = 8`, [`src/protocol/types.rs`](../src/protocol/types.rs)), then the payload of the op. The reply echoes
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
  the store is full ([`src/server/reap.rs`](../src/server/reap.rs), [`src/store/ended.rs`](../src/store/ended.rs)). Records kept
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
