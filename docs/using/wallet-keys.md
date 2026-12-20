# Wallet: keys, the TPM and the network

Where wallet keys live, how signing works, what NONOS keeps, the part the TPM plays, and when the wallet uses the network.

## Where keys live and how signing works

- The private key lives in `capsule_keyring`, in memory. The wallet window asks the keyring for an address, a signature or a sealed copy over IPC. The keyring answers a request only for the process that stored the key, and the kernel stamps who sent each message.
- The window holds secret text only while it is on screen or being typed: the words on the `Recovery phrase` screen, a key or words you type to import or restore, and the key while `Show the private key` displays it. It wipes that copy when you hide the key.
- The keyring holds at most 128 keys, 16 for any one program. A wallet made from words takes two of them: its key and its words.
- Signing runs in the keyring: EIP-1559 transactions for transfers and staking, with secp256k1 in the process of the keyring itself.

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

The Wallet window reads balances, the nonce and the fee from the RPC node, asks `capsule_keyring` to sign, and broadcasts the signed transaction once.

## What NONOS keeps, and the TPM

On a boot that keeps data, the wallet writes these files under `/data` in the NONOS store:

| File | What it holds |
|---|---|
| `/data/wallet.vault` | The account key, sealed by the keyring. |
| `/data/wallet.words` | The recovery words, sealed by the keyring. |
| `/data/wallet.accounts` | Which accounts of the phrase are in use. Not secret. |
| `/data/wallet.kind` | Whether the wallet came from words or a private key. Not secret. |
| `/data/wallet.network` | Mainnet or Sepolia. Not secret. |

The seal is a key derived for each record from the [machine key](../overview/glossary-linux-personality.md#machine-key), which the TPM computes under an object bound to PCRs 0, 4, 7 and 9. Nothing stores that key. It is the same on every boot of this machine with this firmware and this kernel, and different anywhere else. That is why an update, or another machine, cannot open the sealed copy.

When the wallet cannot be kept, the status line says why and what to do, for example:

- `this is a live session: nothing is kept past power off, so this wallet is gone then; write down the phrase`
- `no machine key to seal under, so this wallet is gone at reboot: write down the phrase`, on a machine with no TPM
- `the disk is full, so this wallet is gone at reboot: write down the phrase`

## Network use

The wallet reads the chain over TLS, one batch of calls per refresh, and never over a direct connection. It takes the Nym mixnet or Tor as the default network says; under a Direct default it uses Nym, or Tor when Nym is not running. With neither running it reads nothing and says `the wallet reads the chain only over Nym or Tor, and neither is running`.

The shield is stricter: it uses Nym or Tor only when the default names one of them, and under a Direct default it does not connect.

The RPC node sees which addresses are asked about. Through Nym or Tor it does not see this machine address. See [Privacy networks](privacy-network.md).
