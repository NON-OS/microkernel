# 0.9.4 release readiness

Where 0.9.4 stands, by area, drawn only from what is on main: what is
built, which host test shows it, whether a booted run shows it, and what is
a known limit. Each line names its commit or its test, under `userland/`.

**No line is booted yet.** A line reads booted only once its run is recorded
on main with the commit, the image sha256, the log, the machine and KVM or
TCG. The run of job 076b, on commit 1961cde08f, is not recorded on main, and
the kernel and the C library under every row it covered have changed since;
its rows read not booted until a record lands and their code is unchanged.
What still needs a booted run is in
[what still needs a booted run](booted-run-list.md); every user-facing line is
in [the release notes draft](release-notes-draft.md).

## Desktop

| What | Host test | Booted |
|---|---|---|
| Windows stay on screen when a display is pulled out or plugged in | `desktop_screen_proofs/tests/reshape/main.rs::the_desktop_follows_a_display_pulled_out_and_plugged_in` | not booted |
| The bar and the notices stay on the first display | `desktop_screen_proofs/tests/extended/main.rs::the_bar_and_notices_stay_on_the_first_display_plugged_in_and_pulled_out` | not booted |
| The focus ring holds a contrast of 3:1 in every theme | `theme_proofs/src/widget_tests/focus_ring.rs::focus_changes_what_it_marks_by_three_to_one_in_every_theme` | not booted |
| An impossible battery charge reads `Battery reading not available` | `desktop_proofs/src/tests/says_tests/hostile.rs::an_impossible_charge_says_the_reading_is_not_available` | not booted |
| Closing the lid turns the screen off and says the computer kept running | `desktop_proofs/src/tests/lid_tests.rs::closing_and_opening_a_shut_lid_say_the_screen_is_off` | not booted |
| The Terminal stays usable while a program prints fast, and Ctrl+C stops it within 200 ms | `demo_screen_proofs/tests/terminal_flood/main.rs::a_hundred_thousand_lines_leave_the_screen_and_ctrl_c_their_turn` | not booted |
| The Terminal pauses a program on Ctrl+Z | `demo_screen_proofs/tests/terminal_jobs/main.rs::ctrl_z_pauses_a_job_in_front_and_gives_the_prompt_back` | not booted |

Known limits: the full-screen button covers both displays when two are
connected; the machine cannot sleep; a failure to load the firmware tables
is not said on screen; on Intel graphics a second display on a safe mode
stays dark.

## Files and the browser

| What | Host test | Booted |
|---|---|---|
| Files says a disk is full, or can only be read, when a new file cannot be made | `files_screen_proofs/tests/disk/main.rs::a_new_file_on_a_full_disk_says_so_and_makes_nothing` | not booted |
| Files copies a large file a part at a time and says how far it has got | `files_screen_proofs/tests/copy/main.rs::progress_is_said_in_plain_words` | not booted |
| The browser gives each refused certificate its own heading | `capsule_browser_proofs/src/fetch_proofs/cert_page_tests.rs::each_refusal_has_its_own_heading` | not booted |
| A failed name lookup is said as what it was | `capsule_browser_proofs/src/fetch_proofs/dns_words_tests.rs::each_failure_is_said_as_itself_after_one_ask_of_net_dns` | not booted |
| A page too large for the memory of the machine is refused in words | `capsule_browser_proofs/src/mem_room_tests.rs::a_large_page_is_refused_in_words_and_a_small_one_is_built` | not booted |
| A page loads whole over a slow, lossy link, its request sent once | `capsule_browser_proofs/src/fetch_proofs/slow_link_tests.rs::a_page_loads_over_a_slow_lossy_link_with_its_request_sent_once` | not booted |

Known limits: a USB stick cannot be opened in Files, and the development
image shows none; downloads open in Files, not the browser; after a Nym
exit goes silent, reload the page.

## Networks and wireless

| What | Host test | Booted |
|---|---|---|
| Settings says which network each app leaves through | `settings_screen_proofs/tests/screens/network_access.rs::each_app_says_the_network_it_leaves_through` | not booted |
| A wrong Wi-Fi passphrase says to check it | `settings_screen_proofs/tests/screens/wifi_join.rs::a_wrong_password_says_so_and_to_check_it` | not booted |
| Bluetooth off sends one disconnect and one reset, then nothing | `bt_usb_proofs/src/power_tests.rs::off_sends_one_disconnect_and_one_reset_then_nothing` | not booted |

Known limits: an app can be sent through Nym or Tor on its own, but not set
to Direct; on Realtek Wi-Fi cards the power save of the card is off.

## Sound and hardware

| What | Host test | Booted |
|---|---|---|
| The speaker on the bar says the volume, or why nothing plays | `desktop_proofs/src/tests/system_key_tests/speaker.rs::the_speakers_tooltip_says_the_volume_or_why_nothing_plays` | not booted |
| 43 broken or hostile USB configurations are walked by every USB class driver without a panic or a hang | commit 6393b41225 | not booted |

Known limit: an unsupported USB device shows no message yet.

## AI, programs and making apps

| What | Host test | Booted |
|---|---|---|
| A language model streamed under a memory budget gives the same bits as one held whole | `tide_engine_proofs/src/tests/held.rs::a_budget_holds_the_units_that_fit_it` | not booted |
| No change that fails its tests is ever merged by the agents | `agent_forge_proofs/src/tests/sealed_tests.rs::no_red_change_ever_merges` | not booted |
| A Linux program reaches the network only with a grant | `linux_net_grant/src/tests/reach.rs::a_sender_without_network_or_a_grant_is_not_served` | not booted |
| A Rust program is built and run on the machine itself | `nonos_dev/tests/build.rs::the_rust_run_unpacks_builds_and_writes_the_program` | not booted |
| git takes its credentials from the keyring | `terminal_line_proofs/src/network/with_credential_tests.rs::a_401_asks_once_then_every_later_request_carries_the_header` | not booted |
| The Terminal names what a development app was refused, and how to allow it | `demo_screen_proofs/tests/screens/terminal_refused.rs::a_refused_dev_app_is_named_with_what_it_wanted_and_how_to_allow_it` | not booted |

## Privacy

What the browser, the name service and Wi-Fi send and keep is on
[its own page](privacy-sends-and-stores.md), each line with its test, none
booted.

## Builds

| What | Shown by | Booted |
|---|---|---|
| The kernel and the changed capsules build twice to the same bytes | `tools/nonos-repro-twice`, [reproducibility](reproducibility.md) | not booted |
| Host crates, their test programs and the fuzz crates build twice to the same bytes, in the runs recorded | `tools/nonos-crate-twice`, [reproducibility](reproducibility.md) | not booted |
| The whole image built twice | not shown yet ([reproducibility](reproducibility.md)) | not booted |
