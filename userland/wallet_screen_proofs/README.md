# wallet_screen_proofs

The wallet drawn on the host through its own paint code. The `wallet` module of `capsule_wallet_nonos` is mounted whole ([`lib.rs:21`](src/lib.rs#L21 "wallet")); the kernel calls are answered by [its libc shim](libc_shim/README.md) and the `demo_screen_proofs` policy shim ([`Cargo.toml:33`](Cargo.toml#L33 "wallet_screen_proofs_libc")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`checks.nix:32`](../../tools/nix/checks.nix#L32 "wallet")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L17 "wallet") | the mounted wallet |
| [`tests/screens/views.rs`](tests/screens/views.rs#L17 "purchase") | the Etna screens of a purchase, drawn at three scales and checked |
| [`tests/screens/sides.rs`](tests/screens/sides.rs#L17 "two wallets") | the screens of the two wallets on the new frame, at 1280x720, 1920x1080, 3840x2160 and at the Large Text size |
| [`tests/screens/side_states.rs`](tests/screens/side_states.rs#L17 "states") | the states those screens are drawn from, each one wrong state included |
| [`tests/screens/side_keys.rs`](tests/screens/side_keys.rs#L17 "keyboard") | the presses each home draws, and the column driven by keys |
| [`tests/screens/send_states.rs`](tests/screens/send_states.rs#L17 "Send"), [`tests/screens/private_states.rs`](tests/screens/private_states.rs#L17 "Private Send") and [`tests/screens/send_keys.rs`](tests/screens/send_keys.rs#L17 "keyboard") | the Send of each side and its review: their states, and their presses in Tab order |
| [`tests/screens/receive_states.rs`](tests/screens/receive_states.rs#L17 "Receive") | Receive of each side: its states and its presses |
| [`tests/screens/settings_states.rs`](tests/screens/settings_states.rs#L17 "Settings") | Settings: its states and its presses |
| [`tests/screens/notes_states.rs`](tests/screens/notes_states.rs#L17 "Notes") | Notes of the Private side: its states and its presses |
| [`tests/screens/pool_forms.rs`](tests/screens/pool_forms.rs#L17 "deposit") | the pool's deposit and withdrawal forms: their states and presses |
| [`tests/screens/activity_states.rs`](tests/screens/activity_states.rs#L17 "Activity") | Activity as the ledger of sent transactions fills it |
| [`tests/screens/scroll_rules.rs`](tests/screens/scroll_rules.rs#L17 "largest") | the two largest Text sizes: scrolling by wheel, and four frames scrolled |
| [`tests/screens/backup_states.rs`](tests/screens/backup_states.rs#L17 "backup") | the encrypted backup: its states, presses and flow |
| [`tests/screens/hold_rules.rs`](tests/screens/hold_rules.rs#L17 "holding") | signing only by holding |
| [`tests/screens/side_rules.rs`](tests/screens/side_rules.rs#L17 "rules") | the rules under the new screens: read states, places, figures |
| [`tests/screens/purchase.rs`](tests/screens/purchase.rs#L17 "purchase") | a mainnet escrow purchase of 4 x 10^18 base units, built at each of its steps |
| [`tests/screens/golden.rs`](tests/screens/golden.rs#L17 "golden") | the comparison: at most one pixel in twenty thousand off by more than 8 in a channel |
| `tests/goldens/` | the frames: `wallet_*` at 1600x1000, 1920x1200 and 2560x1600, `side_*` at the four sizes above, `side_s*` at 1920x1080 with the two largest Text sizes |

The tolerance is ten times tighter than the one of `setup_screen_proofs`, because a changed word of the small wallet text moves only a few hundred pixels ([`golden.rs:20`](tests/screens/golden.rs#L20 "tolerance")).

## What it proves

| Property | Test |
|---|---|
| A purchase at its consent, its funding and its failure matches its goldens | [`userland/wallet_screen_proofs/tests/screens/views.rs:73`](tests/screens/views.rs#L73 "wallet_05_purchase_consent") |
| A delivered package, whole or with chunk 3 failing the meter, matches its goldens | [`userland/wallet_screen_proofs/tests/screens/views.rs:77`](tests/screens/views.rs#L77 "wallet_08_purchase_delivered") |
| The welcome, both homes, the Send of each side and its review, the proof under way, Receive and Settings of each side, Notes with an insert proved, the pool's deposit and withdrawal forms, Activity empty and filled, the encrypted backup at each step, with each wrong state (split between two nodes, no route, not enough ETH for the fee, words without the LONEWOLF tag, no pool address, a network switch refused, the shield refusing, a withdrawal of more than is held, a payment reverted and one dropped, a backup password too short, a backup holding other words), match their goldens at every size | [`userland/wallet_screen_proofs/tests/screens/sides.rs:193`](tests/screens/sides.rs#L193 "check_all") |
| Each home draws its presses in Tab order, and none sends while two nodes disagree | [`side_keys.rs:39`](tests/screens/side_keys.rs#L39 "home_presses") |
| The column switches side and opens places by keyboard alone, keeping the place where the other side has it | [`userland/wallet_screen_proofs/tests/screens/side_keys.rs:62`](tests/screens/side_keys.rs#L62 "column_keys") |
| The send forms and reviews draw their presses in Tab order; nothing proves, reviews or signs while stopped, and the pool's Confirm is held back until focus has been held | [`send_keys.rs:28`](tests/screens/send_keys.rs#L28 "send_presses"), [`send_keys.rs:59`](tests/screens/send_keys.rs#L59 "private_presses") |
| Receive copies only the address of the side on show, and offers a fresh account only once the open one has sent | [`userland/wallet_screen_proofs/tests/screens/receive_states.rs:76`](tests/screens/receive_states.rs#L76 "receive_presses") |
| Settings offers the key's rows only once an account is open, after the network chips | [`userland/wallet_screen_proofs/tests/screens/settings_states.rs:72`](tests/screens/settings_states.rs#L72 "settings_presses") |
| Notes offers Insert only while something waits and nothing while a proof runs; switching to Ethereum from it lands on Home | [`userland/wallet_screen_proofs/tests/screens/notes_states.rs:67`](tests/screens/notes_states.rs#L67 "notes_presses") |
| A deposit takes no receiver; a withdrawal's comes first and may be left empty for this account | [`userland/wallet_screen_proofs/tests/screens/pool_forms.rs:96`](tests/screens/pool_forms.rs#L96 "form_presses") |
| At the two largest Text sizes the main area scrolls by wheel to its end and no further, a control takes presses only in sight and none reaches into the row of buttons, the column stays, and nothing scrolls at the usual size | [`userland/wallet_screen_proofs/tests/screens/scroll_rules.rs:110`](tests/screens/scroll_rules.rs#L110 "scroll_all") |
| The backup is named only once the file read back opens to the wallet's words, and every end of a save wipes the passwords | [`userland/wallet_screen_proofs/tests/screens/backup_states.rs:153`](tests/screens/backup_states.rs#L153 "backup_flow") |
| The backup form saves only once both passwords are typed, refuses a short one before the keyring is asked, and Esc or the lock wipes them | [`userland/wallet_screen_proofs/tests/screens/backup_states.rs:179`](tests/screens/backup_states.rs#L179 "backup_presses") |
| A hold signs only after its time over the same transaction with focus kept; letting go, focus lost or any changed field signs nothing | [`userland/wallet_screen_proofs/tests/screens/hold_rules.rs:44`](tests/screens/hold_rules.rs#L44 "a_hold_signs_only_once_held_long_enough"), [`userland/wallet_screen_proofs/tests/screens/hold_rules.rs:58`](tests/screens/hold_rules.rs#L58 "letting_go_losing_focus_or_a_change_signs_nothing") |

The Etna screens are drawn at 5, 6 and 8 quarters, the scales the shell picks for a 1080p, 1440p and 2160p panel, at the 1280x800 window the manifest asks for ([`views.rs:34`](tests/screens/views.rs#L34 "SCALES")). The new frame's screens are drawn at 4, 6 and 12 quarters of a 1280x720 window, and at 6 with the Large Text size ([`userland/wallet_screen_proofs/tests/screens/sides.rs:197`](tests/screens/sides.rs#L197 "[4, 6, 12]")). All frames are one test, because the scale is one setting for the process ([`views.rs:66`](tests/screens/views.rs#L66 "One test")).

## Run it

```sh
cargo test --manifest-path userland/wallet_screen_proofs/Cargo.toml
```

Run on 2026-12-23 on x86_64 Linux: 6 passed, 0 failed, in 32.0 s. `WALLET_GOLDEN=update` refreshes the frames ([`golden.rs:29`](tests/screens/golden.rs#L29 "WALLET_GOLDEN")).

## Limits

- The frames prove layout and rendering of fixed states only. No chain, market or escrow is reached; the purchase is built in the test ([`purchase.rs:29`](tests/screens/purchase.rs#L29 "buy")).
- Hashing answers -1 from the shim; a frame never asks it.
- The goldens hold on x86_64 only. The `dev-chain` feature only names the cfg of the capsule ([`userland/wallet_screen_proofs/Cargo.toml:74`](Cargo.toml#L74 "dev-chain")).
