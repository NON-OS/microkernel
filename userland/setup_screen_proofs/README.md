# setup_screen_proofs

The first-boot setup wizard drawn on the host through its own render code. Every module of `capsule_setup_wizard` but its entry point is mounted at the crate root, where its files name each other ([`lib.rs:17`](src/lib.rs#L17 "setup")); the kernel calls are answered by [its libc shim](libc_shim/README.md), the `demo_screen_proofs` policy shim and [its brand shim](brand_shim/README.md) ([`Cargo.toml:18`](Cargo.toml#L18 "setup_screen_proofs_libc")). It holds every step to a golden frame and pins what the review screen does with the consent to run what the machine installs. No other crate depends on it; the flake runs it as `proofs-setup_screen_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L21 "frames") | the mounted wizard |
| [`tests/screens/steps.rs`](tests/screens/steps.rs#L56 "every_step_draws_and_keeps_its_golden") | every step and the masked lock entry drawn at the reference resolutions |
| [`tests/screens/qwen.rs`](tests/screens/qwen.rs#L32 "qwen_lists_the_tiers_that_fit") | the Qwen step with its tier rows, on an install |
| [`tests/screens/review.rs`](tests/screens/review.rs#L31 "review_names_what_was_not_saved") | the review screen with refused answers, and for an install |
| [`tests/screens/cases.rs`](tests/screens/cases.rs#L37 "CASES") | the fullest states of each step, for the tests over every screen |
| [`tests/screens/filled.rs`](tests/screens/filled.rs) | what those states have typed, heard and answered |
| [`tests/screens/picture.rs`](tests/screens/picture.rs#L17 "picture") | the picture behind the screens, and frames written as PNG on request |
| [`tests/screens/golden.rs`](tests/screens/golden.rs#L17 "golden") | the comparison: at most one pixel in two thousand off by more than 8 in a channel |
| [`tests/screens/png.rs`](tests/screens/png.rs#L17 "PNG"), [`state.rs`](tests/screens/state.rs#L17 "deterministic") | PNG read and write, and a deterministic setup state with no live service calls |
| [`tests/consent.rs`](tests/consent.rs#L16 "consent") | the review screen and the consent token |

## What it proves

| Property | Test |
|---|---|
| Every setup step draws and matches its golden | [`steps.rs:56`](tests/screens/steps.rs#L56 "every_step_draws_and_keeps_its_golden") |
| The review screen names the answers the settings service refused and the passphrase the keyring refused, and on an install says Enter opens the installer; each state keeps its golden | [`review.rs:31`](tests/screens/review.rs#L31 "review_names_what_was_not_saved"), [`:45`](tests/screens/review.rs#L45 "review_of_an_install_says_the_installer_opens") |
| On an install, the Qwen step lists a row for each tier a 2 GiB machine fits, and keeps its golden | [`qwen.rs:32`](tests/screens/qwen.rs#L32 "qwen_lists_the_tiers_that_fit") |
| Two passphrases of equal length paint identically, so the masked entry leaks nothing but length | [`steps.rs:69`](tests/screens/steps.rs#L69 "equal_length_passphrases_paint_identically") |
| Every letter over the picture has a contrast of 4.5:1 or more at 1280 by 720, 1920 by 1080 and 3840 by 2160, and over the lightest wallpaper of the set at 1920 by 1080 | [`contrast.rs:51`](tests/screens/contrast.rs#L51 "every_letter_stands_out_from_the_picture") |
| No screen draws past its column or into the key line, on any display of `setup_layout_proofs` | [`bounds.rs:39`](tests/screens/bounds.rs#L39 "every_screen_stays_in_its_column_and_above_the_keys") |
| Type is as large as the canvas allows, and the longest text of a cell ends before the next one | [`type_fit.rs:69`](tests/screens/type_fit.rs#L69 "text_is_as_large_as_the_canvas_allows") |
| The selected row holds all of its own text, and a long list keeps it in view | [`bar.rs:55`](tests/screens/bar.rs#L55 "the_bar_holds_its_text_and_only_its_text") |
| Every wallpaper label has a wallpaper that matches its pin, and its preview is the whole of that wallpaper | [`previews.rs:36`](tests/screens/previews.rs#L36 "every_label_has_a_wallpaper_that_shows"), [`previews.rs:78`](tests/screens/previews.rs#L78 "the_small_picture_is_the_whole_wallpaper") |
| The preview is of the highlighted wallpaper, read before any other; one that cannot be read leaves a plain box that says so | [`previews.rs:111`](tests/screens/previews.rs#L111 "the_highlighted_wallpaper_is_read_first"), [`previews.rs:100`](tests/screens/previews.rs#L100 "a_wallpaper_that_cannot_be_read_leaves_a_plain_box") |
| A refused key or finish is not brought up again once left; the answer to a join names its network, and one is said to be remembered only when it is or can be | [`stale.rs:36`](tests/screens/stale.rs#L36 "a_refused_key_is_not_brought_up_again"), [`stale.rs:77`](tests/screens/stale.rs#L77 "the_answer_to_a_join_names_its_network"), [`stale.rs:92`](tests/screens/stale.rs#L92 "only_a_network_that_can_be_kept_is_said_to_be") |
| One screen on its picture matches its golden, kept at half size, at 1280 by 720, 1920 by 1080 and 3840 by 2160 | [`picture.rs:92`](tests/screens/picture.rs#L92 "a_screen_on_its_picture_keeps_its_goldens") |
| Without the picture every screen draws on one plain colour | [`picture.rs:102`](tests/screens/picture.rs#L102 "no_picture_leaves_a_plain_ground") |
| Install holds the consent token for the installer; amnesic grants for this boot alone and writes nothing | [`consent.rs:28`](tests/consent.rs#L28 "install_holds_the_token_for_the_installer"), [`:34`](tests/consent.rs#L34 "amnesic_grants_for_this_boot_alone") |
| A withdrawal is kept whatever the mode; no consent given does nothing | [`consent.rs:40`](tests/consent.rs#L40 "a_withdrawal_is_kept_whatever_the_mode"), [`:46`](tests/consent.rs#L46 "no_consent_given_does_nothing") |
| A token the kernel refuses asks again, and nothing else does; only Enter grants again | [`consent.rs:52`](tests/consent.rs#L52 "a_refused_token_asks_again_and_nothing_else_does"), [`:61`](tests/consent.rs#L61 "only_enter_on_also_grants_again") |

## Run it

```sh
cargo test --manifest-path userland/setup_screen_proofs/Cargo.toml
```

Run on 2026-12-23: 39 passed, 0 failed. `SETUP_GOLDEN=update` refreshes the frames ([`main.rs:18`](tests/screens/main.rs#L18 "SETUP_GOLDEN")). `SETUP_SHOTS` names a directory to write every state of [`cases.rs`](tests/screens/cases.rs#L37 "CASES") to, picture and all, at the size in `SETUP_SIZE`.

## Limits

- The frames prove layout and rendering only, never the values shown ([`lib.rs:21`](src/lib.rs#L21 "rendering")).
- No service is called; the consent calls answer from the shim.
