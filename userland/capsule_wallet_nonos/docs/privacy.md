# capsule_wallet_nonos: privacy and the purchase consent

This page covers what the wallet keeps and where, and the purchase consent
with what it cannot stop.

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
dock, built only with `desktop-dock`, which no image turns on ([`userland/capsule_desktop_shell/src/protocol/errno.rs:17-24`](../../capsule_desktop_shell/src/protocol/errno.rs#L17-L24 "E_PERM")), marks the wallet for attention: bringing the wallet forward is the
person act, and the second starts from that.
