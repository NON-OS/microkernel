# Firmware from the user macOS

Some devices on an Apple silicon Mac run only with firmware Apple ships in
macOS. The trackpad is the first: its multi-touch controller is sent a
firmware payload before it reports touches. NØNOS never ships or
redistributes Apple firmware. The design: the installer, running in the
macOS of the user on the same machine, reads the firmware from that macOS,
read only, and copies it into the boot partition of NØNOS beside a
manifest; at boot the kernel sends a firmware file to a device only if the
manifest lists it with the size and SHA-256 the file has
([`firmware_manifest.rs:17`](../../src/arch/aarch64/apple/firmware_manifest.rs#L17 "firmware")). Only the manifest and `HIDF` checks are built
(the last section).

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

`firmware.manifest`, in the boot partition `firmware/` directory beside
the files:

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

## At boot

Not built yet: the table is what the boot step is to do, with
[`check`](../../src/arch/aarch64/apple/firmware_manifest.rs#L90 "check") as its test of each file.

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
([`firmware`](../../userland/apple_proofs/fuzz/fuzz_targets/firmware.rs#L20 "fuzz_target")); nothing outside the file calls it yet |
| The `HIDF` header and payload | `firmware_hidf.rs`, tested ([`firmware_tests.rs:86`](../../userland/apple_proofs/src/firmware_tests.rs#L86 "a_hidf_file_gives_its_payload_only_when_its_header_holds")) and fuzzed likewise |
| The installer step that reads the image and writes the file and manifest | not yet; the image name and key are known (above) |
| Reading the manifest and files from the boot partition at boot, and measuring the manifest | not yet |
