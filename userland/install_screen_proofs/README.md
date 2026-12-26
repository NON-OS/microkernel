# install_screen_proofs

The installer drawn on the host through its own render code. The modules of `capsule_install` are mounted by path under the name its files give each other, all but the entry point and the full-screen loop ([`src/lib.rs:27`](src/lib.rs#L27 "install")); [its libc shim](libc_shim/README.md) answers the kernel calls, and the brand crate comes through the [shim](../setup_screen_proofs/brand_shim/README.md) that `setup_screen_proofs` keeps. No disk is read or written: each state is made by hand. The flake runs it as `proofs-install_screen_proofs`.

## What it proves

| Property | Test |
|---|---|
| Every screen matches its golden at 1920 by 1080, the fullest ones also at 1280 by 720 and 3840 by 2160, and one over its picture at all three, kept at half size | [`shots.rs:47`](tests/screens/shots.rs#L47 "every_screen_keeps_its_golden"), [`shots.rs:70`](tests/screens/shots.rs#L70 "a_screen_on_its_picture_keeps_its_goldens") |
| Every step names its disk by model, size and serial, and says what is on it before it is erased | [`named.rs:46`](tests/screens/named.rs#L46 "every_step_names_its_disk"), [`named.rs:62`](tests/screens/named.rs#L62 "what_is_on_the_disk_is_said_before_it_is_erased") |
| A disk about to lose its data stands on solid amber; amber shows on no screen where nothing is lost, refused or in danger | [`amber.rs:45`](tests/screens/amber.rs#L45 "a_disk_about_to_lose_its_data_stands_on_amber"), [`amber.rs:30`](tests/screens/amber.rs#L30 "amber_stands_where_there_is_danger_and_nowhere_else") |
| Enter is offered only once the whole word of the chosen disk is typed | [`word.rs:40`](tests/screens/word.rs#L40 "enter_is_offered_in_amber_only_for_the_whole_word"), [`word.rs:53`](tests/screens/word.rs#L53 "another_disk_asks_for_another_word") |
| Nothing is drawn past the column or into the keys, at the three sizes and in the window | [`bounds.rs:52`](tests/screens/bounds.rs#L52 "every_screen_stays_in_its_column_and_above_the_keys"), [`bounds.rs:67`](tests/screens/bounds.rs#L67 "every_screen_fits_the_window") |
| The same holds for every answer to a prepare, with an image to install and without, every reason data cannot be kept and everything a disk can hold | [`said.rs:47`](tests/screens/said.rs#L47 "every_reason_data_cannot_be_kept_fits_the_confirm_screen") |
| Every reason no toolchains go down fits the plan and the receipt | [`toolchains.rs:30`](tests/screens/toolchains.rs#L30 "every_reason_for_no_toolchains_fits_the_confirm_screen_and_the_receipt") |
| A stop says what is left of the disk: nothing written, another disk in its place, no table or a sector lost | [`advice.rs:31`](tests/screens/advice.rs#L31 "each_stop_gets_the_advice_of_its_disk") |
| Every account of a stopped disk is the one of its error, and none says nothing was written once a write was sent | [`advice.rs:57`](tests/screens/advice.rs#L57 "each_advice_says_what_it_is_for") |
| An update that stopped at the toolchains is told from one that stopped after its first write to the system | [`advice.rs:95`](tests/screens/advice.rs#L95 "an_update_left_the_old_system_only_before_its_first_other_write") |
| A removal is said to have cleared something only after a write was sent, and given up it leaves the screens of an install | [`removal.rs:67`](tests/screens/removal.rs#L67 "only_a_refused_write_was_sent"), [`removal.rs:43`](tests/screens/removal.rs#L43 "a_removal_given_up_leaves_the_rail_of_an_install") |
| Escape is offered and taken only until the table or the boot sector goes down, with `Do not power off` throughout | [`esc.rs:61`](tests/screens/esc.rs#L61 "escape_stops_a_write_before_its_table_and_says_so"), [`esc.rs:77`](tests/screens/esc.rs#L77 "escape_is_neither_offered_nor_taken_once_the_table_goes_down") |
| A disk that calls itself NONOS keeps its name and serial as they are | [`userland/install_screen_proofs/tests/screens/own_name.rs:47`](tests/screens/own_name.rs#L47 "a_disk_keeps_the_name_it_gives_itself") |
| Every letter has a contrast of 4.5:1 or more against what is behind it, at the three sizes | [`contrast.rs:45`](tests/screens/contrast.rs#L45 "every_letter_stands_out_from_what_is_behind_it") |

`verification/host_mutants/install-look.json` holds a mutant for each rule.

## Run it

```sh
cargo test --release --manifest-path userland/install_screen_proofs/Cargo.toml
```

Run on 2026-12-23: 38 passed, 0 failed. `SETUP_GOLDEN=update` writes the goldens again. `SETUP_SHOTS` names a directory to write every state of [`cases/`](tests/screens/cases/mod.rs) to, picture and all, at the size in `SETUP_SIZE`.

## Limits

- The frames prove what is drawn for a state, never that the installer reaches that state on a machine.
- The full-screen loop is not mounted. `setup_layout_proofs` holds only the text of its off-screen drawing.
