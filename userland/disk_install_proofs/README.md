# disk_install_proofs

Host proofs for the confirm screen of the disk installer, [`capsule_install`](../capsule_install/README.md): the one place a key starts an erase. The handler is mounted by `#[path]` as shipped ([`event.rs:19`](src/event.rs#L19 "confirm.rs")) and runs over a stand-in state and job that keep only what it reads and count each start and each new plan ([`state.rs:17`](src/state.rs#L17 "confirm screen"), [`job.rs:17`](src/job.rs#L17 "counted")). The key codes come from the real `nonos_app_skeleton`. No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| The word of the chosen disk, typed in any case, then Enter starts the write | [`confirm.rs:28`](src/tests/confirm.rs#L28 "the_word_then_enter_starts_the_write_in_any_case") |
| No single key followed by Enter starts anything | [`confirm.rs:37`](src/tests/confirm.rs#L37 "no_single_key_then_enter_starts_anything") |
| A wrong, short, long or padded word starts nothing | [`confirm.rs:47`](src/tests/confirm.rs#L47 "a_wrong_short_or_long_word_starts_nothing") |
| The word of another disk starts nothing | [`confirm.rs:57`](src/tests/confirm.rs#L57 "the_word_of_another_disk_starts_nothing") |
| Enter waits for a plan: none, or one refused, starts nothing | [`confirm.rs:65`](src/tests/confirm.rs#L65 "enter_waits_for_the_plan") |
| Backspace takes one character, and the word holds at most 16 | [`confirm.rs:76`](src/tests/confirm.rs#L76 "backspace_takes_one_and_the_word_is_at_most_sixteen") |
| Moving between update and erase clears the word and plans again; the same row plans nothing | [`moves.rs:27`](src/tests/moves.rs#L27 "moving_between_update_and_erase_clears_the_word_and_plans_again") |
| Up and Down keep the word where no update is offered | [`moves.rs:43`](src/tests/moves.rs#L43 "up_and_down_keep_the_word_where_no_update_is_offered") |
| Escape forgets the word, the plan and the kept-data answer | [`moves.rs:51`](src/tests/moves.rs#L51 "escape_forgets_the_word_and_the_plan") |
| A refused start shows why on the Failed screen | [`moves.rs:61`](src/tests/moves.rs#L61 "a_refused_start_shows_why_and_writes_nothing") |
| Removing NØNOS takes the whole word of the chosen disk, then Enter, and the next screen is Done | [`removal.rs:29`](src/tests/removal.rs#L29 "the_word_then_enter_removes_and_shows_done") |
| A wrong word, or a table not read or not allowing a removal, removes nothing | [`removal.rs:37`](src/tests/removal.rs#L37 "a_wrong_word_or_a_refused_table_removes_nothing") |
| Up and Down offer nothing else while removing | [`removal.rs:50`](src/tests/removal.rs#L50 "up_and_down_offer_nothing_while_removing") |
| Escape forgets the removal check with the word | [`removal.rs:60`](src/tests/removal.rs#L60 "escape_forgets_the_removal_check") |

## Limits

- The handler compares the typed word with the word of the selected disk. With no disk selected that word is empty, so the handler alone would take an empty word. That state is not reached: Confirm opens only on Enter over a disk with a device, or on X over a NONOS disk with one ([`router.rs:61`](../capsule_install/src/install/event/router.rs#L61 "selected_disk"), [`:67`](../capsule_install/src/install/event/router.rs#L67 "offers_removal")), and the list is looked at again only on the Disks screen ([`survey.rs:48`](../capsule_install/src/install/survey.rs#L48 "Screen::Disks")). This crate does not mount those two files.
- The word rule of a disk is held in `blk_client_proofs`, not here; a disk here is its word.
- `ready` of the stand-in repeats the rule of the installer state ([`state.rs:100`](src/state.rs#L100 "ready")): a removal the table allows, or a plan made. Whether the table allows a removal is held in `nonos_disk` tests.
- What a started write does to the disk is held in `nonos_disk` tests.

## Run it

```sh
cargo test --manifest-path userland/disk_install_proofs/Cargo.toml
cargo clippy --manifest-path userland/disk_install_proofs/Cargo.toml --all-targets -- -D warnings
```
