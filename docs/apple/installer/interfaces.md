# nonos-install-mac: interfaces

This page is for someone scripting the installer, writing a release for
it, or reading what it leaves on a Mac. It lists what the installer takes,
what it runs, what it writes, and the formats it reads. File names are
under `tools/nonos-install-mac/src/`.

## Command line

    sudo nonos-install-mac prepare [--go-on-without-backup]
    sudo nonos-install-mac stage --from <https URL or directory> --sha256 <hex> [--trackpad-firmware]
    sudo nonos-install-mac verify --from <https URL or directory> --sha256 <hex>
    sudo nonos-install-mac uninstall [--adopt-user-record]
    sudo nonos-install-mac partition

The usage is [`main.rs:5-9`](../../../tools/nonos-install-mac/src/main.rs#L5-L9 "prepare").

`partition` exists only in the partition build. `--dev-trust <dir>`
exists only in the development build. `--from` names a directory, or an
`https://` URL fetched with `curl --proto =https`; any other scheme is
refused ([`cli.rs:17-25`](../../../tools/nonos-install-mac/src/cli.rs#L17-L25 "https")).

| Exit status | Meaning |
|---|---|
| 0 | Done |
| 1 | Stopped: the last lines of the log say `stopped: <reason>`, and nothing after that step was done ([`main.rs:171`](../../../tools/nonos-install-mac/src/main.rs#L171 "stopped")) |
| 2 | Not started: usage, the log or the folder of the record could not be opened, or the trust given could not be read ([`main.rs:111`](../../../tools/nonos-install-mac/src/main.rs#L111 "exit")) |

## What it runs

| Program | Commands | By |
|---|---|---|
| `diskutil` | `info -plist`, `apfs list -plist`, `apfs listVolumeGroups -plist` | every command but verify |
| `diskutil` | `list -plist` | partition, uninstall in the partition build, `--adopt-user-record` |
| `diskutil` | `apfs addVolume <container> APFS NONOS` | prepare |
| `diskutil` | `apfs unlockVolume <device>` (asks the person) | stage, for a data volume not mounted; `mount <device>` if that fails |
| `diskutil` | `apfs deleteVolumeGroup <group>`, `apfs deleteVolume <uuid>` ([`flow_uninstall.rs:38`](../../../tools/nonos-install-mac/src/flow_uninstall.rs#L38 "deleteVolumeGroup")) | uninstall |
| `diskutil` | `apfs resizeContainer <store> <n>B`, `addPartition <after> %<type>% %noformat% <n>B`, `eraseVolume free free`; every size in bytes with its `B`, or `0` to grow back | partition, and uninstall in the partition build |
| `diskutil`, `sysctl` | `info -plist` of the Preboot volume, `-n hw.model` | stage given `--trackpad-firmware`, which then reads three files of macOS ([`flow_firmware.rs`](../../../tools/nonos-install-mac/src/flow_firmware.rs#L44 "take")) |
| `sysctl` | `-n machdep.cpu.brand_string` | stage |
| `tmutil` | `latestbackup` | prepare, partition |
| `tmutil`, `pmset` | `status`, `-g batt` ([`preflight.rs`](../../../tools/nonos-install-mac/src/preflight.rs#L28 "pmset")) | partition |
| `curl` | `--fail --silent --show-error --location --proto =https <url>` | stage, verify given a URL |

Every run is written to the log before its output is read ([`mac.rs:82`](../../../tools/nonos-install-mac/src/mac.rs#L82 "log")).
`recovery.sh` runs `bputil -d -v`, `bputil -nc -v`, `kmutil configure-boot
-c <boot.bin> --raw --entry-point 2048 --lowest-virtual-address 0 -v
<volume>` (on M4-class and later `-c <stage1.macho> --compress -v
<volume>`), `diskutil info`, `diskutil mount` and `diskutil apfs
unlockVolume` in recoveryOS.

## What it writes

| Path | Mode, owner | What |
|---|---|---|
| `~/Library/Logs/nonos-install-mac.log` | 0644, the person | Every step and command |
| `~/Library/Application Support/NONOS/install-record.txt` | 0644, the person | The copy of the person of the record |
| `/private/var/db/nonos-install/install-record.txt` | 0600, root (folder 0700) | root copy of the record |
| `NONOS - Data/nonos-install/boot.bin` | 0644 | The verified first stage |
| `NONOS - Data/nonos-install/stage1.macho` | 0644 | On M4-class and later, the object `kmutil` takes: `boot.bin`, and the trackpad firmware behind it when asked for |
| `NONOS - Data/nonos-install/recovery.sh` | 0755 | The recoveryOS step |
| `NONOS - Data/nonos-install/install-record.txt` | 0644 | A copy of the record beside the stage |
| `NONOS - Data/nonos-install/recovery.log` | written by `recovery.sh` | the log of the recoveryOS step |

`~` is `/Users/$SUDO_USER` under sudo ([`main.rs:94`](../../../tools/nonos-install-mac/src/main.rs#L94 "SUDO_USER")). Folders the installer
makes in it are mode 0700 and those of the person.

## The install record

One line per entry, `key value`; any other line makes the record
unreadable ([`tools/nonos-install-mac/src/record.rs:60`](../../../tools/nonos-install-mac/src/record.rs#L60 "parse")):

| Key | Value | Written by |
|---|---|---|
| `volume` | APFS volume UUID | prepare |
| `group` | APFS volume group UUID | stage |
| `store` | GPT partition UUID of macOS container physical store | partition, before the shrink |
| `store-size` | bytes, decimal | partition, before the shrink |
| `boot`, `packages` (the store), `plan`, `data` | GPT partition UUID | partition, as each exists |

## boot.bin.sig

The hybrid signature bundle the kernel uses ([`verify.rs:19`](../../../tools/nonos-install-mac/src/verify.rs#L19 "BUNDLE_MAGIC"); made by
`sign-kernel --boot-object`):

| Bytes | Field |
|---|---|
| 0..8 | `NKRSIG2\0` |
| 8..40 | Ed25519 key id (BLAKE3 derive-key `NONOS:KEYID:ED25519:v1`) |
| 40..104 | Ed25519 signature |
| 104..136 | ML-DSA-65 key id (`NONOS:KEYID:MLDSA65:v1`, [`verify.rs:40`](../../../tools/nonos-install-mac/src/verify.rs#L40 "MLDSA65")) |
| 136.. | ML-DSA-65 signature |

Both sign `NONOS:APPLE:BOOT-OBJECT:v1\0`, then `boot.bin` length as a
little-endian u64, then its SHA-256 ([`boot_object.rs:13`](../../../tools/nonos-install-mac/src/boot_object.rs#L13 "message")). A kernel
signature message is a different message, so it never admits a boot
object ([`verify_tests.rs:114`](../../../tools/nonos-install-mac/src/tests/verify_tests.rs#L114 "a_kernel_signature_message_is_not_a_boot_object_message")).

## GPT partition types

| Type GUID | Partition |
|---|---|
| `E50AD0D6-B66B-4852-8A35-3EA49017E627` | NONOS boot area ([`area.rs:31`](../../../tools/nonos-install-mac/src/area.rs#L31 "Boot")) |
| `94FB361A-D500-4798-936B-06EB4685AA8F` | NONOS store ([`area.rs:32`](../../../tools/nonos-install-mac/src/area.rs#L32 "Store")) |
| `6F5AE6D3-8FE5-4836-BA18-819E9FACC900` | NONOS plan and key header ([`area.rs:33`](../../../tools/nonos-install-mac/src/area.rs#L33 "Plan")) |
| `2FB2309E-8C9C-4DE4-A941-0161EB222B66` | NONOS data area ([`area.rs:34`](../../../tools/nonos-install-mac/src/area.rs#L34 "Data")) |
| `183E2CB4-0EF3-4FDC-81E1-328AE5BFE722` | the one data area of an earlier build, removed and never added ([`OLD_DATA_TYPE`](../../../tools/nonos-install-mac/src/area.rs#L25 "OLD_DATA_TYPE")) |
