# 0.9.4 release notes: draft

What a person can do with NØNOS 0.9.4 that they could not with 0.9.3.5,
in plain words, by area. It is drawn from the commit subjects on main since
the last commit before the 0.9.3.5 seal; the full account, with the line of
code behind each change, is in
[the 0.9.4 what is new pages](../0.9.4-what-is-new/README.md).

This is a draft. 0.9.4 has not shipped; it ships when every row of
[the release gates](../0.9.4-gates.md) has passed on one booted image.

**Booted** marks a line whose release row passed on a booted image whose
run is recorded on main. No line reads booted yet: the run of the test
image of commit 1961cde08f (job 076b) is not recorded on main, so its two
lines read not booted until it is. **Not booted** marks every line: it may
work, but no recorded booted run says so yet.

## Desktop

| What you can do | Booted |
|---|---|
| Make text up to twice its size, with names and help still shown whole | not booted |
| Read the menu bar, its open menus and every window title whole at the largest text size, at 4K and at 1024 by 768 | not booted |
| Unplug or plug in a display and keep your windows on screen | not booted |
| On a machine short of memory, see a window that cannot be shown yet appear once memory frees, with every other window drawn meanwhile | not booted |
| Plug in a second display beside the first and keep the bar, its clock, its status and the notices on the first | not booted |
| See the keyboard focus ring on every control in every theme, at a contrast of at least 3:1 | not booted |
| Open the menu bar with Super+Space and work it by keys alone: Left and Right between titles, Up, Down, Home and End between rows, Enter or Space to choose, Esc to close | not booted |
| Lock the desktop with a passphrase; it starts locked, the wallpaper round the lock screen | not booted |
| See the time left on the battery in plain words, and when the charger is in but not charging | not booted |
| See "Battery reading not available" instead of an impossible charge, with a sudden jump held back until the reading stays put | not booted |
| See a battery, charger or temperature reading that the firmware gets stuck on said as unknown within a second and a half, with the other readings unharmed | not booted |
| See the charge alone, with no time left, while two batteries charge or drain, and the right charge of the one left when the other is taken out | not booted |
| See on the bar when the machine runs hot, and be told once to close heavy programs or let it cool | not booted |
| Use high contrast at the largest text size, and read desktop icon names whole, wrapped instead of cut | not booted |
| See the volume on the bar as a speaker, with its level and a cross when muted, and point at it to read "Volume 45%" or "Muted" | not booted |
| In the Terminal, bring back the commands of a tab with Up and Down, kept in memory only and never written to the disk | not booted |
| In the Terminal, complete a file name with Tab from the names in the folder it points into | not booted |
| In the Terminal, read in help one plain line for what each command is for, whole on a 1024 by 768 screen at the largest text size | not booted |
| Close the lid to turn every display off and open it to find every window as it was, told that the computer kept running | not booted |
| See every notice of a burst in turn, three at a time and none lost, and a very long or garbled notice cut cleanly at a word | not booted |
| Step the brightness of the focused display with the brightness keys, held down too, told its level each step, with the Brightness row in Settings following while it is open | not booted |
| In the Terminal, paste many lines at once: they are listed and run in turn only after Enter, with control and direction marks left out | not booted |
| In the Terminal, paste the whole of what was copied, up to 64 KiB, or be told plainly that nothing was pasted when it is larger or the program has no room for it | not booted |
| In the Terminal, have a program in a tab behind keep running and printing, and have a closed tab give back its memory | not booted |
| In the Terminal, keep working while a program prints fast, and stop it with Ctrl+C within 200 ms | not booted |
| In the Terminal, open up to 20 tabs, each keeping up to 3000 lines of history, and be told when older lines are gone | not booted |
| In the Terminal, see the next line whole after a program ends in the middle of a control sequence | not booted |
| In the Terminal, pause a program with Ctrl+Z, go on with fg or bg, list paused programs with jobs, and be told once when one ends | not booted |
| In the Terminal, see a file name that holds control, direction or invisible characters shown escaped, one name a row, while ls, cat, cp, mv, rm and the rest still act on the real name | not booted |
| On Intel graphics, plug back in a display whose details cannot be read and have it lit at 1024 by 768, told it is on a safe mode | not booted |
| Read every row of Settings whole at any text size, and a long search summary, wrapped instead of cut | not booted |
| See in Settings, under Displays, whether a graphics card draws the desktop or the processor does | not booted |
| In Settings, go back a section with Shift+Tab, on the Wi-Fi and Bluetooth pages too, and reach the search field with Ctrl+F or / | not booted |
| See a picture that cannot be read as a plain grey box in its place, and text in a font that cannot be read drawn in the built-in face, instead of an app failing | not booted |
| See a window that asks to be bigger than the screen, draws nothing, or sends updates faster than the screen can show them said so in plain words along the bottom of its frame, drawn by the desktop and not by the app, with every other window still drawn each frame | not booted |

## Files and the browser

| What you can do | Booted |
|---|---|
| Be told in Files, when a write fails, that the disk is full and to delete files to make room, or that the disk can only be read | not booted |
| See what each site keeps, in plain words | not booted |
| See a look-alike web address spelled out, so it cannot pass for another | not booted |
| Read the address bar of the browser whole at the largest text size | not booted |
| Keep up to ten tabs open: when memory is short, a tab out of view is let go and loads again in place when shown, saying so, and an eleventh tab is refused in words | not booted |
| Read why a certificate was refused, or that the security of a site can't be checked when its secure connection failed, and why a download failed and what to do | not booted |
| Be told on a boot that keeps nothing that downloads will go when it ends | not booted |
| Be told what to do when Tor or Nym is not up | not booted |
| See in the address bar of the browser how many seconds Tor has been connecting | not booted |
| Be told to connect a cable or join Wi-Fi when a page cannot load for want of a network, within 15 seconds instead of five minutes over Tor | not booted |
| Be told on a boot that keeps nothing that bookmarks go at power off | not booted |
| Be told when a name lookup was refused by the server, and what to do when the clock is not set | not booted |
| Be told plainly why a name lookup failed: no DNS, refused, a bad answer, not running or failed | not booted |
| Open a page that names Google fonts without the browser asking Google for them, unless a script of the page does | not booted |
| Load a page whole over a slow or lossy link, or see it shown cut off with how many of its bytes came | not booted |
| Open the browser and have it send nothing until you open an address | not booted |
| Clear history and have no visit, download, page load or copy the reader kept left in what the browser keeps, each wiped to zeros before it goes | not booted |
| Keep the sites you visit out of the system log | not booted |
| Be told first, in words, when a page is too large to show on this computer, then what it needs and what to do, instead of the browser running out of memory | not booted |
| Read in the Settings of the browser what it keeps, and take history, the cookies of every site and the download list at once with Clear all, a download still waiting to be saved wiped with them | not booted |
| Have a download the disk has no room for taken away whole, not listed as saved | not booted |
| Read on a download that was not saved whether the disk can only be read, was taken out, took only part of it or had no free name left, and what to do next | not booted |
| Have a download carry on through a link that drops out for a few seconds, see how much has come while it downloads, and be told plainly when a link is too slow to finish it | not booted |
| Have a file a script of the page started left unsaved, and read in Downloads that the page started it and to follow its link yourself | not booted |
| Have the SameSite rule of a cookie followed, with a cookie that sets none held as Lax, so the cookies of a site are not sent on requests other sites start | not booted |
| Have every site see the same of any NØNOS machine: no request carries a referrer, every request carries the same few headers whatever page asked, and a page reads only fixed fields of the machine | not booted |
| Copy a large file in Files a part at a time, with how far it has got and Esc to cancel | not booted |
| Read in Files why a copy, paste, move or delete stopped, such as a file that could no longer be read or a drive that was removed, with nothing half-made kept | not booted |
| Open a folder of thousands of files in Files and see every name, read a page at a time, with the tags of the files kept | not booted |
| Have the key of an encrypted volume cleared from memory however the volume closes, on an error too | not booted |
| Search in Files and see each result as it is found, and stop the search with Esc, keeping what it found | not booted |

## Networks and wireless

| What you can do | Booted |
|---|---|
| Send each app through Tor or Nym, or leave it on the network of the system; Direct is a choice for the whole system, on development builds only | not booted |
| See which network an app on the default takes, such as "Default: Tor" | not booted |
| See a ledger of what was sent since boot, and to where, in words | not booted |
| Have no name looked up until the network names a DNS server, with no fixed public resolver to fall back on, and be told so in the browser | not booted |
| Join Wi-Fi with WPA2 or WPA3, and read why a join failed, a weak signal or an empty scan | not booted |
| Follow a Wi-Fi join step by step, Connecting, Getting an address and Connected, and read plainly why one failed, such as Wrong password, Network not found, No address or Connected, but no internet, with how to try again | not booted |
| See each Wi-Fi network with its signal as Strong, Good or Weak, saved ones first, an open one marked as not protected, and the strongest of many in range | not booted |
| Turn on Airplane mode, on the Wi-Fi or the Bluetooth page, to turn both radios off for this boot, with Airplane mode said on the bar; turning it off, or a restart, brings each radio back as it was | not booted |
| Switch Wi-Fi and Bluetooth off and on as often as you like, with nothing typed or asked left behind | not booted |
| Turn Airplane mode on in the middle of a Wi-Fi join and have Wi-Fi left off and not joined, and a pairing question still open go away | not booted |
| Be told No Wi-Fi hardware found or No Bluetooth hardware found on a machine with none | not booted |
| Be told when a network wants a sign-in first, with nothing opened for you | not booted |
| Scan, pair and forget Bluetooth devices, and see what each step did | not booted |
| See each paired Bluetooth device by its name, and read plainly when a pairing worked, timed out or failed and how to try again, with nothing kept of a pairing that did not finish | not booted |
| See no lease while the network link is down | not booted |
| Turn Bluetooth off with one key: the radio powers down, sends nothing, and stays off across a restart | not booted |
| Turn Wi-Fi off and have it send nothing, with the Wi-Fi badge saying the radio is off | not booted |
| Have a lost saved network rejoin by itself as soon as it is heard, with Settings saying when it has | not booted |
| Save power on a low battery: Realtek and MediaTek Wi-Fi rest their background scan and Bluetooth looks less often, and Settings says so | not booted |

## Sound and hardware

| What you can do | Booted |
|---|---|
| Be told "No sound device" on a machine with none, on the bar too | not booted |
| Record ten minutes from a USB microphone while the machine is busy, with nothing lost | not booted |
| Hear a sound play through from its first moment on HD Audio, and USB audio play on while one processor is busy | not booted |
| Be told at boot, on a machine whose firmware gives no interrupt table that reads, what that means, and that Power Off in the menu turns the machine off | not booted |
| Read in the kernel log, with `log` in the Terminal, each processor the firmware turned off, and when the firmware names fewer processors than the chip has, so you know why fewer run | not booted |
| Read and write virtio, NVMe and SATA disks | not booted |
| Pull out a USB mouse or tablet in the middle of a drag, or while the system is busy, and have no button stay held | not booted |
| Run the system on 64-bit Arm machines under emulation | not booted |

## AI on the machine

| What you can do | Booted |
|---|---|
| Run language models on the processor, including models larger than memory | not booted |
| Get a receipt for an answer of a model that replays to the same bits | not booted |
| Give agents a goal and approved tests, and have them build the project in boxes, merged only when the tests pass and a reviewer approves | not booted |

## Programs and languages

| What you can do | Booted |
|---|---|
| Run x86-64 and 64-bit Arm Linux programs | not booted |
| Give a Linux program the network only when the system grants it | not booted |
| Have a program that waits for typing, for room on a full screen or for a connection sleep while it waits, instead of keeping a processor busy | not booted |
| Have a program told it is out of memory, and able to ask again, when its input, output or messages need more room than the system has spare | not booted |
| Run Zig, Embedded Swift, JavaScript, Lua, OCaml and Haskell programs as native programs | not booted |
| Run Go programs as native programs | not booted |
| Run C, Python, Java and Kotlin programs as native programs | not booted |

## Making apps

| What you can do | Booted |
|---|---|
| Build and run a Rust program on the machine itself | not booted |
| Use git with credentials the keyring holds | not booted |
| Be told in the terminal what a development app was refused, and how to allow it | not booted |

## What was tested and how

What has been checked on the 0.9.4 code without booting it, drawn only from
what is on main. None of it is a booted run: every line below reads not
booted, and a line counts as booted only once its row passes on the one
test image ([what still needs a booted run](booted-run-list.md)).

| What was checked | How | Booted |
|---|---|---|
| Each change to main, before it lands | the static checks and the tests of every proof crate the change reaches, built and run on a host machine (`nonos-ci/local-checks.sh`); 284 proof crates in the tree, and a nightly run takes every one (`.github/workflows/ci-proofs-all.yml`) | not booted |
| Parsers of untrusted bytes and device boundaries | 440 fuzz targets named in `fuzz/targets.json`, 412 of them fuzzed each night for 30 minutes and 28 left out of the nightly run ([the fuzz targets](../../../fuzz/README.md)) | not booted |
| Hostile fonts and pictures | 110 broken or hostile TrueType, PNG, GIF, BMP and JPEG files through the toolkit on the host, each also cut at every length and with bytes changed, about 6000 inputs: none panics, a refused picture leaves only its placeholder, and refused font data draws as the built-in face | not booted |
| Hostile USB devices | 43 broken or hostile USB configurations walked through the stick, keyboard, hub, camera, network and host controller drivers on the host: none panics or hangs, and the stick driver takes only the two sound sticks | not booted |
| Damaged USB sticks | FAT12, FAT16, FAT32 and exFAT images with damage placed by hand, a directory that names itself or one it is in, a cluster claimed twice, a chain cut short, each read through on the host: a damaged one opens read only with the damage named in plain words and nothing on it changed, and a sound one still opens for writing (`nonos_foreign_fs` tests `damage_a_read_through_finds_opens_read_only_in_plain_words` and `a_sound_stick_still_opens_for_writing`); and a write into a damaged ext4 directory is refused as damage with the block left unwritten (`nonos_foreign_fs` test `a_write_into_a_damaged_record_is_refused_as_damage`); a stick cannot be opened in Files yet, as the known limit says | not booted |
| Starting programs until memory runs out | programs started as the kernel starts them, on one core and on eight, until its heap refuses one: each refusal is told to the program as out of memory, leaves the kernel as it was and keeps nothing, and a program that ends gives room for the next (`kernel_proofs` tests `spawning_until_refused_on_one_core_changes_nothing_and_leaks_nothing` and `spawning_until_refused_on_eight_cores_changes_nothing_and_leaks_nothing`) | not booted |
| Keys and secrets in the crypto calls | the IPC message key, an AEAD key with its AAD, an HMAC key and an HKDF frame are each set to zero once the call that copied them in ends, on every exit, and the crypto service wipes a keyed request and a reply it refuses; a request its heap cannot hold is refused as out of memory and holds nothing (`usercopy_proofs` tests `a_kept_key_leaves_both_buffers_zero_and_is_the_derived_one`, `an_hmac_request_wipes_its_body_and_the_request`, `a_reply_handed_on_is_kept_and_one_refused_is_wiped` and `each_crypto_call_the_heap_runs_out_under_is_enomem_and_holds_nothing`, and `kernel_proofs` crypto_call_wipe_tests) | not booted |
| The first frame of the desktop after login | timed by `tools/app-start/run.sh` on one core at 1920x1080, the median of seven runs: from 5702 to 3482 us cold and from 6252 to 2219 us warm, with the same pixels (`desktop_screen_proofs` tests `first_frame` and `start_time`) | not booted |
| Bluetooth left idle | an idle controller wakes the driver once a second, not four times, and a quiet link is looked at about 125 times a second, not 1000, with no report kept waiting (`bt_usb_proofs` tests `an_idle_controller_wakes_once_a_second_and_still_stops_within_one` and `a_quiet_second_is_an_eighth_of_the_looks`) | not booted |
| Tor left idle | once Tor is up with nothing to carry, its loop wakes once a second, 60 times a minute instead of 300, and a request still wakes it at once; anything opening or in flight keeps its shorter wait (`net_anon_proofs` tests `a_settled_minute_wakes_sixty_times_not_three_hundred` and `anything_opening_or_in_flight_keeps_its_wait`) | not booted |
| A window that floods the desktop | on one thread on the host, a thousand updates of a 1280x720 window ahead of an update from another app: the other is shown after 5 passes and 2.2 ms, not 63 passes and 23.6 ms, with the same last frame, and a flood of 600 small changes loses none of them (`compositor_proofs` tests `a_flood_ahead_of_another_programs_commit_is_passed_in_one_frame` and `a_flood_of_small_changes_loses_none_of_them`) | not booted |
| The kernel and 13 capsules built twice | from one clean checkout on one build machine, every file the same ([reproducibility](reproducibility.md)) | not booted |
| 24 host crates built twice with their test programs, 10 of them again after their changes, and 57 proof crates changed since then | every file the same ([reproducibility](reproducibility.md)) | not booted |
| The whole image built twice | not shown yet: the last two builds compared differed in 136 bytes, and both causes are fixed since but not built twice again ([reproducibility](reproducibility.md)) | not booted |
| The bill of materials | each fetched source holds one sha256 wherever it is pinned, and names its licence (`tools/nonos_sbom`) | not booted |
| The size of each program the test image carries | measured on the host, not booted (`tools/nonos_test_image/store-sizes.txt`) | not booted |

## Known limits

- With a second display connected, the full-screen button of a window
  covers both displays.
- If firmware tables fail to load, nothing on screen says so yet.
- The note the desktop draws in the frame of a window that does not keep
  to the rules grows with the screen, but does not follow Text size yet.
- On Intel graphics, a second display whose details cannot be read stays
  dark on a safe mode; only the first is lit.
- An unsupported USB device shows no message yet: the drive service does
  not learn that the stick driver refused it, so Files shows nothing.
- The machine cannot sleep to memory and wake again: there is no suspend
  ([platform rulings](../../hardware/platform-rulings.md)).
- On a machine with no IOMMU in service, NØNOS starts only once DMA
  protection is set off in the boot menu, and then only the boot disk and
  the display run: USB, the network, Wi-Fi and sound stay off
  ([platform coverage](../../hardware/coverage-platform.md); the rule is
  [`src/hardware/broker/confine/unconfined_rule.rs:50`](../../../src/hardware/broker/confine/unconfined_rule.rs#L50 "admits"),
  held by the `kernel_proofs` tests `no_other_bus_master_goes_unconfined`
  and `the_first_display_controller_goes_unconfined_in_its_own_slot`).
- When a Nym exit goes silent after a page was asked for, the browser does
  not ask again through another exit on its own: reload the page.
- A tab unloaded to save memory loads its page again when it is shown, so
  text typed into a form on that page is not kept.
- Tor and Nym start at every boot of an image that carries them, before any
  app asks, not when a person first chooses them
  ([what NØNOS sends and stores](privacy-sends-and-stores.md#tor-and-nym)).
- The clock is set from the network only when Direct is the default
  network, which only development builds offer, and then by asking one fixed
  public time server; on Tor or Nym the clock keeps the time the machine
  booted with (`route_link_proofs` test
  `a_time_server_is_asked_only_under_direct`).
- A USB stick cannot be opened in Files: the file store reads only the
  NØNOS disk the machine booted from ([Files](../../using/files.md)). The
  drive service of the development image is given no right to a stick
  yet, so Files shows no stick and says `USB drives can't be opened on
  this build yet`; a release image has no drive service.
- On Realtek Wi-Fi cards the receiver never sleeps yet: the power save of
  the card is off, so the machine draws more power than it could.
- The ACPI service wakes about a hundred times a second while the
  machine is idle: its loop waits 10 ms at a time for a request, and that
  same loop serves the power button, the lid and Power Off, so it is not
  changed for 0.9.4. The battery itself is read when its firmware
  notices a change, and once a minute besides.
- With Settings open on Appearance, the Brightness row follows the
  brightness keys up to a second later: the page reads the level once a
  second, as nothing tells it of a key. The notice of each key says the
  level at once (`capsule_settings_proofs` test
  `a_hundred_presses_are_each_the_level_the_row_shows_a_tick_later`).
- An app can be sent through Nym or Tor on its own, but not set to Direct or
  switched off on its own; every other app takes the network chosen at setup
  or in Settings ([network for each app](../../using/settings-general-and-connections.md)).
- Downloads cannot be opened from the browser yet; open them in Files. The
  browser saves each one to `/home/Downloads` and never opens or runs it
  ([Downloads](../../using/browser.md#downloads)); the Downloads place in
  the sidebar of Files is another folder, `/downloads/`, so look in
  `/home/Downloads` ([Files](../../using/files.md)).

## Not in this release

- The Agora contracts are written but not deployed, so nothing can be
  bought or sold through them yet.
- The City desktop is a development app that no release image carries.
- The snake game is gone.
