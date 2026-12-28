# Wallet

Keep an Ethereum account on NONOS: create it or restore it from recovery words, hold ETH, NOX and USDC, send, stake NOX and pay privately, with the private key kept by the keyring, not by the wallet window.

## Parts

- [Keys, signing, the TPM and network use](wallet-keys.md)

## Read this first: recovery words

- The recovery words are the account. Whoever has them can take everything it holds, on every network, and nothing can undo that.
- NONOS shows the words of a new wallet on one screen, `Write these words on paper`, all of them at once at every Text size. The screen has no back button. `I wrote them down` asks you to read them back, and `All are on paper` wipes them; after that they are never shown again. The wallet shows no address before that, so nothing can be paid to words nobody wrote down.
- If the window or the machine stops before then, the next start says `This wallet is not finished.` `Finish` shows the words again. `Remove it`, pressed twice, takes the keys and words off this computer. Only a wallet that never showed an address is offered for removal.
- Write them on paper, in order. Never type them into a website, and never take a picture of them.
- The copy NONOS keeps is sealed to this machine, its firmware and its kernel. After a firmware or kernel update, or on another machine, the sealed copy does not open. A live boot keeps nothing past power off, and a failed seal keeps nothing past reboot. In each case only the words bring the account back. If you lose the words then, the account is gone. NONOS cannot recover it.
- A wallet imported from a private key has no words. Keep the key itself written down, offline, before you import it.

## An encrypted backup of the words

`Settings` offers `Save an encrypted backup of the words` on a wallet that has words. The file holds the recovery words and nothing else, encrypted under a password typed twice, at least 12 characters; the screen says so, and says that nobody can recover the password. Anyone with the file and the password has the wallet, so the password is written down apart from the file.

- The keyring makes the file: Argon2id at 64 MiB with 16 passes, under a salt drawn fresh for each save, so each file has a key of its own, then ChaCha20-Poly1305 over the words with the whole header authenticated. The screen counts the seconds and the wallet answers meanwhile.
- The wallet writes the file beside the last backup, keeps it on disk and reads it back, has the keyring open what it read once, and only then names it `/data/wallet-backup.nbak`. `Saved` is said after that, never before; the power going off at any step leaves the last backup or the new one.
- A wrong password and a file changed after it was saved are one refusal: `The password is wrong, or the file is damaged. Nothing can tell which.` A file that is cut, of a newer version or not a backup is said as such, before a password is asked for.
- The passwords are wiped when the file is saved or the save stops, when the form is left, and at the lock. A file being made goes on when you go to another screen; the lock stops it and nothing is saved.
- Right after a save, `Check it now` asks for the password again, reads the file from the disk as it lies there and opens it. `This backup opens` is said only when it holds this wallet's words.
- The password may hold ASCII characters, accented letters and the euro sign. A letter typed as one key on one keyboard layout and as an accent and a letter on another is the same password.
- The file can be opened without NONOS. [Its format](../../userland/nonos_backup/README.md) is written down byte by byte, with a short program and test vectors.

### Restore from a backup file

`Restore from a backup file`, on the first screen and in `Settings`, lists the files ending in `.nbak` under `/data`, the wallet's own backup first. Copy a file there with Files to restore it from another computer.

- The keyring opens the file. The wallet then shows the first address of the wallet in it and the day it was saved, and stores nothing until you press `Restore it`. The words are never shown and never reach the wallet window.
- A wrong password can be tried again at once, as often as you like: each try costs the full key derivation, and nothing locks you out.
- A wallet that is open is never replaced from a file. If the file holds that same wallet, the screen says so and stores nothing twice.
- If this computer stores a wallet that this boot could not open, that one stays as it is, and the restored wallet works until the computer is turned off.
- The restored wallet then looks for its further accounts, as after typed words. If the power goes off during a restore, the next start finds no wallet or the whole one, and the file is untouched.

## Create, restore or import

The first screen offers four buttons:

| Button | What happens |
|---|---|
| `Create a wallet` | The keyring draws 256 bits of randomness from the machine mixed hardware sources at a time and makes 24-word BIP39 phrases until one carries the tag of LONEWOLF, the terminal wallet of the shielded pool, so its restore takes these words too. The tag fixes 12 bits, so the phrase kept carries 244 bits of randomness. While the keyring looks, the screen counts the seconds and `Stop` pauses it. If the keyring does not answer, `Create a wallet` goes on with the same request: one request makes one wallet. A wallet made earlier with 12 words opens unchanged; LONEWOLF does not take those words. |
| `Restore from words` | Type 12, 15, 18, 21 or 24 words in order, separated by spaces. They show as dots unless you choose `Show the words`. The BIP39 checksum is checked before anything is derived, so a mistyped phrase is refused and never opens a wrong account. |
| `Restore from a backup file` | Pick an encrypted backup and type its password, as said above. |
| `Import a private key` | Type the key as 64 hex digits, `0x` optional. Each digit shows as a dot, and the key goes straight to the keyring. |

The words derive the account at `m/44'/60'/0'/0/0`, the standard Ethereum path, with an empty BIP39 passphrase. Another wallet that uses this path and no passphrase derives the same account from the same words. A phrase that you used elsewhere with a BIP39 passphrase gives a different account here, because NONOS has no passphrase field.

`Add account` opens further accounts of the same phrase, each on its own hardened branch, `m/44'/60'/1'/0/0` and on, up to index 127: eight accounts at a time. Accounts added before this release stay on `m/44'/60'/0'/0/1` to `m/44'/60'/0'/0/7`, and the account list remembers which path each one uses. After a restore the wallet looks for further accounts by itself, and `Look for accounts` on the Accounts screen does the same at any time. It looks on the network picked now, on the accounts' own branches first and then on the older path, ten addresses to one read with a pause between reads, and leaves a path after 20 unused addresses in a row ([`userland/capsule_wallet_nonos/src/wallet/accounts/scan.rs:71`](../../userland/capsule_wallet_nonos/src/wallet/accounts/scan.rs#L71 "next")). An address counts as used when it sent a transaction or holds ETH, NOX or USDC ([`userland/capsule_wallet_nonos/src/wallet/accounts/scan_read.rs:59`](../../userland/capsule_wallet_nonos/src/wallet/accounts/scan_read.rs#L59 "answer")); one that is empty now and never sent anything is not found. Used accounts join the list as they are found. `Stop looking` pauses, `Go on looking` goes on from there while the wallet stays open, and `Look further` looks past 20 more on each path. A read that does not come is said as accounts that could not be checked, never as accounts that were not used. Used accounts past the eighth are named with their address and path. The node that is asked sees these addresses asked about together. Each account in the list says whether its public key is known: `Public key not shown by this wallet`, which says nothing of the time before a restore, since a message signed elsewhere leaves no trace on the chain, `Public key is now public` once it has signed anything (a transaction, a message or a permit), or `Unknown` when its history could not be read. An address is 160 bits and its signature is secp256k1.

The `Settings` place of either side picks the network (`Ethereum mainnet` or `Sepolia`), lists the open account, whether its key is `sealed to this machine` or `in memory, gone at reboot`, what requests go over, the RPC host and the last block read on each network, and offers `Show the private key`, `Restore from recovery words`, `Restore from a backup file`, `Import a private key`, `Lock the screen`, `Remove this wallet`, and, on a network where their contracts are deployed, the meter and publishing a listing. No public network has them yet, so a released system shows neither row.

`Remove this wallet from this computer`, in Settings, takes a finished wallet off this computer. The money stays on the chain, and the recovery words are then the only way back to it. The screen refuses while something is unsettled and says what: a payment that is not settled, an open order or a dispute, a meter that may still spend, notes in the private pool that are not spent, or a payout the pool keeps for one of its accounts. Then it asks for the recovery words, for the password of the backup file, or for the private key of a wallet that was imported as one. It names what nobody can bring back (the list of payments, and accounts that were never used), what stays (a backup file in `/data`), and what could not be checked; anything not checked needs a second hold. `Hold to remove the wallet` then wipes the stored key first, so no restart can bring the wallet back, and after it the words, the history, an unfinished backup, the list of accounts and the keys in the keyring. If the disk does not take that first step, nothing is removed and the screen says so. The private pool is looked at for the open account on the network picked, not for the others.

## Networks and assets

One address serves two networks. You switch between them in the wallet; every signature carries the chosen chain id, so a transaction reviewed on one network cannot be replayed on the other.

| | Ethereum mainnet | Sepolia |
|---|---|---|
| Chain id | 1 | 11155111 |
| ETH | yes | yes |
| NOX | `0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca` | `0x3e5249a65ca513d5e11260222e0d26f46b465d36`, not offered: the wallet holds no pinned code of it, so `Send` refuses NOX when it is picked, before `Review` |
| USDC | `0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48` | `0x1c7d4b196cb0c7b01d743fbc6116a902379c7238` |
| NOX staking | `0xa94d6009790ba13597a1e1b7cf4e1531ea513613` | no |
| Shielded pool, tree depth 26 | `0xaFd32F7b0E40844257853473602F8Cb6570E21E2`, read from block 26,627,829: `Notes` on the Private side shows what the account holds there, asset by asset, as notes, what can be spent and what waits to be inserted, and offers `Insert waiting`, `Deposit`, `Withdraw` and `Read again`; `Send` there pays privately. An insert takes the oldest payments waiting of every wallet, four at most, and says which of this account's went in and which still wait. A payment, withdrawal or insert that reverts because another transfer reached the pool first says that nothing moved, and `Prove again` reads the pool and proves the same in one press | no: `Notes` and `Send` there say `This network has no private pool.` |
| RPC hosts, tried in order | `ethereum-rpc.publicnode.com`, `mainnet.gateway.tenderly.co`, `rpc.mevblocker.io` | `ethereum-sepolia-rpc.publicnode.com`, `sepolia.gateway.tenderly.co`, `rpc.sepolia.ethpandaops.io` |

The hosts and contracts are fixed in the code; the wallet has no field to add a network, a token or an RPC host.

Sepolia is the Ethereum test network, and the wallet says so: nothing on it has value. The private pool is on mainnet alone: the Private side's `Notes` and `Send` use the depth 26 pool of the table, and its keys and notes are kept by a separate capsule, `capsule_shield`. `Receive` follows the side on show. On the Ethereum side it shows the open `0x` account as a QR code and as text, and says "Anyone can see what this address holds and every payment it makes." Once that account has sent a payment, it offers `Use a fresh account`, which adds the next account of the words and opens it, so new payments are kept apart from the account that paid in public. On the Private side, on a network with the depth 26 pool, it shows the pool account's `nox1` address, the one LONEWOLF opens from the same words, with its check code: "Nobody can see that you were paid here, or what you hold. The payer's account can be seen using the pool, and how much, if it paid by a deposit." Enter copies, as `Copy address` does. `Copy address` puts the address shown on the clipboard every app shares, where any running program can read it until the clipboard clears, ten minutes after the last copy or paste. The wallet copies only a whole address, `0x` and 40 hex digits or a whole `nox1` private address, and refuses anything else with `only an address is ever copied`, so it never copies a key or the recovery words. See [Copy and paste](desktop-copy-and-paste.md).

## Send

The wallet has two sides, chosen at the top of its left column: `Private`, the pool account of the words, and `Ethereum`, the `0x` accounts. On the Ethereum side:

1. Press `Send`. The form says first that a `0x` address is paid in public.
2. Fill in the form and press `Review payment`. `Ctrl+V` pastes the recipient, and takes only one whole address, `0x` and 40 hex digits; anything else leaves the field as it was. Under the amount the form says what the account holds and whether one node or two agreeing nodes gave that figure.
3. The review shows the amount, then first the route and the network it leaves over, the account it comes from, `Network fee, likely`, `Network fee, at most`, the gas limit and the nonce, from a fresh nonce, fee and gas estimate, and for a token the token contract. `Amount`, `Receiver` and `Most it can cost`, the fee in it, stand over the buttons at every Text size while the rest scrolls. In a window too low for that they come first in the text instead, and the button works once each has been on the screen. It says `Nothing is signed yet` until the sign button is held.
4. Hold `Hold to sign and send`, or hold Enter, for a second and a half: it signs and broadcasts once. Letting go, the window losing focus, or any change to what would be signed, a field or a fee read again, ends the hold with nothing signed. `Go back` returns to the form. While there is no route or two nodes disagree, the button is off and the review says why.

`Activity`, on either side, lists what the open account sent and received, newest first. A row of a transaction this wallet sent has what it did with the exact amount and coin as it was signed, who it paid, what became of it (`Sending`, `Sent, not in a block yet`, `In block`, `Confirmed`, `Reverted: only the fee was spent`, `Replaced by another with its nonce`, `Dropped: nothing was paid`, `Not sent: nothing was paid`, `Not known yet`, and for a withdrawal `Settled, a payout refused` or `Settled, the payout not checked`), the most its network fee can come to, its whole transaction id and how long ago it left. On the Private side the list also has what that side's own account sent, private payments, withdrawals, inserts and claims, each with that account named; the Ethereum side lists none of them. What arrived in the pool for the account says `Read from the pool`, its block, and whether it was paid in public or by a private payment, whose payer nobody can name. ETH that others send you shows in the balance, not there.

The row is written to the disk as `Sending`, under the transaction's own id, before anything leaves the machine ([`userland/capsule_wallet_nonos/src/wallet/act/broadcast.rs:57`](../../userland/capsule_wallet_nonos/src/wallet/act/broadcast.rs#L57 "noted")), so a power cut at any later moment loses no payment: the next start shows it as `Not known yet`, keeps its nonce, and asks the chain by that id. If the disk does not take the row, nothing is sent and the screen says so; signing the same payment again sends it without one, and its review says first that it will not be in Activity. With "keep nothing" chosen no row is written.

An order's dispute or refund is signed by the once-only address drawn for that order. Its row is written the same way, names that address, and is asked about by itself; the account's own nonce and balance do not count it ([`userland/capsule_wallet_nonos/src/wallet/order/escrow_sign.rs:66`](../../userland/capsule_wallet_nonos/src/wallet/order/escrow_sign.rs#L66 "taken")).

`Read token payments` asks one node, on the wallet's own route, for the NOX and USDC transfers of the open account ([`userland/capsule_wallet_nonos/src/wallet/history/chain.rs:98`](../../userland/capsule_wallet_nonos/src/wallet/history/chain.rs#L98 "request")): first up to the newest settled block, then back, some four and a half months at a press, until `Stop reading`. `Read more payments` goes on from there. After a restore this brings back token payments of either side, each marked `Read from the chain` with its block, so what one node lists is never taken for what this wallet sent itself. The chain has no list of ETH received by an account, nor of the ETH it sent before the restore, so those rows do not come back, and the screen says so. Transfers of nothing, which anyone can make in another's name, are left out.

The list is kept across restarts on a boot that keeps data, in one sealed file only this wallet opens ([`userland/capsule_wallet_nonos/src/wallet/history/file.rs:40`](../../userland/capsule_wallet_nonos/src/wallet/history/file.rs#L40 "FILE_LEN")). The file has the same length however many payments it holds. It carries a number that goes up with each change, kept in the account file as well: an older copy put back in its place, or a missing file, is said on the screen and not shown as the list ([`userland/capsule_wallet_nonos/src/wallet/history/book.rs:60`](../../userland/capsule_wallet_nonos/src/wallet/history/book.rs#L60 "take")). A whole disk put back as it was on an earlier day cannot be told from that day. The newest 96 transactions sent and 96 rows received are kept; the screen says how many older ones went. On a boot that keeps nothing, no history is written.

`Forget the history` asks once more, then removes every row, here and on the disk, where the store writes zeros over the old bytes; what a drive keeps of worn-out cells is beyond it. A payment still on its way stays until it settles, since the next one's nonce hangs on it.

The result reads `Sent. Waiting for the network to put it in a block.`, then `Confirmed: the payment is in a block, and twelve blocks hold it.` A transfer that reverts says `In a block, and the transfer reverted. Only the fee was spent.`

The wallet refuses to sign when the node gives no fee, a fee of zero, or a fee above 1000 gwei. A plain transfer to an account is signed at 21,000 gas; a contract call gets the estimate of the node plus 20 percent.

On the Private side, on Ethereum mainnet, `Send` pays a `nox1` address from the depth 26 pool:

1. Type or paste the `nox1` address and the amount, and choose the coin. The form says how much one private payment can move, as the pool was read, what anyone can see (the Private side's own `0x` account sent a pool transfer and paid its fee, and every private payment from it can be linked to the others), and what stays hidden: who was paid, and how much. Under the receiver it shows the check code of the address, five groups of four letters. The receiver sees the same code on `Receive`: read it to each other over another channel before you pay. It is the start of a SHA-256 over the whole address, 100 bits, so an address made to look like another cannot share its code; its first ten letters are the fingerprint LONEWOLF shows.
2. Both forms say what the network fee can come to, near enough, from the fee price as last read. When that is more than a tenth of the ETH you send, both the form and the review say so in amber, such as `The network fee can be 4 times what you send.` The review has the exact figure. For NOX and USDC the fee is shown but not compared, as the wallet reads no prices.
3. `Prove payment` makes the proof on this computer; the form shows how far it has come, and nothing is signed or sent while it runs.
4. The review of the call shows the amount, the route and the network, the account that sends and pays the fee, the most the fee can come to, the pool contract and the gas limit. The amount, the receiver with its check code and the most it can cost stand over the buttons, as on the Ethereum side. `Anyone can see` and `Stays hidden` say what an onlooker learns: for a private payment, that the Private side's own `0x` account, `m/44'/60'/0'/0/1` of the words, used the pool and when, and not who is paid, how much, or which account the Ethereum side shows. The review of a public payment has the same two rows. It signs only while `Hold to sign and send` is held, as on the Ethereum side. `Cancel` drops the proved call.

`Deposit` and `Withdraw`, from `Notes` or `Make private` on the Private home, use the same form. A deposit takes no receiver and says what the account holds in public; the form says the deposit itself is public. A withdrawal pays a `0x` account, the one the Ethereum side shows when the field is left empty, and the form says to withdraw to a fresh account, never to the one that deposited. Each says what anyone can see of it and what stays hidden, and leads to the same review and the same hold.

The two sides send from two `0x` accounts of the same words. A deposit leaves from the account the Ethereum side shows, since the pool takes a deposit from the account that sends it. A private payment, a withdrawal and an insert leave from the Private side's own account, `m/44'/60'/0'/0/1`, which signs with its own key, takes its own nonces and pays the fee from its own ETH. The wallet opens it from the words the first time it is needed and never lists it among the Ethereum side's accounts; restored in an ordinary Ethereum wallet, it is the second address of the words. `Receive` on the Private side shows its address under the `nox1` address, to send it ETH for the fees: ETH sent to it from the account the Ethereum side shows ties the two together in public. When it holds too little for a fee, the review says so and nothing is signed.

The pool pays an account with a small, fixed amount of gas, and an account that is a contract can refuse it. The pool then keeps the money in that account's name. After each reading the wallet asks the pool, at two hosts, what it keeps for this wallet's accounts and for every account it withdrew to, and `Notes` lists it with the amount, the coin and the account. `Claim` sends it: anyone may send a claim, and the money goes only to the account named. It is reviewed and held like any payment, and the Private side's own `0x` account sends it and pays the network fee. Until the pool was asked, `Activity` says of a settled withdrawal that its payout was not checked, and it says so when a payout was refused.

The reviews of staking, of a publisher and of a purchase have the same layout: the amount, the receiver and the most it can cost stand by the button that signs. They are signed the same way, by holding the button or Enter for a second and a half, and so is an attest. Every other press that moves money, signs or shows the private key is held too: a budget, a top-up, a dispute, a refund, taking a payment back ([`userland/capsule_wallet_nonos/src/wallet/event/hold_sign.rs:61`](../../userland/capsule_wallet_nonos/src/wallet/event/hold_sign.rs#L61 "begin")). A hold starts only once the window has had focus for a second over the screen it is on.

At the larger Text sizes a screen can be taller than the window. The main area then scrolls by the wheel, the arrow keys and Page Up and Page Down, under a left column and a row of buttons that stay where they are; a control scrolled out of sight takes no press until it is back. At the largest sizes the two sides of the switch sit one over the other, and the places close up. The route, the network and the last block read stay at the foot of the column at every size.

## What the wallet does not do

- No swap: the wallet has no screen, code or right for one.
- No other chains, no other tokens, no custom RPC host.
- No BIP39 passphrase.
- The wallet asks for no passphrase of its own: `Lock the screen` hides balances, the address and every action, and `Open the wallet` brings them back without asking for one.
- If the keyring restarts, the wallet locks and says so, and `Open the wallet` opens the stored one again, back to the account that was open. A wallet that was in memory only is gone from the computer then, and the window says to restore it from its words or its backup file. A removal or a restore under way does not go on by itself: the window says what was not done.
- No hardware wallet and no secure element.
- No private pool on Sepolia.
- No recovery of an account whose words and key are both lost.

The app list of setup has a `Wallet` switch. When it is turned off, the wallet does not start, and Safe Mode and Recovery boots do not start it either.

## Where this comes from

The code behind each section, at the commit in the footer.

- Create, restore or import
  - The four buttons: `ways` in [`userland/capsule_wallet_nonos/src/wallet/screen/side/welcome.rs:43-47`](../../userland/capsule_wallet_nonos/src/wallet/screen/side/welcome.rs#L43-L47 "ways").
  - 24 words carrying the LONEWOLF tag: `lonewolf_tagged` in [`userland/nonos_hd/src/bip39/tag.rs:30`](../../userland/nonos_hd/src/bip39/tag.rs#L30 "lonewolf_tagged"), and `WORDS` in [`userland/capsule_keyring/src/server/new_words.rs:27`](../../userland/capsule_keyring/src/server/new_words.rs#L27 "WORDS").
  - The checksum checked before anything is derived: `wallet_recover` in [`userland/capsule_keyring/src/server/handlers/wallet_recover.rs:32-66`](../../userland/capsule_keyring/src/server/handlers/wallet_recover.rs#L32-L66 "wallet_recover").
  - The path `m/44'/60'/0'/0/0` and the empty passphrase: `account_key_at` in [`userland/capsule_keyring/src/server/hd.rs:46-60`](../../userland/capsule_keyring/src/server/hd.rs#L46-L60 "account_key_at").
  - The last account index, 127: `MAX_ACCOUNT_INDEX` in [`userland/capsule_keyring/src/server/words_own.rs:26`](../../userland/capsule_keyring/src/server/words_own.rs#L26 "MAX_ACCOUNT_INDEX").
  - The wallet `Settings` rows: `ROWS` in [`userland/capsule_wallet_nonos/src/wallet/screen/settings/words.rs:24`](../../userland/capsule_wallet_nonos/src/wallet/screen/settings/words.rs#L24 "ROWS").
- An encrypted backup of the words
  - The file, its cost and its bounds: [`userland/nonos_backup/README.md`](../../userland/nonos_backup/README.md).
  - Saved only once read back and opened: `answered` in [`userland/capsule_wallet_nonos/src/wallet/backup/flow.rs:152`](../../userland/capsule_wallet_nonos/src/wallet/backup/flow.rs#L152 "answered").
- Networks and assets
  - Chain ids, contracts and RPC hosts: `MAINNET` and `SEPOLIA` in [`userland/capsule_wallet_nonos/src/wallet/chain.rs:46-70`](../../userland/capsule_wallet_nonos/src/wallet/chain.rs#L46-L70 "SEPOLIA").
  - The words of the `Receive` screen: `PUBLIC` and `PRIVATE` in [`userland/capsule_wallet_nonos/src/wallet/screen/side/receive.rs:41-43`](../../userland/capsule_wallet_nonos/src/wallet/screen/side/receive.rs#L41-L43 "PRIVATE"), and the fresh account offered once the account has sent: `fresh_offered` in [`userland/capsule_wallet_nonos/src/wallet/screen/side/receive.rs:50`](../../userland/capsule_wallet_nonos/src/wallet/screen/side/receive.rs#L50 "fresh_offered").
  - Only an address is copied: `copy_address` in `userland/capsule_wallet_nonos/src/wallet/copy/mod.rs`, by `copyable` in `copy/rule.rs`; `wallet_proofs` checks that no other wallet, keyring or shield code writes the clipboard.
- Send
  - A deposit from the open account, every other call of the pool from the Private side's own: `for_pool` in [`userland/capsule_wallet_nonos/src/wallet/send/sender.rs:53`](../../userland/capsule_wallet_nonos/src/wallet/send/sender.rs#L53 "for_pool"), on the path `SETTLE_INDEX` in [`userland/capsule_wallet_nonos/src/wallet/send/sender.rs:26`](../../userland/capsule_wallet_nonos/src/wallet/send/sender.rs#L26 "SETTLE_INDEX"), signed by its own key: `signer` in [`userland/capsule_wallet_nonos/src/wallet/send/sender.rs:68`](../../userland/capsule_wallet_nonos/src/wallet/send/sender.rs#L68 "signer"); never listed by the scan: `is_settle_path` in [`userland/capsule_wallet_nonos/src/wallet/accounts/scan_run.rs:29`](../../userland/capsule_wallet_nonos/src/wallet/accounts/scan_run.rs#L29 "is_settle_path").
  - The 1000 gwei fee ceiling: `FEE_CEILING_WEI` in [`userland/capsule_wallet_nonos/src/wallet/send/gas.rs:34`](../../userland/capsule_wallet_nonos/src/wallet/send/gas.rs#L34 "FEE_CEILING_WEI").
- Where keys live and how signing works
  - The shown key wiped when hidden: `toggle_export` in [`userland/capsule_wallet_nonos/src/wallet/event/custody/export_key.rs:30`](../../userland/capsule_wallet_nonos/src/wallet/event/custody/export_key.rs#L30 "toggle_export").
  - 128 keys, 16 for one program: `MAX_KEYS` and `MAX_KEYS_PER_OWNER` in [`userland/capsule_keyring/src/store/types/constants.rs:21`](../../userland/capsule_keyring/src/store/types/constants.rs#L21 "MAX_KEYS_PER_OWNER").
- What NONOS keeps, and the TPM
  - The five files under `/data`: `VAULT_PATH` and the paths beside it in [`userland/capsule_wallet_nonos/src/wallet/vault/path.rs:23-42`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L23-L42 "VAULT_PATH").
  - PCRs 0, 4, 7 and 9: `BOUND_PCRS` in [`src/security/tpm/machine_key/pcrs.rs:24`](../../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS").
  - The status lines when nothing can be kept: `kept_status` in [`userland/capsule_wallet_nonos/src/wallet/event/locking/kept_status.rs:23-42`](../../userland/capsule_wallet_nonos/src/wallet/event/locking/kept_status.rs#L23-L42 "kept_status").
- Network use
  - Nym or Tor for the wallet, never direct: `for_wallet` in [`userland/nonos_route_link/src/chosen.rs:41-43`](../../userland/nonos_route_link/src/chosen.rs#L41-L43 "for_wallet").
  - No shield connection under a Direct default: `anonymous_route` in [`userland/shield_core/src/net/tor/route.rs:24-28`](../../userland/shield_core/src/net/tor/route.rs#L24-L28 "anonymous_route").
- What the wallet does not do
  - No swap: the Ethereum home's actions, with none among them, in [`userland/capsule_wallet_nonos/src/wallet/screen/side/home_public.rs:63-67`](../../userland/capsule_wallet_nonos/src/wallet/screen/side/home_public.rs#L63-L67 "Stake NOX").
  - The `Wallet` switch, and no wallet on Safe Mode or Recovery boots: `BootProfile` in [`src/userspace/init/app_choice/profile.rs:41-42`](../../src/userspace/init/app_choice/profile.rs#L41-L42 "BootProfile").
  - Host tests that passed on 2026-12-21: `wallet_proofs` (612 tests), `nonos_secp256k1` (12), `shield_wire_proofs` (12) and `tpm_key_proofs` (56).

## See also

- [Privacy networks](privacy-network.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
- [Measured boot and the TPM](../security/measured-boot-and-tpm.md)
- [Update](../install/update.md)
- [Settings](settings.md)
