# The boot interface

The loader shows three screens before the kernel runs: the boot menu, the checks of the kernel, and a refusal when one of them fails. A fourth, [kernel setup](kernel-setup.md), opens between the checks and the kernel. Each screen is one picture that fills the display, with text straight on it. The same facts go out as lines of text on the serial port, and on the text console of the firmware when no display can carry the picture.

## The boot menu

The selected entry stands large, with a line that says what it does or what this machine lacks for it. The timer runs 10 seconds, or as long as kernel setup says, and starts the default entry ([`nonos-bootloader/src/setup/early.rs:135`](../../nonos-bootloader/src/setup/early.rs#L135 "default_wait_s")); any key holds it.

| Key | What it does |
|---|---|
| Up, Down, Home, End | move the selection |
| 1 to 8 | jump to that entry |
| Enter | start it, or switch it when it is a setting |
| Tab | open its detail: checks, policy and each requirement ([`nonos-bootloader/src/bootmenu/nav.rs:30`](../../nonos-bootloader/src/bootmenu/nav.rs#L30 "Detail")) |
| K | start it, and open kernel setup once the kernel is checked ([`nonos-bootloader/src/bootmenu/nav.rs:32`](../../nonos-bootloader/src/bootmenu/nav.rs#L32 "Setup")) |
| T | larger text ([`nonos-bootloader/src/display/look.rs:24`](../../nonos-bootloader/src/display/look.rs#L24 "LARGE")) |
| C | high contrast, on a plain ground ([`nonos-bootloader/src/display/look.rs:26`](../../nonos-bootloader/src/display/look.rs#L26 "CONTRAST")) |

The look is kept between boots when the firmware keeps it. The M key still sets the bit for no motion, and nothing changes with it, because no screen moves.

What an entry needs comes from `needs`, the same list the policy refusal names ([`nonos-bootloader/src/bootmenu/ready.rs:44`](../../nonos-bootloader/src/bootmenu/ready.rs#L44 "needs")).

## The checks

The mark fills clockwise from the top as checks pass, one part for each of the five. A check has one row: its name, the value it found, the time it took and a square.

| Row | Value | Passed when |
|---|---|---|
| Measure | the BLAKE3 hash of the kernel | the image was read and hashed |
| Signature | the algorithms | the Ed25519 and the ML-DSA-65 signature both verified |
| Rollback | the index of the image | it is not below the floor of the TPM |
| Proof | the enrolled root | the STARK proof and the path verified |
| Image | the size | the kernel was loaded to its addresses |

- A row is drawn as passed only after its check has passed. The loader reports each one where the work is done ([`nonos-bootloader/src/kernel_verify/verify.rs:34`](../../nonos-bootloader/src/kernel_verify/verify.rs#L34 "verify_kernel_crypto")), and the time is that work without the drawing.
- The time comes from the cycle counter, measured once against a 2 ms firmware stall. With a counter that did not move there is no time, and the row leaves it out ([`nonos-bootloader/src/display/boot/ledger/clock.rs:48`](../../nonos-bootloader/src/display/boot/ledger/clock.rs#L48 "since")).
- A check this machine cannot make is shown as not checked, in amber, and its part of the mark stays dark. Without a TPM that is the rollback floor. The verdict on the serial port then says how many passed, and not that the kernel is verified ([`nonos-bootloader/src/display/tui/text.rs:274`](../../nonos-bootloader/src/display/tui/text.rs#L274 "summary")).
- A development loader checks the path and not the proof, and its row, kernel setup and the boot log say so ([`nonos-bootloader/src/display/boot/ledger/live.rs:120`](../../nonos-bootloader/src/display/boot/ledger/live.rs#L120 "proved")).

## A refusal

The scene stays and the mark turns amber at the check that refused ([`nonos-bootloader/src/display/boot/ledger/live.rs:136`](../../nonos-bootloader/src/display/boot/ledger/live.rs#L136 "refused")). The words say what happened, what to do, and the reason the loader gave ([`nonos-bootloader/src/display/tui/model.rs:188`](../../nonos-bootloader/src/display/tui/model.rs#L188 "Refusal")). The machine restarts after 30 seconds, or at any key. Nothing on this screen continues the boot.

## Kernel setup

The options, what they change and how they are kept are on [their own page](kernel-setup.md). `Source` is how they reach the screen: sections of rows, each with a value, its help, a reason when it is locked, and whether it differs from the kept value ([`nonos-bootloader/src/display/tui/setup.rs:50`](../../nonos-bootloader/src/display/tui/setup.rs#L50 "Source")). `draw` shows it with the cursor and, when a change needs a yes, one question ([`nonos-bootloader/src/display/tui/screen/setup.rs:60`](../../nonos-bootloader/src/display/tui/screen/setup.rs#L60 "draw")). The row under the cursor stands on a bar. A section with nothing to choose has no bar and names only the keys that work in it ([`nonos-bootloader/src/display/tui/setup.rs:134`](../../nonos-bootloader/src/display/tui/setup.rs#L134 "can_change")).

## Sizes

Lengths are kept in units of a display 1080 lines high, and one step of a third of a pixel scales text, squares and lines together, so they stay sharp ([`nonos-bootloader/src/display/tui/screen/sheet.rs:37`](../../nonos-bootloader/src/display/tui/screen/sheet.rs#L37 "STEPS")). 1920x1080 is exact and 3840x2160 is twice that. The picture fills the display and is cropped where the shape differs. Below 800x600 there is no picture and the screens are lines ([`nonos-bootloader/src/display/tui/screen/sheet.rs:32`](../../nonos-bootloader/src/display/tui/screen/sheet.rs#L32 "MIN_W")).

Text is filled from the outlines of Geist and JetBrains Mono, and the logo from its official path ([`nonos-bootloader/src/display/tui/face.rs:157`](../../nonos-bootloader/src/display/tui/face.rs#L157 "draw")). Shades between the picture and the text keep the contrast at every size.

## The pictures

Three pictures are built in from `nonos-bootloader/assets/art` as NXA1 files, a small format of 8 by 8 cosine blocks with Exp-Golomb codes. The decoder checks every length and index, takes a side up to 7680 by 4320, and gives nothing at all for a damaged file ([`nonos-bootloader/src/display/tui/nxa.rs:257`](../../nonos-bootloader/src/display/tui/nxa.rs#L257 "decode")). When it gives nothing, or there is no memory to keep the picture, the same screen is drawn on a plain ground and the boot goes on ([`nonos-bootloader/src/display/scenes.rs:93`](../../nonos-bootloader/src/display/scenes.rs#L93 "ground")).

The pictures and their shades are painted once a scene. After that only the bands with text are drawn, and only pixels that changed are written ([`nonos-bootloader/src/display/scenes.rs:113`](../../nonos-bootloader/src/display/scenes.rs#L113 "show")).

`make_art.py` makes the files from the pictures under `source`, and `make_outlines.py` makes the outlines from the fonts. Both have `--check`, which compares what they make with what is committed. The pictures may take 640 KiB together ([`nonos-bootloader/assets/art/make_art.py:38`](../../nonos-bootloader/assets/art/make_art.py#L38 "BUDGET")).

## Without a display

The menu, the checks, kernel setup and a refusal are lines of at most 96 columns ([`nonos-bootloader/src/display/tui/text.rs:31`](../../nonos-bootloader/src/display/tui/text.rs#L31 "WIDTH")). They go to COM1 on x86. When no display can carry the picture they go to the text console of the firmware too, unless that is only a serial terminal ([`nonos-bootloader/src/display/term/lines.rs:43`](../../nonos-bootloader/src/display/term/lines.rs#L43 "console")). The menu has the same keys and timer there. With neither, the loader starts the default entry.

A missing serial port costs nothing, and a stuck one a bounded wait once ([`nonos-bootloader/src/arch/x86_64/cpu/ports.rs:41`](../../nonos-bootloader/src/arch/x86_64/cpu/ports.rs#L41 "console_byte")). Arm has no fixed port, and its lines go to the text console alone.

## Tests

`cargo test` in `nonos-bootloader/boot_proofs` mounts the drawing from its source and holds:

- the picture of every state at 800x600, 1920x1080 and 3840x2160 against kept hashes ([`nonos-bootloader/boot_proofs/src/tui_tests/screens.rs:461`](../../nonos-bootloader/boot_proofs/src/tui_tests/screens.rs#L461 "every_shot_is_the_golden_one"));
- that no row and no part of the mark is lit before its check has passed ([`nonos-bootloader/boot_proofs/src/tui_tests/screens.rs:646`](../../nonos-bootloader/boot_proofs/src/tui_tests/screens.rs#L646 "nothing_is_lit_before_its_check_has_passed"));
- that text stays on the display, apart, and readable over the picture, for every refusal at nine sizes;
- that damaged pictures decode to nothing; the fuzz target `nxa_decode` feeds it more.

The menu, the checks and three refusals (no kernel, a changed kernel, a changed proof) were booted in QEMU with OVMF, on throwaway keys and a stand-in kernel, and so was kernel setup. They have not been photographed on a real machine for this page, and the rollback floor of a TPM was not among them.

## See also

- [Boot and attestation](../02-boot-and-attestation.md)
- [Display](../drivers/display.md)
