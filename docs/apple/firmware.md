# Firmware from the user macOS

Some devices on an Apple silicon Mac run only with firmware Apple ships in
macOS. The trackpad is the first: its multi-touch controller is sent a
firmware payload before it reports touches. NØNOS never ships or
redistributes Apple firmware. The design: the installer, running in the
macOS of the user on the same machine, reads the firmware from that macOS,
read only, and puts it behind the kernel in the boot object of NØNOS, with
a manifest; at boot the kernel sends a firmware file to a device only if the
manifest lists it with the size and SHA-256 the file has
([`firmware_manifest.rs:17`](../../src/arch/aarch64/apple/firmware_manifest.rs#L17 "firmware")). What is built is in the last section.

## Where the files are found

The Asahi installer way (AsahiLinux/asahi-installer at 0259acb983e7,
its `stub.py`, `collect_firmware`, and `asahi_firmware/multitouch.py`):

1. The macOS system boot caches (`bless2`) name its restore bundle
   (`RestoreBundlePath`) on the Preboot volume.
2. The build manifest of the bundle has one identity for this machine; its
   entries marked `IsFUDFirmware`, loaded by neither iBoot stage and
   ending `.im4p`, are the device firmware images.
3. On the M5 (MacBook Air, `Mac17,3`, target `j813`, macOS 26.6 build
   25G72) the image of the trackpad is the manifest `Multitouch` entry,
   `Firmware/J813_Multitouch.im4p`: marked `IsFUDFirmware`, loaded by
   neither iBoot stage. Inside it, the firmware is keyed by the device
   personality, `C1FD1,4` for this trackpad (the `multi-touch` of the ADT
   interface carries the same `hid-merge-personality`); a key beginning
   `C1FD` is a trackpad. Its payload is a property list, serialised into a
   `HIDF` file as `multitouch.py` does (`plist_to_bin_trackpad`).

Nothing else is read, and nothing on the macOS volumes is written.

## Which files

| File | From | Used by |
|---|---|---|
| `tpmtfw-j813.bin` | `J813_Multitouch.im4p`, its `C1FD1,4` payload | the interface of the trackpad on MTP ([input.md](input.md)) |

A `HIDF` file is five le32 words (magic `HIDF`, version 1, the header
length, the length of the payload, and the offset of the byte that names the
interface) and the payload. `firmware_hidf.rs` refuses a file shorter than
its header, of another magic or version, or whose payload or interface
byte lies past the file ([`payload`](../../src/arch/aarch64/apple/firmware_hidf.rs#L47 "payload"), [`MAGIC`](../../src/arch/aarch64/apple/firmware_hidf.rs#L27 "MAGIC")).

## The manifest

The manifest names every file taken:

```text
NONOS-FIRMWARE 1
macos <version> <build>
file <sha256, 64 lowercase hex> <size, decimal> <name>
```

One `file` line per file, at most 16. A name is `[a-z0-9._-]`, at most 64
bytes, and appears once. The whole manifest is at most 4 KiB
([`firmware_manifest_types.rs:20-22`](../../src/arch/aarch64/apple/firmware_manifest_types.rs#L20-L22 "MANIFEST_MAX")). [`Manifest::parse`](../../src/arch/aarch64/apple/firmware_manifest.rs#L46 "parse")
refuses a manifest out of form anywhere, whole, and
[`check`](../../src/arch/aarch64/apple/firmware_manifest.rs#L90 "check") a file not listed or of another size or hash.

## In the boot object

The first stage has no storage driver and reads no file system: all it has
is the object iBoot loaded for it. So the firmware goes there, after the
kernel and the boot evidence
([release-signing-evidence.md](release-signing-evidence.md)), as two blocks
of the same form, eight-aligned: 8 bytes of magic, the length as le64, the
bytes.

| Magic | Bytes | At most | Handoff module |
|---|---|---|---|
| `NONOSFWM` ([`MANIFEST`](../../nonos-apple-stage1/src/carry_firmware.rs#L30 "MANIFEST")) | the manifest | 4 KiB | 13 |
| `NONOSFWT` ([`TRACKPAD`](../../nonos-apple-stage1/src/carry_firmware.rs#L32 "TRACKPAD")) | `tpmtfw-j813.bin` | 1 MiB | 14 |

[`find`](../../nonos-apple-stage1/src/carry_firmware.rs#L44 "find") takes a block only if it is whole and below the top of what iBoot
loaded, and treats any other as not there: firmware never stops the boot. The
stage copies both clear of the kernel, keeps them out of the memory the
kernel may reuse, and says on the panel whether it found them. It checks
neither. macOS records the object, these blocks with it, in the boot policy
when `kmutil configure-boot` installs it, so they are put there before that,
and new firmware means installing the object again.

## At boot

The kernel looks for the manifest and the file among the modules of the
boot when the trackpad is ready to be loaded, and holds the file to
[`check`](../../src/arch/aarch64/apple/firmware_manifest.rs#L90 "check") first ([`image`](../../src/arch/aarch64/apple/pad_firmware.rs#L48 "image")). How it is loaded is in
[input-pad.md](input-pad.md).

| Case | What happens |
|---|---|
| Listed, size and hash match | the payload is sent to the device |
| Missing, unlisted, or size or hash differ | the trackpad stays off and a line says which file and why; the keyboard keeps working |
| No manifest, or one out of form | every device that needs firmware stays off, each with a line |

The manifest is to be measured into the boot log and the attestation
document, so what a machine ran its trackpad with can be shown.

## What is built, and what is not

| Part | State |
|---|---|
| The manifest form and the check of a file against it | `firmware_manifest.rs`, tested ([`firmware_tests.rs:31`](../../userland/apple_proofs/src/firmware_tests.rs#L31 "a_listed_file_of_its_size_and_hash_passes_and_nothing_else")) and fuzzed
([`firmware`](../../userland/apple_proofs/fuzz/fuzz_targets/firmware.rs#L20 "fuzz_target")) |
| The `HIDF` header and payload | `firmware_hidf.rs`, tested ([`firmware_tests.rs:86`](../../userland/apple_proofs/src/firmware_tests.rs#L86 "a_hidf_file_gives_its_payload_only_when_its_header_holds")) and fuzzed likewise |
| The installer step that reads the image and appends the two blocks | not yet; the image name and key are known (above) |
| The file held to the manifest before it is loaded | `pad_firmware.rs`, tested ([`pad_firmware_tests.rs:51`](../../userland/apple_proofs/src/pad_firmware_tests.rs#L51 "whatever_is_missing_or_wrong_is_said")) |
| The two blocks found and handed over at boot | `carry_firmware.rs`, tested ([`carry_firmware_tests.rs:40`](../../userland/apple_stage1_proofs/src/tests/carry_firmware_tests.rs#L40 "both_blocks_are_found_where_they_were_put")) and fuzzed ([`carry_firmware`](../../userland/apple_stage1_proofs/fuzz/fuzz_targets/carry_firmware.rs#L24 "fuzz_target")) |
| Measuring the manifest | not yet |
