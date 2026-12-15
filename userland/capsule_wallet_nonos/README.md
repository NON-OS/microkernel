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

## Microkernel contract

- Service `service:4734:app.nonos_wallet`, reply
  `reply:4735:endpoint.app.nonos_wallet.reply`. Two more windows can open on
  the instance endpoints `app.nonos_wallet.1` and `app.nonos_wallet.2`
  (ports 4854 to 4857).
- `CAPSULE_REQUIRED_CAPS = 0x1000187d`: CoreExec, Network, IPC, Memory, Crypto,
  FileSystem, GraphicsDisplayQuery, GraphicsSurfaceCreate and Keyring. Network is what
  the network services check; FileSystem is what vfs requires before it saves
  or reads the vault blob (`src/wallet/vault/vfs.rs`). It has no raw device
  authority.
- The kernel mirror is `src/userspace/capsule_wallet_nonos`. The capsule is
  turned on by `nonos-capsule-wallet-nonos` in `microkernel-desktop-offline`,
  so every desktop image carries it.

## What it does

- **Custody.** Generate, import and recover go to the keyring
  (`src/wallet/ipc/`). The keyring returns the 12 word indices once, for the
  backup screen, and the wallet wipes its copy.
- **Keeping a wallet.** After generate, import or recover the wallet asks the
  keyring to seal the account (`OP_VAULT_SEAL`), writes the 72-byte blob to
  `/data/wallet.vault` and asks vfs to persist it. On the next boot it reads
  the blob back and asks the keyring to open it. The keyring answers either
  request only for a sender that owns one of the endpoints of the wallet.
- **Networks.** `src/wallet/chain.rs` holds Ethereum mainnet and Sepolia: the
  RPC host, the NOX and USDC contracts, staking (mainnet) and the shield pool
  (Sepolia). A switch drops every reading and review from the other network,
  closes the shield store, and is held while a broadcast or shield job runs.
- **Local dev chain.** A development or lab image (the `dev-chain` feature,
  through `CAPSULE_DEV_CARGO_FEATURES`) adds a third network, chain 31337, the
  devnet of `nox/vyper/tools/devnet.py`. It holds one RPC name, which route
  link dials directly at the address the boot lane (`--dev-chain` of
  `nix run .#qemu`) forwards to the host node; screens name the network and
  never that address or port. A release has no such network
  (`userland/wallet_proofs/src/dev_chain_tests.rs`,
  `scripts/check_devnet_feature.py`, `nox/vyper/docs/operations.md`).
- **Reads.** One JSON-RPC batch per refresh (`src/wallet/net/read_snapshot.rs`)
  over one TLS 1.3 connection, stepped a slice per tick (`src/wallet/net/step`).
  The wallet opens no socket of its own: in a release build each connection
  goes over Nym or Tor through route link (`src/wallet/net/link.rs`).
- **Signing.** A payment or a staking transaction is prepared, reviewed on a
  fresh nonce, fee and gas estimate, and signed only by the Confirm of the review,
  through the keyring generic `OP_SIGN_TX` under the picked chain id
  (`src/wallet/act`, `src/wallet/send`). It is broadcast once and its receipt
  followed. No fee is signed at zero or above 1000 gwei.
- **Shield.** The shield keys and notes live in `capsule_shield`
  (`nonos.shield`), which runs shield_core. The wallet starts its jobs and
  polls their result (`src/wallet/shield`); the screens are
  `src/wallet/screen/shield`. On mainnet the screens say the pool is not
  deployed there and offer Sepolia. On the receive screen P copies the
  shielded pool address at tree depth 26: the recovery words go from the
  keyring to the shield (`OP_POOL_ADDRESS`), only a whole `nox1` address
  reaches the clipboard, and its fingerprint is shown to compare the pasted
  copy by (`src/wallet/shield/pool_address.rs`).
- **The depth 26 pool.** On a network whose `Chain` names the pool
  (`pool` in `src/wallet/chain_nets.rs`: its address and the block of its
  first deployment transaction) the Shield screen opens the pool account
  in the shield service from the recovery words (`OP_POOL_OPEN`), has it
  read the logs of the pool (`OP_POOL_SYNC`) and shows, asset by asset,
  what can be spent and what is pending, the block read to, the payments
  waiting, and whether a withdrawal can go through a bundler: only when
  the pool holds a stake at the EntryPoint (`src/wallet/shield/pool_open.rs`,
  `pool_view.rs`, `pool_amount.rs`, `src/wallet/screen/shield/pool_home.rs`).
  **Deposit** asks the service for the calls of a payment into a note
  (`OP_POOL_DEPOSIT`) and trusts none of the answer: the wallet works out
  the units and the base units from the amount typed (`pool_units.rs`),
  and signs only one call to the pool carrying exactly that amount in wei,
  or, for a token, an approval of exactly that amount to the pool and then
  the payment (`pool_check.rs`). Each call is reviewed on fresh readings
  like any payment, signed by Confirm, and the next is reviewed only once
  the receipt of the last says it held (`pool_flow.rs`,
  `src/wallet/screen/shield/pool_form.rs`). **Send privately** and
  **Withdraw** have the service prove the transfer on this machine
  (`OP_POOL_SPEND`) and answer one settle call, which this account sends
  itself: no relayer and no bundler. Before it is shown or signed the
  wallet reads the public record inside that call and refuses it unless it
  is a settle on the pool with no wei, names this account as its payee,
  takes nothing in, and pays out exactly the amount asked to the account
  asked, or nothing at all for a private payment (`pool_spend.rs`,
  `pool_spend_check.rs`). **Insert pending** proves queued notes of this
  account into the tree the same way. A proof survives leaving the screen
  and its call is reviewed when the Shield is next up (`pool_place.rs`).
  The pool takes no fee. Ethereum mainnet names the pool:
  `0xaFd32F7b0E40844257853473602F8Cb6570E21E2`, read from block 26,627,829,
  the block of its first deployment transaction.
- **Network route.** Every request opens a `Link` on
  `nonos_route_link::Route::for_wallet`, over Nym (`net.socks5`) or Tor
  (`net.anon`) with the host name unresolved, never Direct: a Direct choice
  goes over Nym, else Tor. When neither is up the wallet says it is waiting
  for Nym or Tor, and opens no socket of its own. The TLS 1.3 client pins the Google Trust
  Services R4 root and matches the host through `nonos_tls::cert_names_host`.

## Pool seam

Swap quotes come through one trait, `QuoteProvider` in `src/wallet/pool/`,
and `active.rs` returns `Unwired`, which answers None. Swap is therefore
hidden from the home screen in 0.9.2 (`SWAP_OFFERED` in
`src/wallet/screen/home_actions.rs`); it returns once a pool is wired there.

## Privacy and persistence

The wallet writes the sealed vault, the sealed recovery words, which accounts
are in use, and whether the wallet came from a key, all under `/data/wallet.*`.
Shielded notes are those of the shield service; the account view and the shield
history live in capsule memory. Under Direct the RPC provider sees
the machine address and the accounts queried; under Nym or Tor it sees
the accounts.

Secrets in memory are wiped through zeroize: a key or words typed, a key
shown, the replies of the keyring, and every string the screens draw from them.
One thing is kept across a lock on purpose: the recovery words of a wallet
just made, until the person confirms they wrote them down. They are the
only copy, and the phrase cannot be shown again, so losing them would lose
the wallet. While locked they stay in memory but are never drawn; unlocking
returns straight to the backup screen. They are wiped on that confirmation,
when a generate fails, and when the next generate writes over them.

## The purchase consent and what it cannot stop

A purchase the store names shows nothing until the four answers of the market
are in, are for the names asked and pass `read_named`
(`src/wallet/order/terms`); an id the wallet hashes as all zeros, a hash
the crypto service did not give, is refused before any compare. The consent
then says, by the name of the wallet, whom it pays in full, and the wallet
asks to raise and focus its window; a refusal is no failure and nothing is
said of it. Buy is armed only once the consent is drawn and the window
manager says the wallet holds focus (`OP_QUERY_FOCUS`), and only after a
further second; the second starts again whenever focus is lost and won
back, and focus lost over the consent sends the purchase back to reading
its terms (`src/wallet/order/guard`). Every other press that moves value or
signs is armed the same way (`src/wallet/arm`); off the purchase, focus lost
disarms it until a fresh second has passed.

These blunt focus stealing and a fake window drawn to look like the
wallet. A click falling through an overlay that another capsule draws above
the wallet is closed: the input router checks the
the layer of the compositor under the pointer (`OP_LAYER_AT`) against the window
the hit of the manager before it delivers the click. T1b also takes the raise of a client or focus only within a second of input the router gave it, so the raise of the wallet after the POST of the store is refused (`E_PERM`) and the
dock, built only with `desktop-dock`, which no image turns on ([`userland/capsule_desktop_shell/src/protocol/errno.rs:17-24`](../capsule_desktop_shell/src/protocol/errno.rs#L17-L24 "E_PERM")), marks the wallet for attention: bringing the wallet forward is the
person act, and the second starts from that.

## Tests

`userland/wallet_proofs` mounts the pure helpers of the wallet (amounts, scaling,
the stakeable amount, the swap curve, the route text and the routed reader,
gas and fee rules, the broadcast outcome, the snapshot request and reply on
each network, the receipt parse, the chain table and the vault replace rule)
and the keyring key store and vault gate. `userland/shield_wire` tests the
shield calls' framing. `userland/tls_proofs` includes the
wallet host-name check.
