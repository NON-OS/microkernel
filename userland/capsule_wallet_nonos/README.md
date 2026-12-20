# capsule_wallet_nonos

`app.nonos_wallet`, the NONOS wallet window: an Ethereum account on mainnet
and Sepolia that holds ETH, NOX and USDC, stakes NOX on mainnet, and pays
privately through the NOX Shield on Sepolia. It never holds the private key. The key lives in
`capsule_keyring`, which generates it from a BIP39 phrase, derives
`m/44'/60'/0'/0/0`, signs on request and seals it to the TPM of the machine; the
wallet asks for each of those over IPC and keeps only the sealed blob. The
page is [docs/using/wallet.md](../../docs/using/wallet.md),
and what 0.9.2 does flow by flow is in
[wallet-0.9.2-notes.md](../../docs/using/wallet.md).

## Parts

- [The microkernel contract, what it does, and the pool seam](docs/behaviour.md)
- [Privacy and persistence, and the purchase consent](docs/privacy.md)

## Tests

`userland/wallet_proofs` mounts the pure helpers of the wallet (amounts, scaling,
the stakeable amount, the swap curve, the route text and the routed reader,
gas and fee rules, the broadcast outcome, the snapshot request and reply on
each network, the receipt parse, the chain table and the vault replace rule)
and the keyring key store and vault gate. `userland/shield_wire` tests the
shield calls' framing. `userland/tls_proofs` includes the
wallet host-name check.
