# The trackpad: bringing it up

The trackpad is the interface `multi-touch` of the HID transport
([`adt.tsv:140`](../hardware/apple-m5-j813-adt.tsv#L140 "multi-touch"), [input-mtp.md](input-mtp.md)). It reports touches only
with firmware from macOS ([firmware.md](firmware.md)). Its descriptor also has a
mouse report, moves and buttons (macOS 26.7.3, 25G342), which the
[driver](../../userland/capsule_driver_apple_hid/README.md) reads until the first touch.
Whether it sends one without firmware is not known. This page covers how
the kernel loads it. Nothing here has run on an M5: the steps are those of
Asahi Linux (AsahiLinux/linux at 8488d50bbc52), shown against a model.

## The steps

[`Pad::step`](../../src/arch/aarch64/apple/dchid_pad.rs#L96 "step") runs after each poll of the transport and never waits.
It begins once the interface is enabled and the transport has nothing out
or queued ([`idle`](../../src/arch/aarch64/apple/dchid_start_cmd.rs#L61 "idle")), so an interface
already announced is enabled first.

| Step | What is sent | Linux |
|---|---|---|
| Firmware ([`CMD_SEND_FIRMWARE`](../../src/arch/aarch64/apple/dchid_pad.rs#L42 "CMD_SEND_FIRMWARE")) | to interface 0: `0x95, 2, 0`, the interface, the device address le64, the length le32 | `dockchannel-hid.c`, `dchid_send_firmware` |
| Reset ([`CMD_RESET_INTERFACE`](../../src/arch/aarch64/apple/dchid_pad.rs#L41 "CMD_RESET_INTERFACE")) | to interface 0: `0x40, 1`, the interface, the state 0, then the same with state 2; what they answer is not held to, as in Linux | `dchid_reset_interface` |
| Ready | nothing: it has 2 seconds to say so ([`READY_NS`](../../src/arch/aarch64/apple/dchid_pad.rs#L38 "READY_NS")) | `dchid_start_interface`, `START_TIMEOUT_MS` |
| Surface ([`SURFACE_REPORT`](../../src/arch/aarch64/apple/dchid_pad.rs#L44 "SURFACE_REPORT")) | to its own interface: a request for feature report 0xd9, the range of its coordinates | `hid-magicmouse.c`, `magicmouse_open` |

A trackpad ready already is sent no firmware. No mode is set: Linux sends
the multitouch switch to no trackpad behind MTP (`hid-magicmouse.c`). The
kernel does not read the answer about the surface: it goes to the
[driver](../../userland/capsule_driver_apple_hid/README.md), which reads the trackpad from then on,
as record kind 4 ([`KIND_FEATURE`](../../src/arch/aarch64/apple/hid_record.rs#L27 "KIND_FEATURE")).

## The firmware

[`load`](../../src/arch/aarch64/apple/mtp/pad.rs#L33 "load") takes the manifest and the file from the modules of the boot, which the
first stage hands over ([firmware.md](firmware.md)), at most 4 KiB and 1 MiB ([`firmware_modules.rs`](../../src/arch/aarch64/apple/firmware_modules.rs#L22 "MODULE_KIND_FIRMWARE_MANIFEST")), holds the file to the manifest,
puts the number of the interface in the byte its header names, and lends the
payload to MTP through its DART ([`lend`](../../src/arch/aarch64/apple/coproc_memory.rs#L87 "lend")). MTP reaches that copy, padded with
zeros to 16 KiB, and nothing else of the file. It stays mapped until MTP is
taken down: when MTP has read it is not known.

## When it stays off

Each case below is said once on the console, nothing more is sent, and the
keyboard goes on ([`why`](../../src/arch/aarch64/apple/mtp/pad.rs#L44 "why")).

| Case | Said by |
|---|---|
| MTP does not enable the interface | [`NotEnabled`](../../src/arch/aarch64/apple/dchid_pad.rs#L50 "NotEnabled") |
| The interface asks for a reset line | [`ResetLine`](../../src/arch/aarch64/apple/dchid_pad.rs#L52 "ResetLine") |
| A manifest or file missing, unlisted, changed or out of form | [`NoFirmware`](../../src/arch/aarch64/apple/pad_firmware.rs#L33 "NoFirmware") |
| MTP refuses the firmware, or does not answer in a second | [`NotLoaded`](../../src/arch/aarch64/apple/dchid_pad.rs#L56 "NotLoaded") |
| The interface is not ready in 2 seconds | [`NotReady`](../../src/arch/aarch64/apple/dchid_pad.rs#L57 "NotReady") |
| It does not say its surface | [`NoSurface`](../../src/arch/aarch64/apple/dchid_pad.rs#L59 "NoSurface") |

## The reset line

An interface may ask the host to pulse a GPIO, the AFE reset of the
trackpad. On the M2 and M3 laptops that line is GPIO 8 of the SMC
(`t8112-j413.dts`, `t8122-j613.dts`, `apple,afe-reset-gpios`). For the M5
the same tree has none: `t8142-j813.dts` names no trackpad and no reset
line. The ADT of the MacBook Air M5 does (macOS 26.6, read on 2026-12-28):
`function-afe-reset` of its `multi-touch` node names the `smc-pmu`, the key
`gP1c` and the word 0x00010000. `gP` and two hex digits is a GPIO of the SMC
(`gpio-macsmc.c`), so the line is GPIO 28. The `stm` node has GPIO 29 with
the same word. That it is active low, as on the M2 and M3, is not shown yet.

A GPIO of the SMC is driven by writing its key, and a write passes through
the shared buffer, whose place on the M5 is not known
([`smc.rs:50`](../../src/arch/aarch64/apple/smc.rs#L50 "without_buffer")). So
[`gpio_pulse`](../../src/arch/aarch64/apple/dchid_start.rs#L45 "gpio_pulse") stays unset, and a trackpad that asks for a pulse stays
off before its firmware is sent, as in Linux.

## What is shown

| Property | Shown by |
|---|---|
| The firmware, two resets, ready, the surface, in that order and each once | [`dchid_pad_tests.rs:85`](../../userland/apple_proofs/src/dchid_pad_tests.rs#L85 "firmware_two_resets_ready_then_its_surface") |
| A refusal or a silence at any step but the resets ends it with its own word | [`dchid_pad_tests.rs:160`](../../userland/apple_proofs/src/dchid_pad_tests.rs#L160 "firmware_refused_or_never_answered_is_off") |
| The keyboard is left as it was | [`dchid_pad_tests.rs:202`](../../userland/apple_proofs/src/dchid_pad_tests.rs#L202 "the_keyboard_is_as_it_was_whatever_becomes_of_the_pad") |
| Under any events, answers, silences and clock it says up or off once, sends nothing after, and ends once MTP falls silent | fuzz target [`dchid_pad`](../../userland/apple_proofs/fuzz/fuzz_targets/dchid_pad.rs#L88 "fuzz_target") |
