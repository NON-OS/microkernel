# What still needs a booted run for 0.9.4

Every row of the 0.9.4 release table whose status is **built**: the code is
on main and the gate of the row has not passed on a booted image yet. Read from
the row pages at commit 4d96ae1748; 82 rows, each listed once, under the first page
that names it. A row passes only by its own page, with the commit, the
image sha256 and the log of the run
([the release gates](../0.9.4-gates.md)).

A few of these gates run on the host and not on a boot: a fuzz target, a
static check or a count of source lines. The run below needs only its
part that boots; the page of the row says which.

## How to run them

One image for every row: the test image of one commit, booted on the KVM
host.

1. `tools/kvm-host/gate.sh <commit>`: the static checks, `make dev-image`,
 `make selftest` and the City image to the desktop
 ([release checklist](release-checklist.md)).
2. `make test-image`, then `make test-rows`: every row the test image
 carries, judged by its steps file (`tools/nonos_test_image/rows.toml`).
3. On real machines, the checks no emulator can show:
 [what to check on real hardware](../../hardware/real-hardware-0.9.4.md).

For each row the run fills in the machine it booted on and whether it ran
under KVM or TCG, and ticks the row only once its page reads passed.

## Checks inside rows that are still open

Parts of a row that is open as a whole, built on main and waiting for the
same booted run. They tick the part, not the row.

The USB rows take real devices, one at a time, on the same port.

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | O-D13, battery | on a laptop on battery, the bar shows a percent the firmware gave, `Calculating` for about two minutes after the charger comes out and then the time left; a firmware whose battery status reads a value no battery has, or whose charge leaps between two reads, shows `Battery reading not available` and never a number | open; the battery part of [the bar](../../using/desktop.md#the-menu-bar) built |  |  |
| [ ] | O-D13, bar tick | on the one image (1 core, 256M), the desktop left idle a minute with the frame trace on: the once-a-second tick of the bar, with the battery shown, costs about 1 ms or less of each second, and the run notes KVM or TCG | open; the cost measured on the host only: 0.155 ms at 1280x800 and 0.27 ms at 1920x1080 under `taskset -c 0` (`userland/desktop_screen_proofs/examples/bar_tick.rs`) |  |  |
| [ ] | O-D13, lid | on a real laptop, closing the lid turns every display off and shows `Lid closed: screen off, computer still running`, and, with a passphrase set and Lock when the lid closes on in Settings (the default), locks the screen; opening it brings the screen back, on the lock screen when it locked, and shows the notice again; once unlocked, every window is where it was | open; the lid part of [the desktop keys](../../using/desktop.md) built |  |  |
| [ ] | O-D13, lid fifty times | on a real laptop, with a passphrase set and Lock when the lid closes on, the lid closed and opened fifty times with an unlock between: each opening shows the lock screen, the brightness is as it was before, and the lid notices never stack up past one | written, not booted (e6ff9aaeec) |  |  |
| [ ] | O-D13, brightness keys | on a real laptop with backlight control, Brightness Up and Down step the panel of the focused display and show `Brightness` with its percent, or `Brightness did not change` when the panel did not take it; on a machine with no backlight control the keys say nothing | open; the brightness part of [the desktop keys](../../using/desktop.md) built |  |  |
| [ ] | O-D13, brightness row | on the same laptop, Settings left open on Appearance while Brightness Up is held: the Brightness row moves with each step, a tick later, and ends at the level the last notice said | written, not booted (65a0a40fb9, a6ccdd7a8b) |  |  |
| [ ] | O-D13, firmware under the status budget | a laptop with a USB-C controller (UCSI) and S0 low-power idle, booted once, the run naming real hardware, KVM or TCG: the boot is no slower than before these commits; the battery charge, the charger and the temperature read as they did; its USB-C ports are read; the log line `sleep: S3 ..., S0 idle offered ...` ends `entered never` and the machine stays on, as the known limit on suspend says; the log has no `The firmware's code ran past its second and a half` line, and its `_OSC` line reads as it did before | written, not booted (a0c71407d1, 5cf17a4ed4) |  |  |
| [ ] | O-D5, no wireless | on the one image, which has no wireless chip: Enter on the Wi-Fi page of Settings reads `No Wi-Fi hardware found` and `Scanning...` never shows; the Bluetooth page reads `No Bluetooth hardware found` with the badge `None` | written, not booted (709434bfab) |  |  |
| [ ] | O-D5, join steps | on a laptop with Wi-Fi, a join reads `Connecting`, `Getting an address`, then `Connected` on the Last join row; a wrong password reads `Wrong password` with `Check it, then C on the network tries again` under it; a network turned off before the join reads `Network not found` | written, not booted (455a60e9ff, 2d6f27e87d) |  |  |
| [ ] | O-D5, Airplane mode | on the same laptop, Airplane mode on: the network is left, both radios read off and the bar says `Airplane mode`; off again, each radio comes back as it was set, and so it does after a restart with Airplane mode left on | written, not booted (e74cf12dc5, e83ac22226, 379ca74055) |  |  |
| [ ] | O-D5, Airplane mode mid-join | on the same laptop, Airplane mode turned on while a join is still Connecting: the page shows Wi-Fi off, neither joined nor failed, and the network is not joined; turned on while a Bluetooth pairing waits for its digits, the question goes away | written, not booted (affffa04bb, 7a6acbb339) |  |  |
| [ ] | O-D11, pairing words | a Bluetooth keyboard paired reads `Paired` and is listed by its name; a pairing with the passkey typed wrong reads `Failed: the passkey was wrong` with `Press P to try again` under it, and no device is listed for it | written, not booted (e1b962b674, 5e4f788b35, c6599b91f1) |  |  |
| [ ] | O-D9, Intel safe mode | on a real machine with Intel graphics, a display plugged back in whose details cannot be read (a broken EDID, or none) or that lists no mode NONOS can show is lit at 1024 x 768 after about a second, the first display moving to that size by itself, with the notice `Display details can't be read; using a safe mode`; a further display on a safe mode stays dark (a known limit) | open; the safe mode part of [the desktop](../../using/desktop.md) built |  |  |
| [ ] | O-A1, window notes | on the one image, a program that asks for a window far bigger than the screen is shown cut to the screen, its frame saying `This window asked to be` the size it asked for and `It is shown cut to` the size shown; one that never draws shows, after about 3 s, `This program has drawn nothing in its window. Ctrl+Alt+Esc opens Processes to end it.`, and Ctrl+Alt+Esc then ends it; one that sends updates without a pause shows `This program sends updates faster than the screen can show them. It is drawn once a frame.` while the clock on the bar and a second window keep moving; the run notes KVM or TCG | written, not booted (731e1bc19c) |  |  |
| [ ] | O-A9, Files search | in Files, a search over a folder of thousands of files shows each result as it is found, and Esc stops it, keeping what it found | written, not booted (c220c2e8b9) |  |  |
| [ ] | O-A9, Files drive removed | a copy, paste, move or delete onto a USB drive pulled out partway says plainly that the drive was removed or the file could no longer be read, and leaves nothing half-made | written, not booted (b8dbeb09fc, 23c6096d18) |  |  |
| [ ] | O-A9, Files large folder | a folder of thousands of files lists every name, read a page at a time | written, not booted (d5e324cf69, bd22078f8e) |  |  |
| [ ] | O-A7, tab unload | with ten tabs open and memory short, a tab out of view is let go and, shown again, loads in place with `This tab was unloaded to save memory, so it is loading again`; an eleventh tab is refused in words | written, not booted (63e175eeaf, 180100f54c) |  |  |
| [ ] | O-A7, download through a drop | a download of about 128 KB with the network cut for 8 s part way comes whole, and the status line says how much has come and, once nothing has for 2 s, for how long; one with the network cut for longer says how far it got | written, not booted (a9ccfad9b7) |  |  |
| [ ] | O-A10, Graphics row | Settings, under Displays, says `None: the processor draws every frame, so a large screen or scale is slower` on a machine with no graphics card, and `A graphics card` on one with | written, not booted (be693e5255) |  |  |
| [ ] | O-A16, sound from the start | a short sound played on HD Audio is heard whole from its first moment, with no gap; on a USB audio device, a song plays on with no gap while a build keeps one processor busy, and a stop is heard at once | written, not booted (11c370db11) |  |  |
| [ ] | O-A16, microphone on a busy core | ten minutes recorded from a USB microphone while a build keeps the one core busy: the recording is ten minutes long with no gap | written, not booted (6c44b1e238) |  |  |
| [ ] | O-S3, volume key | an encrypted volume opened and then closed, by each way out an error included, leaves its key cleared from memory, as the host tests show | written, not booted (fe99cee222, 0bcf49c88f, 2f625ca273) |  |  |
| [ ] | O-R2, programs waiting | a program waiting for typing, for room on a full screen or for a connection keeps no processor busy while it waits | written, not booted (0efa069eb9, 7b8c5150dd, 10d107045a) |  |  |
| [ ] | O-A8, SameSite | a site with one Strict cookie and one set with no SameSite, which is taken as Lax, opened by a link from another site: the Strict cookie is not sent and the Lax one is sent only because the whole tab moves by GET; a form POST from the other site sends neither | written, not booted (e1ca03e554) |  |  |
| [ ] | O-A8, no referrer | a link followed from one site to a test site that echoes what it received: the request has no `Referer` and no `Origin`, the same headers as when the address is typed, and `document.referrer` on the page is empty | written, not booted (e8e807bdba) |  |  |
| [ ] | O-A8, Clear all | a large download started and Clear all pressed in the Settings of the browser before it is saved: the download list is empty, no file of it appears in `/home/Downloads`, and files saved before are still there | written, not booted (18143eb59e) |  |  |
| [ ] | U5, bar and titles whole | at the largest text size, at 4K and at 1024 by 768, the menu bar, every open menu and every window title read whole, none cut | written, not booted (76551634c5) |  |  |
| [ ] | O-A3, names escaped | in the Terminal, a file whose name holds an escape, a line end or a right-to-left mark shows it escaped, one name a row, in ls, find, tree, grep and stat, and rm, cp and mv still act on that file | written, not booted (6a4705b93b, c3194f4716) |  |  |
| [ ] | O-A3, whole paste | in the Terminal, a copy of about 60 KiB of lines pasted at the prompt arrives whole, every line; a copy past 64 KiB says `paste: the clipboard holds N bytes, more than the 65536 a paste takes; nothing was pasted.`; a paste into a program that reads nothing says `paste: the program's input is full; nothing was pasted.` | written, not booted (d67d247c61) |  |  |
| [ ] | O-A3, tabs behind | in the Terminal, `seq 1 1000000` started in one tab and another tab brought to the front: the first tab, brought back, has gone on printing; twenty tabs opened and nineteen closed leave the Terminal using about what one tab uses | written, not booted (38aa37032c) |  |  |
| [ ] | O-D3, Bulk-Only stick | on a real machine, a USB stick of the Bulk-Only Transport (most sticks) plugged in is bound within about a second: on serial, `[USB-MSC] port N: bound, ... blocks`; Files shows no stick yet and says `USB drives can't be opened on this build yet`, as the drive service is given no right to a stick (a known limit) | open; the stick part of [USB mass storage](../../drivers/storage/usb-mass-storage.md) built |  |  |
| [ ] | O-D3, UAS stick | a USB stick or SSD case that uses USB Attached SCSI, on the same port: the same as the Bulk-Only stick | open; the UAS part of [USB mass storage](../../drivers/storage/usb-mass-storage.md) built |  |  |
| [ ] | O-D3, keyboard and hub | a USB keyboard types and nothing hangs; then a USB hub with a stick behind it: on serial, `not a USB stick: interface class 03` for the keyboard and `interface class 09` for the hub, and Files shows no card and no message (a known limit); the run notes whether the stick behind the hub is served | open; the parts of [USB keyboards and mice](../../drivers/usb/hid.md) and [USB hubs](../../drivers/usb/hubs.md) built |  |  |
| [ ] | O-D3, mouse pulled mid-drag | a USB mouse with a button held down in a drag, pulled out: the drag ends and no button stays held at the next click; the same with a burst of typing on a second keyboard at the moment of the pull | written, not booted (d063ca078f) |  |  |
| [ ] | O-D10, camera | a USB camera (UVC) plugged in hangs nothing and puts no card in Files; on serial, `not a USB stick: interface class 0e`; unplugged and a stick plugged in its place, the stick is served as the Bulk-Only stick is | open; the camera driver built |  |  |

## [0.9.4 rows: the AI records](ai-records.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | B-R4 | R4: 70B for 32 agents on 16 GB (10 tokens per second aggregate), 8 agents on 8 GB. Built as the R4 pass of the gate … | built |  |  |

## [0.9.4 rows: the AI computer](ai.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | B-1 | decode tokens per second at or above llama.cpp on every machine class (existing T23) | built (x86 ahead in a host KVM guest; Arm not run) |  |  |
| [ ] | B-2 | prefill tokens per second at or above llama.cpp on every class | built (x86 ahead in a host KVM guest; Arm not run) |  |  |
| [ ] | B-3 | time to first token at or below llama.cpp | built (x86 ahead in a host KVM guest; Arm not run) |  |  |
| [ ] | B-8 | layer n+1 read while layer n computes; experts read only when routed and predicted ahead | built |  |  |
| [ ] | B-9 | speculative waves; self-drafting on every class | built |  |  |
| [ ] | B-11 | copy drafts from the project (T20) | built |  |  |
| [ ] | B-12 | exact memoisation with sameness receipts (T22) | built |  |  |
| [ ] | B-13 | deterministic mode: identical tokens on two machines of a class | built |  |  |
| [ ] | B-15 | the GGUF header, its metadata and its tensor table fuzzed (`gguf_header`): a malformed header is refused, never a panic | built |  |  |
| [ ] | B-16 | Q4_K blocks fuzzed against ggml decode and the scalar class on every class the CPU runs, tiles included (`q4k_block`) | built |  |  |
| [ ] | B-17 | a models drive read by its pins fuzzed with a bit flipped anywhere: refused, or the bytes of the file itself (`pkg_models`) | built |  |  |
| [ ] | B-18 | the tile kernels read only inside the packed batch: a batch whose activations are not the rows' length is not tiled | built |  |  |
| [ ] | B-19 | every unsafe block and unsafe fn in the tide crates names its invariant, checked by `tide_unsafe` | built |  |  |
| [ ] | B-20 | no hand-written tide source file over 125 lines; a generated Unicode table may be longer | built |  |  |
| [ ] | B-21 | the tile path fuzzed with any kind, row and activation length, its inputs ending at a guard page (`tile_rows`): no read past them | built |  |  |
| [ ] | B-S3 | the model set chosen by free memory: `tiers::choose(free_mib)` takes the largest class whose floor the free memory reaches and checks that every held … | built |  |  |
| [ ] | B-S4 | the browser model: SmolLM2-135M-Instruct Q4_K_M, 105,454,432 bytes, SHA-256 2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d, run by … | built |  |  |
| [ ] | TH-2 | 1,000 agents sharing one project prefix | built |  |  |
| [ ] | TH-4 | a thought moved between two machines mid-task | built |  |  |
| [ ] | C-1 | the planner writes spec and tests; the user approves once; the tests are sealed (C4) | built |  |  |
| [ ] | C-2 | one box per agent with its worktree alone (C5) | built |  |  |
| [ ] | C-3 | diffs, review and merge only on green | built |  |  |
| [ ] | C-4 | recovery from the flight recorder (C6, I5) | built |  |  |
| [ ] | C-8 | persistent agents across reboots | built |  |  |
| [ ] | C-10 | the morning report: every claim with a receipt (I6) | built |  |  |
| [ ] | M-1 | everything the user does remembered, encrypted per record | built |  |  |
| [ ] | M-4 | forgetting erases the key of the record; the record no longer decrypts | built |  |  |
| [ ] | M-5 | amnesic mode: nothing persists after a session | built |  |  |
| [ ] | MS-1 | two machines paired by a console code, local link only | built |  |  |
| [ ] | MS-2 | a model split by layers by measured speed across the pair | built |  |  |
| [ ] | MS-3 | a thought moved mid-task to the other machine | built |  |  |
| [ ] | MS-4 | backups to each other, restored | built |  |  |

## [0.9.4 rows: design](design.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | DS-1 | one design system in the toolkit for every window, the City and the terminal (U1; `userland/toolkit/src/design/mod.rs`) | built |  |  |
| [ ] | DS-2 | three booted art directions shown before a redesign; glacier chosen as the default City and terminal look … | built |  |  |

## [0.9.4 rows: formal verification](formal.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | F-2 | 0 sorry, 0 admit; formal/ and verification/lean on the three Lean axioms only (check_axioms, proof-corpus-root.sh); the extraction tier on the three … | built |  |  |
| [ ] | F-3 | the extraction refuses a module with a hole (`tools/extraction/regen.py` stops on `holes.refusal` before it writes or compares a file; the ratchet … | built |  |  |
| [ ] | F-4 | the scoreboard in every report: holes, functions tied to the model, functions refined | built |  |  |
| [ ] | F-12 | M8: the compiler assumption stated per theorem | built |  |  |
| [ ] | F-13 | M9: timing, status published in timing.md: not proved | built |  |  |
| [ ] | F-18 | Mesh pairing, a hand model of named code in formal/Formal/Mesh | built |  |  |
| [ ] | F-22 | every core change lands with its extraction regenerated and the Lean build green | built |  |  |

## [0.9.4 rows: NØNOS native on the Apple M5](m5.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | A-4 | the coprocessors through RTKit and the ASC mailbox | built |  |  |
| [ ] | A-5 | DMA only through the DARTs (memory::iommu) | built |  |  |
| [ ] | A-14 | the Mac installer, its partition build reviewed (done) and run | built |  |  |

## [0.9.4 rows: applications, runtimes, installation](os-apps.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | O-A12 | setup wizard: first boot to a working desktop in every step | built (goldens on the host; no booted run) |  |  |
| [ ] | O-A20 | the Agora window: search, reviews, receipts, the eleven install gates in words | built: one sentence per gate (`userland/capsule_app_store/src/store/ui/gates.rs`) for the gates of `userland/market_proto/src/readiness.rs`; not yet recorded on a booted image at 1080p and 4K |  |  |
| [ ] | O-I9 | uninstall leaves the other system booting and its data intact | built (no booted run) |  |  |
| [ ] | O-I10 | recovery mode from the boot menu | built (no booted run) |  |  |

## [0.9.4 rows: the operating system](os.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | O-K8 | every unsafe block carries a SAFETY comment that names its invariant; the ratchet at 0 | built, a static check: [`tools/ratchets/safety_comments.py`](../../../tools/ratchets/safety_comments.py) reports 0 listed, 0 found over src, userland, nonos-bootloader, nonos-mldsa65 and nonos-sign, and `tools/ratchets/safety-comments.txt` lists no file; run in [`nonos-ci/run-static-checks.sh`](../../../nonos-ci/run-static-checks.sh) |  |  |

## [0.9.4 rows: privacy, decentralisation, NOX](privacy.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | E-12 | the marketplace of proofs: a listing bought, installed and paid on the fork, recorded | built, on a local mainnet fork, not on chain: [`nox/vyper/tests/test_fork_market.py`](../../../nox/vyper/tests/test_fork_market.py) on a fork of block 26,571,166 (`tests/fork.py` defaults to 26,578,595), the set deployed as planned (the plan self-check, 45 checks today), v2 claimed at the real supply, a machine registered, a listing bought and the seller paid (P-256 on the test stand-in); the quote check on a real P256VERIFY by `test_anvil_quote.py` on anvil 1.8.6 with `--hardfork osaka`, a signed quote accepted and four altered ones refused, and on `--hardfork prague` (no precompile) the signed quote refused; the wallet install on the fork open |  |  |

## [0.9.4 rows: security, supply chain, release](security.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | SEC-2 | every trust-path change reviewed within hours, the review recorded with the commit | built |  |  |
| [ ] | SEC-4 | fuzz crashes triaged within a day; each fixed or a row in holes.md | built: the triage ledger `audit/fuzz-triage.md`, held by [](../../../nonos-ci/fuzz_triage.py#L65 "ledger_problems") (a crash goes to a fix on main or a holes.md row by the next day) and [](../../../nonos-ci/fuzz_triage.py#L88 "run_problems") (a crash of a run with no row fails after a day); no crash triaged yet |  |  |
| [ ] | REL-4 | this release table attached to the release | built: [](../../../nonos-ci/release_procedure/checks_image.py#L100 "bundle") gathers the table pages, the notes and the image sums of a release run; attaching them is a manual step |  |  |
| [ ] | REL-8 | the full gate (`tools/kvm-host/gate.sh`) passed at the release commit | built: [](../../../nonos-ci/release_procedure/checks_bench.py#L46 "gate") passes this row only for a finished `tools/kvm-host/gate.sh` run of the release commit with every step passed; no run at a release commit yet |  |  |

## [0.9.4 gates: the thought, Tide and agents](../0.9.4-gates-ai.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | B-4 | 4 GB: a 1.5-3B coder runs the agents, chat usable | built |  |  |
| [ ] | B2 | NVMe DMA path at 90% of the drive measured read speed | built |  |  |
| [ ] | B3 | waves with prefetch: a model four times RAM runs, tokens per wave measured | built |  |  |
| [ ] | B4 | speculative waves: tokens per pass against plain decoding | built |  |  |
| [ ] | B11 | deterministic mode: identical tokens on two machines of a class | built |  |  |
| [ ] | Bd | identical tokens and receipt on two machines of one class | built (4 of 4 on one host) |  |  |
| [ ] | T11 | nightly drafter: acceptance length after each night | built |  |  |
| [ ] | T20 | copy drafts: accepted tokens per pass on code | built |  |  |
| [ ] | T21 | self-drafting: passes per token, output unchanged | built (no speed-up recorded on main) |  |  |
| [ ] | T22 | exact memoisation: hit rate, a replay matches | built |  |  |
| [ ] | T23 | first on every class against llama.cpp, and MLX on the M5 | built (x86 classes ahead in a host KVM guest; Arm and the M5 not run) |  |  |
| [ ] | R4 | 70B for 32 agents on 16 GB (10 aggregate), 8 agents on 8 GB (4), on 4 GB at all (1) | built (run pending) |  |  |
| [ ] | R5 | fewest joules per token in each class | built (RAPL columns beside llama.cpp) |  |  |
| [ ] | C1 | a goal typed, tests approved, a program shipped without help, booted | built (rules proved in Lean) |  |  |
| [ ] | C2 | the 50-prompt benchmark per machine class, published | built (10 of 50 on small models) |  |  |

## [0.9.4 gates: the City and design, Memory, Vault, Mesh, NOX and the Agora](../0.9.4-gates-city.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | D1 | every moving element traced to a real record | built |  |  |
| [ ] | D2 | 60 frames per second with 16 agents, 1080p and 4K, under KVM | built (23.4 and 13.5 under TCG, not the gate; the KVM gate run drew the city at 1080p and 4K, image e559defb…2b7db2, frame times not yet reported; the 4K neon shot showed the model view) |  |  |
| [ ] | D3 | rewind, fork, replay; the city survives a reboot | built (part) |  |  |
| [ ] | E1 | contract suites: unit, fuzz, invariant, symbolic, mainnet fork | built (459 test functions in `nox/vyper/tests`; 19 symbolic checks) |  |  |

## [0.9.4 gates: proofs, privacy, hardware and comparisons](../0.9.4-gates-proofs.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | P2 | one receipt chain, frozen as an interface | built (part) |  |  |
| [ ] | P4 | every seal opens a receipt P3 accepts | built (panel; checker pending) |  |  |
| [ ] | P5 | AI work checked by deterministic re-execution | built (Tide replay) |  |  |
| [ ] | F-M8 | binary-level assurance, or the compiler assumption stated | built (the assumption stated for every theorem, in formal/, verification/lean and the extraction; no binary-level assurance; F-12) |  |  |
| [ ] | F-M9 | timing channels and WCET, status published | built (status: not proved, [timing.md](../../security/timing.md); F-13) |  |  |
| [ ] | X1 | every security finding fixed or reported, rechecked on a booted image | built |  |  |
| [ ] | CMP-ENG | Tide against llama.cpp (every class) and MLX (M5): prefill, decode, joules per token | built (coder-1.5b, 4 threads: decode 18.3-19.0 vs 18.6, prefill 107-120 vs 207, at d6e3b3470e; host run) |  |  |

## [0.9.4 release gates](../0.9.4-gates.md)

| Done | Row | What the run must show | Status now | Machine | KVM or TCG |
|---|---|---|---|---|---|
| [ ] | A3 | every runtime on aarch64; toolchains as signed packages | built (part) |  |  |
