# bt_usb_proofs

Host tests for `capsule_driver_bt_usb`. The `link` of the capsule, `usb`
choice and limit, and `hid` modifier files are compiled here through
`#[path]`, unchanged. Everything in `src/` is `#[cfg(test)]`.

`air/` is the far side of the USB pipes the capsule drives:
- a controller that answers bring-up through the HCI proofs' simulator,
  and scan, connect, encryption, Disconnect and LE Connection Update as
  Vol 4, Part E describes them. It cuts events into 16-octet transfers
  and fails the proof on a transfer longer than what was armed;
- the SMP proofs' responder, written apart from the initiator under test;
- the HOGP proofs' peripheral and its databases;
- ACL both ways in 27-octet packets, each freed with Number of Completed
  Packets; it fails the proof if the host asks over ATT before the link is
  encrypted.

Once the host has had nothing to do for a while, scripted acts run:
notifications, signaling frames, raw events, and the link dropping. The
the clock of the environment moves a millisecond each time it is read, and the
peer user types whatever passkey the capsule shows.

246 tests. The table below holds 44 of them and the Intel table 38; the
`liar/`, `nbtc_proofs/`, `directed_proofs/`, `realtek/` and `usb/` groups
hold the other 164.

| File | Tests | What it checks |
|---|---|---|
| `usb_tests.rs` | 3 | an event read arms the whole packet and never more than 64 octets; the Bluetooth configuration and its value taken; another device, an empty list, an over-long event packet, a short header and non-configuration descriptors told apart |
| `pick_tests.rs` | 4 | the HID service in either UUID list; a HID appearance, and others not; report types a central may not answer passed over; broken advertising data ends the walk without a match |
| `adv_fuzz_tests.rs` | 3 | advertising events from `corpus/adv`, cut short, grown past their end, with counts and lengths at their extremes and fields repeated, through the event, the LE Meta split, the Advertising and Directed Advertising Reports and what the link reads of a report: read or refused with no panic, nothing from past the event, no report data over 31 octets and no name kept over 29 |
| `rest_tests.rs` | 5 | a quiet second is about 125 looks at the controller, not 1000; an answer within 16 ms is taken as soon as before; nothing waits past the longest rest of 8 ms; reports a connection interval apart never wait; the rests grow 1, 2, 4, 8 ms and fall back to 1 when anything is heard |
| `name_in_tests.rs` | 2 | the name an advertisement gives, complete before shortened, none when it gives none; the octets as sent, and a broken walk giving none |
| `modifier_tests.rs` | 2 | the eight modifier usages to their boot report bits; the layout chord |
| `find_tests.rs` | 2 | no HID device: the look ends after 10 s, passive, with the scan stopped; the scan stops before connecting |
| `link_tests.rs` | 2 | a keyboard heard, connected, paired by passkey entry, encrypted with the responder key, HID ready, a key down and up posted, the link lost; HID services past the first four left with one line |
| `mouse_tests.rs` | 2 | a mouse pairs by Just Works with nothing shown and its motion and button posted and released; a key held when the link drops is released |
| `refuse_tests.rs` | 4 | Numeric Comparison declined and no key used; a refused key ends the link and Disconnect closes it; a silent peripheral runs out the ATT timer; a hardware error ends the link |
| `signal_tests.rs` | 3 | timing in range accepted and applied with LE Connection Update; out of range rejected and not applied; an LE credit channel request rejected |
| `credit_tests.rs` | 1 | three LE buffers freed late: the public key waits whole for buffers, and pairing finishes |
| `early_tests.rs` | 1 | the peer reads the Device Name before pairing and is answered on the clear link |
| `trust_tests.rs` | 1 | a keyboard paired by Just Works moves the pointer but its keys are not posted, and the log says so |
| `power_tests.rs` | 6 | Bluetooth switched off: the live link ends with one Disconnect and the controller one Reset, then a minute of turns sends nothing; the switch read once a second at most, the radio down until it is read, off taking hold within a second, and the last reading kept when the store stops answering; a controller with nothing to look for wakes once a second, not four times, and still stops within a second of the turning off |
| `low_power_tests.rs` | 3 | on a low battery a look takes the low-duty scan, 30 ms of every 1.28 s, unless a new device may pair; that scan is passive with its interval and window and still finds an advertising keyboard; no look and no whole link ever sends a command that sets up or turns on advertising |

Breaks tried, each caught by at least one test: the 64-octet cap, the
configuration header length, the connectable report types, a zero-length
advertising structure, the scan left on, an accepted update not applied,
Numeric Comparison accepted, a refused key ignored, held input not
released, the modifier bits, the Disconnect reason, a PDU dropped when no
buffer is free, the early reads of the peer not answered, and keys posted from
a Just Works bond.

## Intel firmware download

`src/intel/` mounts the capsule `src/vendor/intel/` unchanged and runs it
against `model*.rs`, an Intel controller written from btintel.c and
the description of btusb.c: Read Version in TLV and old form, Read Boot Params,
Secure Send on bulk OUT with a Command Complete for each fragment, the
Secure Send Result once the last data octet has come, Intel Reset into the
firmware answered by the bootup event alone, DDC and the event mask. Events
go out in 16-octet interrupt transfers, or on bulk IN. The firmware sent is
the carried linux-firmware files themselves.

| File | Tests | What it checks |
|---|---|---|
| `intel/version_tests.rs` | 5 | the TLV fields kept, the running build and the minimum of the bootloader, a TLV past the end, a stray octet, a short value, a firmware id that is not a name, the old form |
| `intel/name_tests.rs` | 4 | CNVi/CNVr packing; ibt-0041-0041, ibt-1040-0041, ibt-0291-0291; Blazar -iml and firmware id; ibt-19-32-1 in decimal, SfP and later not |
| `intel/carried_tests.rs` | 2 | every carried file frames whole for each engine and names its boot address and build, and has a DDC unless a loader; WHENCE links and ibt-20-0-3 |
| `intel/runs_tests.rs` | 1 | aligned runs only |
| `intel/iml_tests.rs` | 3 | a BE201: loader, DSBR, the firmware the loader names, DDC named from the version of the loader; a loader naming nothing carried; a running BE201 matched against the build of its loader |
| `intel/ccp_tests.rs` | 2 | an AX200 takes ibt-20-1-3 (also as 0-3) and ibt-20-1-4; a running one left running |
| `intel/send_tests.rs` | 4 | 252-octet fragments, kind first; the ECDSA header, then every command; the RSA header in five fragments; headers missing for an engine |
| `intel/flow_tests.rs` | 5 | an AX210 loaded, booted, DDC, mask, Reset; events on bulk IN and a result before the last Complete; the carried build already running not loaded; another build sent back; a product not marked combined left alone |
| `intel/legacy_tests.rs` | 4 | an AX201 in the old form by its link; a TLV-answering HrP asked again; Limited_CCE refused; a running AX201 left running |
| `intel/refuse_tests.rs` | 4 | rejected firmware not booted and sent back; a refused fragment; firmware not carried refused by name; another platform or variant |
| `intel/timeout_tests.rs` | 2 | no bootup event: a second, then back to the bootloader; no Secure Send Result: five seconds |
| `intel/ddc_tests.rs` | 2 | DDC entries length first; the carried DDC entry by entry after boot |

`verification/host_mutants/bt-intel.json` holds a mutant for each rule of
the loader (67), each killed by `intel::`:
`tools/nonos-host-mutants verification/host_mutants/bt-intel.json`.

The NBTC control port and the Intel loader's parsers are also fuzzed:
[`fuzz/`](fuzz/README.md) holds the `nbtc` and `intel_firmware` targets, run
nightly from `fuzz/targets.json`.

```
RUST_TEST_THREADS=1 cargo test --release --config profile.release.overflow-checks=true
```
