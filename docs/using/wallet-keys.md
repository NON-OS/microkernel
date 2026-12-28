# Wallet: keys, the TPM and the network

Where wallet keys live, how signing works, what NONOS keeps, the part the TPM plays, and when the wallet uses the network.

## Where keys live and how signing works

- The private key lives in `capsule_keyring`, in memory. The wallet window asks the keyring for an address, a signature or a sealed copy over IPC. The keyring answers a request only for the process that stored the key, and the kernel stamps who sent each message ([`key_gate.rs:15-16`](../../userland/capsule_keyring/src/server/key_gate.rs#L15-L16 "sender_pid")).
- The window holds secret text only while it is on screen or being typed: the words on the `Write these words on paper` screen, a key or words you type to import or restore, and the key while `Show the private key` displays it. It wipes that copy when you hide the key ([`userland/capsule_wallet_nonos/src/wallet/screen/settings/words.rs:25`](../../userland/capsule_wallet_nonos/src/wallet/screen/settings/words.rs#L25 "Show")).
- The keyring holds at most 128 keys, 16 for any one program. A wallet made from words takes two of them: its key and its words ([`constants.rs:17-21`](../../userland/capsule_keyring/src/store/types/constants.rs#L17-L21 "MAX_KEYS")).
- Signing runs in the keyring: EIP-1559 transactions for transfers and staking, with secp256k1 in the process of the keyring itself ([`sign_tx.rs:17`](../../userland/capsule_keyring/src/server/handlers/sign_tx.rs#L17 "EIP")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant W as Wallet window
    participant K as capsule_keyring
    participant N as RPC node
    W->>N: read balances, nonce and fee
    W->>K: sign this transaction
    K-->>W: signed transaction
    W->>N: broadcast once
```

The Wallet window reads balances, the nonce and the fee from the RPC node, asks `capsule_keyring` to sign, and broadcasts the signed transaction once ([`sign_tx.rs:17`](../../userland/capsule_keyring/src/server/handlers/sign_tx.rs#L17 "transaction")).

## What NONOS keeps, and the TPM

On a boot that keeps data, the wallet writes these files under `/data` in the NONOS store:

| File | What it holds |
|---|---|
| `/data/wallet.vault` | The account key, sealed by the keyring. ([`path.rs:23`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L23 "VAULT_PATH")) |
| `/data/wallet.words` | The recovery words, sealed by the keyring. ([`path.rs:29`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L29 "WORDS_PATH")) |
| `/data/wallet.accounts` | Which accounts of the phrase are in use, and the number of the last history written. Not secret. ([`path.rs:33`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L33 "ACCOUNTS_PATH")) |
| `/data/wallet.history` | What the wallet sent and received, sealed under a key of the wallet itself; always the same length. ([`path.rs:37`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L37 "HISTORY_PATH")) |
| `/data/wallet.kind` | Whether the wallet came from words or a private key. Not secret. ([`userland/capsule_wallet_nonos/src/wallet/vault/path.rs:42`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L42 "KIND_PATH")) |
| `/data/wallet.network` | Mainnet or Sepolia. Not secret. ([`userland/capsule_wallet_nonos/src/wallet/vault/path.rs:46`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L46 "NETWORK_PATH")) |

The seal is a key derived for each record from the [machine key](../overview/glossary-linux-personality.md#machine-key), which the TPM computes under an object bound to PCRs 0, 4, 7 and 9 ([`pcrs.rs:24`](../../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS")). Nothing stores that key. It is the same on every boot of this machine with this firmware and this kernel, and different anywhere else. That is why an update, or another machine, cannot open the sealed copy.

When the wallet cannot be kept, the status line says why and what to do, for example:

- `this is a live session: nothing is kept past power off, so this wallet is gone then; write down the phrase` ([`kept_status.rs:26`](../../userland/capsule_wallet_nonos/src/wallet/event/locking/kept_status.rs#L26 "Live"))
- `no machine key to seal under, so this wallet is gone at reboot: write down the phrase`, on a machine with no TPM ([`kept_status.rs:32`](../../userland/capsule_wallet_nonos/src/wallet/event/locking/kept_status.rs#L32 "NoMachineKey"))
- `the disk is full, so this wallet is gone at reboot: write down the phrase` ([`kept_status.rs:28`](../../userland/capsule_wallet_nonos/src/wallet/event/locking/kept_status.rs#L28 "DiskFull"))

## Network use

The wallet reads the chain over TLS, one batch of calls per refresh, and never over a direct connection. It takes the Nym mixnet or Tor as the default network says; under a Direct default it uses Nym, or Tor when Nym is not running. With neither running it reads nothing and says `the wallet reads the chain only over Nym or Tor, and neither is running` ([`pick.rs:83-92`](../../userland/nonos_route_link/src/pick.rs#L83-L92 "private_only")).

The shield is stricter: it uses Nym or Tor only when the default names one of them, and under a Direct default it does not connect.

The RPC node sees which addresses are asked about. Through Nym or Tor it does not see this machine address. See [Privacy networks](privacy-network.md).
