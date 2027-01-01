# apple_hid_proofs

Host proofs of [`capsule_driver_apple_hid`](../capsule_driver_apple_hid/README.md), the driver of the built-in keyboard and trackpad of an Apple silicon Mac. The capsule files are mounted by `#[path]` ([`lib.rs`](src/lib.rs#L14 "hid_record")). They read the relay of the kernel through its own call: the libc stand-in runs the handler of `MkAppleHidRead` that [`apple_proofs`](../apple_proofs/README.md) mounts ([`read.rs`](libc_shim/src/read.rs#L21 "mk_apple_hid_read")). The flake runs the crate as `proofs-apple_hid_proofs`.

## What it holds

| File | Role |
|---|---|
| [`model/keyboard.rs`](src/model/keyboard.rs#L12 "KEYBOARD") | the descriptors of a keyboard with media keys and of a trackpad, and the reports of the keyboard |
| [`model/mac.rs`](src/model/mac.rs#L20 "Mac") | MTP offering records to the relay, and the driver taking its turns |
| `*_tests.rs` | the tests below |

## What it proves

| Property | Test |
|---|---|
| Every key goes down once and up once, in the order reported, with the code it went down with | [`keys_tests.rs:13`](src/keys_tests.rs#L13 "keys_go_down_and_up_in_the_order_reported"), [`:25`](src/keys_tests.rs#L25 "a_modifier_shapes_the_key_and_marks_the_event") |
| Six keys are held at once; a seventh disturbs none; letters and media keys are held apart | [`keys_tests.rs:39`](src/keys_tests.rs#L39 "six_keys_are_held_at_once_and_a_seventh_disturbs_none"), [`:70`](src/keys_tests.rs#L70 "a_media_key_and_a_letter_do_not_release_each_other") |
| A held key repeats until it is let go; a burst longer than a turn is taken whole | [`keys_tests.rs:53`](src/keys_tests.rs#L53 "a_held_key_repeats_until_it_is_let_go"), [`:83`](src/keys_tests.rs#L83 "a_burst_longer_than_a_turn_is_all_taken_in_order") |
| A record missing from the sequence releases every key before the next is read, and none is seen where none is | [`gap_tests.rs:17`](src/gap_tests.rs#L17 "a_gap_releases_every_key_before_the_next_record"), [`:33`](src/gap_tests.rs#L33 "no_gap_is_seen_where_none_is_or_where_the_sequence_wraps") |
| A report or a record cut at any byte, or out of form, releases every key, and the next is read | [`gap_tests.rs:45`](src/gap_tests.rs#L45 "a_report_too_short_releases_every_key"), [`:59`](src/gap_tests.rs#L59 "a_media_report_too_short_releases_every_key"), [`:67`](src/gap_tests.rs#L67 "a_record_cut_or_out_of_form_releases_every_key") |
| The longest record is read whole | [`gap_tests.rs:87`](src/gap_tests.rs#L87 "the_longest_record_is_read_whole_and_the_next_follows") |
| A trackpad with no surface, an interface never described and a report ID with no key are counted and touch no held key | [`interface_tests.rs:13`](src/interface_tests.rs#L13 "the_trackpad_is_left_out_and_does_not_touch_a_held_key"), [`:31`](src/interface_tests.rs#L31 "an_interface_never_described_is_counted_and_not_read"), [`:40`](src/interface_tests.rs#L40 "a_report_id_the_descriptor_gives_no_keys_is_counted_and_not_read") |
| A descriptor cut short binds nothing; one interface never releases the keys of another; a new descriptor releases those of its own | [`interface_tests.rs:50`](src/interface_tests.rs#L50 "a_descriptor_that_cannot_be_read_binds_nothing"), [`:65`](src/interface_tests.rs#L65 "two_keyboards_hold_their_keys_apart"), [`:75`](src/interface_tests.rs#L75 "a_new_descriptor_releases_the_keys_of_its_interface") |
| A relay not up is waited for; one that closes mid-press releases the key and ends its repeat | [`relay_tests.rs:11`](src/relay_tests.rs#L11 "a_relay_not_up_yet_is_waited_for"), [`:23`](src/relay_tests.rs#L23 "a_relay_that_closes_mid_press_releases_the_key_and_ends_its_repeat") |
| A relay opened again is read from its own descriptors, seen closed or not | [`relay_tests.rs:35`](src/relay_tests.rs#L35 "a_relay_opened_again_is_read_from_its_own_descriptors"), [`:46`](src/relay_tests.rs#L46 "a_relay_opened_again_between_two_turns_releases_and_forgets") |
| A read refused releases every key and is said once | [`relay_tests.rs:61`](src/relay_tests.rs#L61 "a_read_that_fails_releases_every_key_and_is_said_once") |
| A finger moves the pointer, two scroll, a tap clicks, a palm does nothing | [`pad_tests.rs:54`](src/pad_tests.rs#L54 "a_finger_moves_the_pointer_two_scroll_and_a_tap_clicks"), [`:69`](src/pad_tests.rs#L69 "a_palm_moves_nothing") |
| A click let go in the last report comes up, and one held still stays down | [`pad_tests.rs:79`](src/pad_tests.rs#L79 "a_click_let_go_in_the_last_report_comes_up_soon"), [`:88`](src/pad_tests.rs#L88 "a_click_held_still_stays_down") |
| A press of two fingers is the right button, a thumb or palm at rest not counted, and what went down comes up | [`press_tests.rs:19`](src/press_tests.rs#L19 "two_fingers_press_the_right_button_and_any_other_number_the_left"), [`:27`](src/press_tests.rs#L27 "a_thumb_or_a_palm_at_rest_does_not_make_a_second_finger"), [`:36`](src/press_tests.rs#L36 "the_button_that_went_down_is_the_one_that_comes_up") |
| A tap while keys are typed is no click; a shortcut is not typing, and a press and a move go on | [`typing_tests.rs:30`](src/typing_tests.rs#L30 "a_tap_right_after_a_key_is_no_click_and_one_later_is"), [`:44`](src/typing_tests.rs#L44 "a_tap_a_key_falls_into_is_no_click"), [`:59`](src/typing_tests.rs#L59 "a_shortcut_a_held_key_and_a_modifier_alone_are_not_typing"), [`:104`](src/typing_tests.rs#L104 "a_press_and_a_move_go_on_while_keys_are_typed") |
| Fn makes Delete and the paging keys, and leaves Enter as it is; F10 to F12 are the volume keys without it; a key stays what it went down as | [`layer_tests.rs:32`](src/layer_tests.rs#L32 "fn_makes_the_arrows_and_backspace_the_keys_that_are_missing"), [`:43`](src/layer_tests.rs#L43 "the_volume_keys_need_no_fn_and_the_f_keys_behind_them_do"), [`:51`](src/layer_tests.rs#L51 "a_key_stays_what_it_went_down_as_while_fn_comes_and_goes") |
| A keyboard with no Fn keeps its F keys, and a report cut before the Fn key is refused | [`layer_tests.rs:65`](src/layer_tests.rs#L65 "a_keyboard_with_no_fn_keeps_its_f_keys_and_one_cut_before_it_is_refused") |
| A bad report of the trackpad lets its click go and touches no key; so do a gap, a close and a refused read | [`pad_tests.rs:95`](src/pad_tests.rs#L95 "a_bad_report_of_the_pad_lets_its_click_go_and_touches_no_key"), [`:114`](src/pad_tests.rs#L114 "a_gap_a_close_and_a_refused_read_let_the_click_go") |
| A surface that makes no sense leaves the trackpad off and the keys alone | [`pad_tests.rs:181`](src/pad_tests.rs#L181 "a_surface_that_makes_no_sense_leaves_the_pad_off_and_the_keys_alone") |
| Laid out as on an M5: any value of its Fn field is Fn and Eject is not; the pad moves and clicks as a mouse, lets the click go, and stops being one at its first finger report; vendor interfaces disturb nothing | [`m5_tests.rs:30`](src/m5_tests.rs#L30 "any_value_of_the_fn_field_is_fn_and_eject_beside_it_is_not"), [`:42`](src/m5_tests.rs#L42 "the_pad_moves_and_clicks_with_no_finger_in_its_reports"), [`:57`](src/m5_tests.rs#L57 "a_click_of_the_mouse_is_let_go_by_a_bad_report_a_gap_and_a_close"), [`:76`](src/m5_tests.rs#L76 "the_first_finger_report_ends_the_mouse_and_the_surface_alone_does_not"), [`:85`](src/m5_tests.rs#L85 "the_interfaces_of_a_vendor_are_counted_and_leave_the_keyboard_alone") |
| The console hears counts and an errno, nothing of a key | [`quiet_tests.rs:11`](src/quiet_tests.rs#L11 "typing_says_nothing_and_a_close_says_counts_alone") |

The call itself, its owner, its errnos and what it does with the record, is proved in [`hid_call/tests.rs`](../apple_proofs/src/hid_call/tests.rs#L28 "the_owner_takes_one_whole_record_a_call_in_order").

## Run it

```sh
cargo test --manifest-path userland/apple_hid_proofs/Cargo.toml
```

Run on 2027-01-01: 57 passed, 0 failed. Any records of the keyboard and of the trackpad are run by the fuzz targets in [`fuzz/`](fuzz/README.md).

## Limits

- No descriptor or report of an M5 was read. The keyboard is laid out as those Asahi Linux drives, under numbers of the model, and the trackpad reports as those of earlier machines.
- The layout policy, which the driver asks the policy store for over IPC, is replaced by the US layout.
- The loop around a turn and the start of the capsule are not run here.
