# settings_screen_proofs

The Settings window mounted on the host from its own source. Every module the capsule declares in [`settings/mod.rs`](../capsule_settings/src/settings/mod.rs#L17 "mod") is mounted public by `#[path]` ([`settings.rs:21`](src/settings_mount/settings.rs#L21 "path")), with its Wi-Fi and Bluetooth parts, so a test can build the state a screen is painted from. The kernel calls of the window are answered by the `demo_screen_proofs` libc shim ([`Cargo.toml:34`](Cargo.toml#L34 "demo_screen_proofs_libc_shim")), where no TPM answers the machine-key probe ([`settings_host.rs:27`](../demo_screen_proofs/libc_shim/src/settings_host.rs#L27 "machine_key")) and the broker lists no device. The build facts the Updates page shows are fixed here ([`build.rs:22`](build.rs#L22 "SETTINGS_GIT_SHA")), so a frame never changes with the commit or the compiler.

## What it holds

| File | Role |
|---|---|
| [`src/settings_mount/settings.rs`](src/settings_mount/settings.rs#L17 "Settings modules") | the mount, one `#[path]` per module |
| [`tests/screens/fit.rs`](tests/screens/fit.rs#L17 "keeps what is wrong") | the status line held to its strip |
| [`tests/radio_text/main.rs`](tests/radio_text/main.rs#L17 "No word of the Wi-Fi") | every Wi-Fi and Bluetooth state painted whole with the toolkit watching its text, at the usual and the largest size, in the usual theme and high contrast, in the 1024x768 and 1080p windows: no word of the pages laid short, cut or broken, their rows grown to hold them; and the high contrast pages' goldens on 1024x768 at both sizes |
| [`tests/screens/census.rs`](tests/screens/census.rs#L17 "every module") | the mount held to the modules the capsule declares |
| [`tests/screens/power.rs`](tests/screens/power.rs#L17 "Power card") | the Power card by keyboard alone, its values held to their column, and its goldens at the usual and largest text |
| [`tests/screens/keys.rs`](tests/screens/keys.rs#L17 "Every page") | every page read to its end by keyboard alone |
| [`tests/screens/clock.rs`](tests/screens/clock.rs#L17 "clock") | the Network page's Clock row, its words, its floor and its golden |
| [`tests/screens/wifi_join.rs`](tests/screens/wifi_join.rs#L17 "join") | a failed Wi-Fi join's line, and the passphrase wiped as the join is handed off |
| [`tests/screens/wifi_rejoin.rs`](tests/screens/wifi_rejoin.rs#L17 "A saved network") | a saved network lost on its own says it joins again once back, and its link row reads `Rejoined <name>` when up again with no join from the page; one not saved, a boot that keeps nothing and one the person left do not |
| [`tests/screens/wifi_steps.rs`](tests/screens/wifi_steps.rs#L17 "A join from the Wi-Fi page") | a join says Connecting, Getting an address, then Connected on its Last join row, and No answer or No address with what to do once a step waits past 30 seconds; its goldens hold the page connecting, getting an address and with no address |
| [`tests/screens/no_radio.rs`](tests/screens/no_radio.rs#L16 "A machine with no Wi-Fi") | the Wi-Fi and Bluetooth pages with no hardware: said in words, nothing asked of a driver, with their goldens |
| [`tests/screens/scan_words.rs`](tests/screens/scan_words.rs#L16 "The Wi-Fi networks list") | the networks list in plain words, saved first then strongest, with its golden |
| [`tests/screens/bt.rs`](tests/screens/bt.rs#L17 "Pairing on the Bluetooth page") | pairing typed by keyboard, every failed-pairing line held to its column, and the Bluetooth goldens |
| [`tests/screens/bt_outcome.rs`](tests/screens/bt_outcome.rs#L16 "How a pairing") | how a pairing came out: paired, a question unanswered for 30 s, and how to try again after a failure, with their goldens |
| [`tests/screens/scan_list.rs`](tests/screens/scan_list.rs#L17 "scan list") | the Wi-Fi scan list by keyboard, long names wrapped, the signal in words, and its goldens, with the top of the Wi-Fi page |
| [`tests/screens/no_internet.rs`](tests/screens/no_internet.rs#L17 "leads nowhere") | a network that leads nowhere, its words on the Network page and its golden |
| [`tests/screens/network_access.rs`](tests/screens/network_access.rs#L17 "Network page by keyboard alone and by ear") | the Network page by keyboard alone, each row said in words, and its goldens at the largest text |
| [`tests/cut_text/main.rs`](tests/cut_text/main.rs#L17 "The sidebar, every page's head and every row") | the sidebar, every page's head and every row at every text size, watched for cut text, and their goldens, in a binary of its own |
| `tests/goldens/` | the frames the sidebar and page head, the Power card, the Bluetooth page, the Wi-Fi scan list and the Network page are held to, written by `SETUP_GOLDEN=update` |

## What it proves

| Property | Test |
|---|---|
| A status too long for its strip keeps its first clause, or is cut with an ellipsis | [`fit.rs:30`](tests/screens/fit.rs#L30 "a_long_status") |
| The mount names each module of Settings once, and no other | [`census.rs:38`](tests/screens/census.rs#L38 "the_mount_names") |
| On a 1080p canvas at every text size, End stops on the last field and keeps it in view, and Page Down then brings the whole Power card, though the cursor never stops on its rows; every value it can show fits its column; and the page matches its goldens at the usual and largest text | [`power.rs:155`](tests/screens/power.rs#L155 "the_power_card_is_reached") |
| On a 1080p canvas at every text size, End stops on the last field in view, and with Page Down, Home and Page Down reach both ends of every page, Wi-Fi and Bluetooth among them, whose keys walk their own lists | [`keys.rs:31`](tests/screens/keys.rs#L31 "every_page_is_read") |
| The Network page reads the clock as Tor, Nym and the browser judge it, against the floor each holds it to; a clock that is unset or wrong says "Set the clock to use Tor, Nym and secure sites", its values fit their column at every text size, and the page matches its golden with the clock unset | [`clock.rs:46`](tests/screens/clock.rs#L46 "a_clock_that_is_not_right") |
| A join that failed reads "Not joined" and says why under the row: for a wrong passphrase to check it, for one out of range that it was not heard; the passphrase typed for it is wiped the moment the join is handed off, so no line after shows it | [`wifi_join.rs:75`](tests/screens/wifi_join.rs#L75 "the_typed_passphrase") |
| A network joined that then goes away reads "Network lost" and says under it that it went out of range or was turned off; still up, or joined again, it reads "Joined" | [`wifi_join.rs:147`](tests/screens/wifi_join.rs#L147 "a_network_that_goes") |
| A network not heard when joined, that the scan heard weakly, says to move closer; heard well, or with no signal given, it keeps the driver's reason | [`wifi_join.rs:163`](tests/screens/wifi_join.rs#L163 "a_weak_network") |
| The Wi-Fi card's badge reads "Switch off" when the computer's radio switch has the card off, though Wi-Fi is on in Settings; with the switch on it reads the setting | [`wifi_join.rs:186`](tests/screens/wifi_join.rs#L186 "the_radio_badge") |
| With Wi-Fi off, Enter's scan and C's join are refused with the reason and ask nothing of the driver, and the Wi-Fi card says off sends nothing | [`wifi_join.rs:210`](tests/screens/wifi_join.rs#L210 "with_wifi_off") |
| The digits a device shows are typed and taken back with the number keys and Backspace; every line a failed pairing can read, and what Wi-Fi and Bluetooth say with a radio off, fits its column at the usual text; and the page matches its goldens typing at the largest text, and at the usual with a device lost, scanning off, the Bluetooth switch off, digits to check, and a wrong passkey | [`bt.rs:163`](tests/screens/bt.rs#L163 "pairing_by_keyboard_matches") |
| With no wireless chip, Enter on Wi-Fi queues no scan and the Status and Last join rows read "No Wi-Fi hardware found", or "No Wi-Fi driver is running" for a chip with no driver; with a Bluetooth driver and no controller the page reads "No Bluetooth hardware found", its badge None, and S and P ask the driver nothing; with no driver, "Bluetooth is not running"; and both pages match their goldens | [`no_radio.rs:114`](tests/screens/no_radio.rs#L114 "no_radio_hardware_reads_plainly_and_asks_nothing") |
| The networks list reads each signal as Strong, Good or Weak, then Saved, Needs a password, or for an open network that others nearby can see what is sent; every such note fits whole; the saved networks head the list, then the strongest, with names breaking a tie and the cursor kept on its network; and the list matches its golden | [`scan_words.rs:124`](tests/screens/scan_words.rs#L124 "the_networks_list_reads_in_plain_words") |
| A device paired in this page's window reads `Paired` on Last pairing and `Paired; P pairs another` on Pairing; a number to compare unanswered for 30 s reads `No answer in 30 s; P to try again`; a failed pairing has `P opens the window to try again` under it; each line fits its column at the usual text; and the page matches its goldens paired and timed out | [`bt_outcome.rs:110`](tests/screens/bt_outcome.rs#L110 "a_pairing_says_how_it_came_out") |
| With the Bluetooth switch off, the Controller row reads that the radio is off and sent nothing, Status and the badge read Off, and S and P are refused with the reason and ask nothing of the driver | [`bt.rs:140`](tests/screens/bt.rs#L140 "the_switch_off_reads") |
| Walked by Down, each scanned network is spoken as its name, whether it is saved, secured or open, and its signal as strong, fair or weak; a network with no name is called one; at every text size each name and note wraps within its row's column and height, a name with no space breaking inside it; and the list matches its goldens at the usual and largest text, and the top of the page its goldens, with the Connection card saying WPA2 and WPA3 join and open networks are refused, and with a failed join's reason under the Last join row | [`scan_list.rs:138`](tests/screens/scan_list.rs#L138 "the_scan_list_wraps") |
| A network that gives an address but nothing past it answers, or a sign-in page, reads "Connected, but no internet" on the Network page, as net.core judged it from the lookups apps asked; Settings asks only net.core and opens nothing, and the page matches its golden | [`no_internet.rs:68`](tests/screens/no_internet.rs#L68 "a_network_that_leads_nowhere") |
| On a 1080p canvas at every text size, Down, Up and End stop on every control of the Network page in order, each in view, the last app too; each row is said on the held log as its label and its state in words, a value not read yet as "not read yet" with why; the control under the cursor says the keys that change it and its place; a refused change says why; and the page matches its goldens at the largest text | [`userland/settings_screen_proofs/tests/screens/network_access.rs:90`](tests/screens/network_access.rs#L90 "every_control_is_reached") |
| On a 1080p canvas and on 1024x768, at every text size and on every page, no sidebar entry's label, page title or subtitle, or row's label, note or value, is laid short with an ellipsis or drawn past its clip, as the toolkit's text watch records it; every entry lies inside the sidebar and the window, and every page head and row inside the band the walker gives it, its subtitle or note wrapped to as many lines as it needs; the search's head wraps inside its band for queries that find settings, one that finds none and the longest the field holds, and a pointer at the top or the bottom of each result row below it names that row, a head of more than one line above results among them; the watch catches a label in an entry too narrow for it; and the Accessibility page matches its goldens at the usual and largest text | [`cut_text/main.rs:279`](tests/cut_text/main.rs#L279 "every_entry_and_page_head") |
| At every text size, every row of every page as it opens keeps every word of its label, note and value, wrapped in the height the walker gives it | [`whole.rs:61`](tests/screens/whole.rs#L61 "no_row_is_cut_at_any_text_size") |

## Run it

```sh
cargo test --manifest-path userland/settings_screen_proofs/Cargo.toml
```

## Limits

- No service is reached: the policy, audio, Wi-Fi and Bluetooth services are not on the host, so each page says what it shows when its service does not answer.
- The census reads `mod` lines only; a module the capsule mounts inside another file is mounted with that file.
