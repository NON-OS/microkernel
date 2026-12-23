# capsule_wallet_nonos: contract and behaviour

This page covers the microkernel contract of the wallet, what it does, and
the pool seam.

## Microkernel contract

- Service `service:4734:app.nonos_wallet`, reply
  `reply:4735:endpoint.app.nonos_wallet.reply`. Two more windows can open on
  the instance endpoints `app.nonos_wallet.1` and `app.nonos_wallet.2`
  (ports 4854 to 4857).
- `CAPSULE_REQUIRED_CAPS = 0x1000187d`: CoreExec, Network, IPC, Memory, Crypto,
  FileSystem, GraphicsDisplayQuery, GraphicsSurfaceCreate and Keyring. Network is what
  the network services check; FileSystem is what vfs requires before it saves
  or reads the vault blob (`userland/capsule_wallet_nonos/src/wallet/vault/vfs.rs`). It has no raw device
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
- **Networks.** `userland/capsule_wallet_nonos/src/wallet/chain.rs` holds Ethereum mainnet and Sepolia: the
  RPC host, the NOX and USDC contracts, staking and the shielded pool (both
  mainnet). A switch drops every reading and review from the other network,
  closes the shield store, and is held while a broadcast or shield job runs.
- **Local dev chain.** A development or lab image (the `dev-chain` feature,
  through `CAPSULE_DEV_CARGO_FEATURES`) adds a third network, chain 31337, the
  devnet of `nox/vyper/tools/devnet.py`. It holds one RPC name, which route
  link dials directly at the address the boot lane (`--dev-chain` of
  `nix run .#qemu`) forwards to the host node; screens name the network and
  never that address or port. A release has no such network
  (`userland/wallet_proofs/src/dev_chain_tests.rs`,
  `scripts/check_devnet_feature.py`, `nox/vyper/docs/operations.md`).
- **Reads.** One JSON-RPC batch per refresh (`userland/capsule_wallet_nonos/src/wallet/net/read_snapshot.rs`)
  over one TLS 1.3 connection, stepped a slice per tick (`src/wallet/net/step`).
  The wallet opens no socket of its own: in a release build each connection
  goes over Nym or Tor through route link (`userland/capsule_wallet_nonos/src/wallet/net/link.rs`).
- **Signing.** A payment or a staking transaction is prepared, reviewed on a
  fresh nonce, fee and gas estimate, and signed only by the Confirm of the review,
  through the keyring generic `OP_SIGN_TX` under the picked chain id
  (`src/wallet/act`, `src/wallet/send`). It is broadcast once and its receipt
  followed. No fee is signed at zero or above 1000 gwei.
- **Shield.** The shield keys and notes live in `capsule_shield`
  (`nonos.shield`), which runs shield_core. The wallet starts its jobs and
  polls their result (`src/wallet/shield`); the screens are
  `src/wallet/screen/shield`. The pool is on mainnet; on Sepolia the screens
  say the network has none, and only a development image has the older pool
  there. On the receive screen P copies the
  shielded pool address at tree depth 26: the recovery words go from the
  keyring to the shield (`OP_POOL_ADDRESS`), only a whole `nox1` address
  reaches the clipboard, and its fingerprint is shown to compare the pasted
  copy by (`userland/capsule_wallet_nonos/src/wallet/shield/pool_address.rs`).
- **The depth 26 pool.** On a network whose `Chain` names the pool
  (`pool` in `userland/capsule_wallet_nonos/src/wallet/chain_nets.rs`: its address and the block of its
  first deployment transaction) the Shield screen opens the pool account
  in the shield service from the recovery words (`OP_POOL_OPEN`), has it
  read the logs of the pool (`OP_POOL_SYNC`) and shows, asset by asset,
  what can be spent and what is pending, the block read to, the payments
  waiting, and whether a withdrawal can go through a bundler: only when
  the pool holds a stake at the EntryPoint (`userland/capsule_wallet_nonos/src/wallet/shield/pool_open.rs`,
  `pool_view.rs`, `pool_amount.rs`, `userland/capsule_wallet_nonos/src/wallet/screen/shield/pool_home.rs`).
  **Deposit** asks the service for the calls of a payment into a note
  (`OP_POOL_DEPOSIT`) and trusts none of the answer: the wallet works out
  the units and the base units from the amount typed (`pool_units.rs`),
  and signs only one call to the pool carrying exactly that amount in wei,
  or, for a token, an approval of exactly that amount to the pool and then
  the payment (`pool_check.rs`). Each call is reviewed on fresh readings
  like any payment, signed by Confirm, and the next is reviewed only once
  the receipt of the last says it held (`pool_flow.rs`,
  `userland/capsule_wallet_nonos/src/wallet/screen/shield/pool_form.rs`). **Send privately** and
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
  A payout its account refused stays in the pool under that account's name.
  After each reading of the pool the wallet has the service ask what is kept
  (`OP_POOL_OWED`), lists it on Notes with its amount, coin and account, and
  **Claim** has the call made (`OP_POOL_CLAIM`), which the wallet holds to the
  receiver and the asset byte for byte before its review (`pool_claim.rs`,
  `pool_check.rs`). A withdrawal is said to be paid only once the pool keeps
  nothing for its account; until then Activity says the payout was refused or
  not checked (`userland/capsule_wallet_nonos/src/wallet/screen/side/activity_payout.rs`).
  The pool takes no fee. Ethereum mainnet names the pool:
  `0xaFd32F7b0E40844257853473602F8Cb6570E21E2`, read from block 26,627,829,
  the block of its first deployment transaction.
- **Network route.** Every request opens a `Link` on
  `nonos_route_link::Route::for_wallet`, over Nym (`net.socks5`) or Tor
  (`net.anon`) with the host name unresolved, never Direct: a Direct choice
  goes over Nym, else Tor. When neither is up the wallet says it is waiting
  for Nym or Tor, and opens no socket of its own. The TLS 1.3 client pins the Google Trust
  Services R4 root and matches the host through `nonos_tls::cert_names_host`.
