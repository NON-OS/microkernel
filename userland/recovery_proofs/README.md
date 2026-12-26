# recovery_proofs

Host proofs for the Recovery entry of the boot menu, from the key to what the kernel starts. The loader files (the menu lines, the menu action and mode, the handoff flags) and the kernel files (the handoff flags and the boot profile, the apps a profile withholds, the capsules a profile refuses, the table of network cards) are mounted by `#[path]` at the module names they use, so the two sides meet only through the flag word, as at a boot ([`lib.rs:17`](src/lib.rs#L17 "Recovery")). The handoff read, the serial line and the app gate are stand-ins ([`kernel_query.rs:18`](src/kernel_query.rs#L18 "flag word"), [`kernel_sys.rs:17`](src/kernel_sys.rs#L17 "serial"), [`kernel_app_choice.rs:17`](src/kernel_app_choice.rs#L17 "gate")). No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| The fifth line of the menu, key 5, is Recovery, with the checks of the Standard line | [`menu.rs:32`](src/tests/menu.rs#L32 "the_fifth_line_is_recovery_and_says_what_it_runs") |
| A digit jumps to the line it numbers (read as text: the key file calls the firmware) | [`menu.rs:44`](src/tests/menu.rs#L44 "a_digit_jumps_to_the_line_it_numbers") |
| The Recovery line boots the Recovery mode, whose flag the pipeline hands over (text) | [`menu.rs:50`](src/tests/menu.rs#L50 "the_recovery_line_boots_the_recovery_mode") |
| The Recovery mode checks the kernel as Standard does and hands its one flag | [`menu.rs:58`](src/tests/menu.rs#L58 "the_recovery_mode_checks_the_kernel_as_standard_and_hands_its_flag") |
| Each profile bit is the same bit in the loader and the kernel | [`flag.rs:37`](src/tests/flag.rs#L37 "every_profile_bit_is_the_same_bit_on_both_sides") |
| Each mode the loader hands over is read back as the profile of its name | [`flag.rs:45`](src/tests/flag.rs#L45 "every_mode_is_read_back_as_the_profile_of_its_name") |
| A flag word with the Recovery bit is Recovery whatever else it holds; no handoff is Standard | [`flag.rs:57`](src/tests/flag.rs#L57 "a_word_with_the_recovery_bit_is_recovery_whatever_else_it_holds"), [`:71`](src/tests/flag.rs#L71 "no_handoff_is_standard") |
| Recovery runs no network and skips setup, and is not minimal | [`flag.rs:77`](src/tests/flag.rs#L77 "recovery_runs_no_network_skips_setup_and_keeps_its_apps") |
| Recovery keeps Files and the Editor of the optional apps and no other; Standard withholds none | [`userland/recovery_proofs/src/tests/apps.rs:31`](src/tests/apps.rs#L31 "recovery_keeps_files_and_the_editor_alone"), [`userland/recovery_proofs/src/tests/apps.rs:41`](src/tests/apps.rs#L41 "standard_withholds_no_app") |
| Recovery starts no network card driver, network service or fetching tool; Standard refuses none | [`spawn.rs:26`](src/tests/spawn.rs#L26 "recovery_starts_nothing_that_reaches_a_network") |
| Recovery keeps the audio and apps that Safe Mode alone leaves off | [`spawn.rs:37`](src/tests/spawn.rs#L37 "recovery_keeps_what_safe_mode_alone_leaves_off") |

## Limits

- The key rule, the action arm and the pipeline line are read as text, since their files call the firmware; a change of form there fails the test without a change of behaviour.
- The app gate stand-in keeps the mask a profile withholds; the real gate also masks it by the apps the build carries.
- That setup is skipped and a Terminal opens is proved only as far as `skips_setup`; the spawn plan that reads it is not mounted.
- No boot: a booted Recovery run is a row of its own.

## Run it

```sh
cargo test --manifest-path userland/recovery_proofs/Cargo.toml
cargo clippy --manifest-path userland/recovery_proofs/Cargo.toml --all-targets -- -D warnings
```
