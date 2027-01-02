# When the built-in keyboard does not come up

On an Apple Mac the keyboard row of the boot census is up, or missing with one
sentence and a K code ([`mtp_state_words.rs:33`](../../src/arch/aarch64/apple/mtp_state_words.rs#L33 "words")). It is in the boot log as a `[CENSUS]`
line ([`run.rs:82`](../../src/hardware/boot_census/run.rs#L82 "say")) and in About, under System, Devices. Without a keyboard and a trackpad
neither can be opened: note the code while the log is on the screen. The USB-C
ports have no driver yet ([usb-ports.md](usb-ports.md)), so no other keyboard helps.

| Code | What it means | Next step |
|---|---|---|
| K0 | MTP, the coprocessor of the keyboard, is not started yet | wait, then report |
| K1, K2, K3 | started; said hello; named its endpoints | 3 seconds later it is up, or K27 to K33 |
| K4, K5 | it runs: nothing came on its HID channel; the keyboard is not named whole | restart, then report |
| K7 | the keyboard is asked for, no answer yet | wait a second: it is up, K8, K13 or K14 |
| K8 | MTP refused the keyboard | restart, then report |
| K9 | MTP and the keyboard are up; no driver has read from them | wait, then report the `DRIVER-APPLE-HID` lines |
| K10, K11, K12 | what MTP sends: only packets out of form; none naming an interface; other interfaces alone | report with the `[MTP]` lines |
| K13 | MTP did not answer the enable of the keyboard | restart, then report |
| K14 | the FIFO to MTP has no room for a command | as K10 |
| K15 | MTP says the keyboard is ready with an error | report with the `[MTP] event` lines |
| K20 | the kernel could not read MTP in the device tree | install stage and kernel of one build; the log names the part |
| K21 | the first stage did not hand over the window that starts MTP | as K20: the stage is older |
| K22 | the kernel has no IOMMU domain for MTP | report with the `[DART]` lines |
| K23 | another holds the stream of MTP, or its DART got no memory for tables | report with the `[DART]` lines |
| K24 | the addresses of the DART hold no whole page | report with the `[MTP]` lines |
| K25 | a register window is smaller than the driver needs | as K20 |
| K26 | the registers of MTP read as nothing there | shut down, start, then report |
| K27, K28, K29 | MTP fell silent: its CPU runs, no hello; after it; before it told that it is on | shut down, start, report with the `[MTP]` lines |
| K30 | the firmware of MTP crashed | shut down, start, then report |
| K31 | MTP asked for a buffer it could not have, or named one outside its SRAM | report with the `[MTP]` lines |
| K32 | MTP sent a message its protocol does not allow then | report with the `[MTP]` lines |
| K33 | a command to MTP could not be queued | restart, then report |
| K34 | the first stage could not read MTP in the tree of iBoot | report the macOS version |
| K35 | the first stage kept no DART for MTP | report the `DARTs` lines of the stage |
| K36 | MTP is up; the driver that reads it ended, and 3 restarts did not help | restart, then report the `DRIVER-APPLE-HID` lines |
| K37 | the run bit that starts the CPU of MTP reads clear again | shut down, start, report with the `[MTP]` lines |
| K38 | that CPU was started, reads idle and gave no hello | as K37 |
| K39 | MTP ran before NONOS started it, and did not answer the wake | as K37 |
| K40 | MTP told a power state of its own that is not on | report with the `[MTP] power` line |
| K41, K42 | asked to take the power state of this side: no answer; another state | as K40 |
| K43 | the RTKit of MTP speaks no version this kernel does | report the macOS version |
| K44 | MTP spoke to its driver before its RTKit was up | restart, then report |
| K45 | the firmware of MTP crashed once the keyboard was up | restart, then report what was done last and the `[MTP]` line of its DART, if there is one |
| K46, K47 | the DART of MTP is not in service; it does not have the stream | report with the `[DART]` lines |
| K48 | that DART did not take its reset or a flush | shut down, start, report with the `[DART]` lines |
| K49 | the DART of MTP stopped it where its own firmware is linked. Whether iBoot had mapped it there is not known | report with the `[DART]` and `[MTP]` lines |
| K50 | that DART stopped it on another stream than the one attached | as K49 |
| K51 | that DART stopped it at an address the kernel had not given | as K49 |
| K52 | that DART stopped it for another reason: a read or a write not let through, or a code not known | as K49 |
| K53 | firmware locked the DART of MTP, so the kernel can set no stream of it | report with the `[DART]` and `[MTP]` lines |

From K20 to K48, and at K53, the driver has given up until the next restart. K49 to K52 are told
in place of any other code ([`waits_for`](../../src/arch/aarch64/apple/mtp_kept.rs#L86 "waits_for")), as the rest follows from them. A report needs the
code, the lines named and the version of NONOS. The codes hold nothing of what
was typed.

An up row means that MTP enabled the keyboard, not that a key came. If it is up
and nothing types, report the `driver.apple_hid` lines
([`say.rs:32`](../../userland/capsule_driver_apple_hid/src/say.rs#L32 "opened")).

## What the boot log says before MTP starts

Once the DARTs are in service and before anything is written to that of MTP, the log
names each of its streams that is on or has a table, and the one MTP is given, with
its TCR and no address ([`say_found`](../../src/arch/aarch64/apple/mtp/found.rs#L37 "say_found")).
The first stage writes to no DART, so this is what iBoot left. Stream 0 with TCR 0x1 and a table
set means that iBoot had mapped something for MTP, which the reset at the first attach
turns off. Where the DART of MTP did not come into service, or none did, the log says that and
whether firmware locked it. A refused device tree (K20) is told there by its part
([`words`](../../src/arch/fdt/find/mtp_part.rs#L32 "words")).

## Buffers MTP names itself

Its RTKit can ask for a buffer and leave the address open: that memory is given
through its DART and answered. It can name an address too. One in the SRAM of MTP is its own: it is agreed to with no answer and no
mapping, as Linux does ([`named`](../../src/arch/aarch64/apple/mtp_sram.rs#L26 "named")). One anywhere else ends the start with K31.
The tree of firmware names no SRAM, so the first stage hands over the one Asahi Linux
gives for the M5, where the ASC lies as it does there; with none handed over, a named
buffer is given like any other ([`sram`](../../src/arch/fdt/find/mtp_sram.rs#L24 "sram")). The
log names the endpoint, the length and the address of each.
