# nonos-install-mac: interfaces

This page is for someone scripting the installer, writing a release for
it, or reading what it leaves on a Mac. It lists what the installer takes,
what it runs, what it writes, and the formats it reads. File names are
under `tools/nonos-install-mac/src/`.

## Command line

    sudo nonos-install-mac prepare [--go-on-without-backup]
    sudo nonos-install-mac stage --from <https URL or directory> --sha256 <hex>
    sudo nonos-install-mac verify --from <https URL or directory> --sha256 <hex>
    sudo nonos-install-mac uninstall [--adopt-user-record]
    sudo nonos-install-mac partition --data-gb <GiB, 0 for none>

`partition` exists only in the partition build. `--dev-trust <dir>`
exists only in the development build. `--from` names a directory, or an
`https://` URL fetched with `curl --proto =https`; any other scheme is
refused (`cli.rs`).

| Exit status | Meaning |
|---|---|
| 0 | Done |
| 1 | Stopped: the last lines of the log say `stopped: <reason>`, and nothing after that step was done |
| 2 | Not started: usage, the log or the folder of the record could not be opened, or the trust given could not be read |

## What it runs

| Program | Commands | By |
|---|---|---|
| `diskutil` | `info -plist`, `list -plist`, `apfs list -plist`, `apfs listVolumeGroups -plist` | every command |
| `diskutil` | `apfs addVolume <container> APFS NONOS` | prepare |
| `diskutil` | `apfs unlockVolume <device>` (asks the person) | stage, for a FileVault data volume |
| `diskutil` | `apfs deleteVolumeGroup <group>`, `apfs deleteVolume <uuid>` | uninstall |
| `diskutil` | `apfs resizeContainer <store> <n>B`, `addPartition <after> %<type>% %noformat% <n>B`, `eraseVolume free free`; every size in bytes with its `B`, or `0` to grow back | partition, and uninstall in the partition build |
| `tmutil` | `latestbackup` | prepare, partition |
| `curl` | `--fail --silent --show-error --location --proto =https <url>` | stage, verify given a URL |

Every run is written to the log before its output is read (`mac.rs`).
`recovery.sh` runs `bputil -d -v`, `bputil -nc -v`, `kmutil configure-boot
-c <boot.bin> --raw --entry-point 2048 --lowest-virtual-address 0 -v
<volume>`, `diskutil info`, `diskutil mount` and `diskutil apfs
unlockVolume` in recoveryOS.

## What it writes

| Path | Mode, owner | What |
|---|---|---|
| `~/Library/Logs/nonos-install-mac.log` | 0644, the person | Every step and command |
| `~/Library/Application Support/NONOS/install-record.txt` | 0644, the person | The person copy of the record |
| `/private/var/db/nonos-install/install-record.txt` | 0600, root (folder 0700) | root copy of the record |
| `NONOS - Data/nonos-install/boot.bin` | 0644 | The verified first stage |
| `NONOS - Data/nonos-install/recovery.sh` | 0755 | The recoveryOS step |
| `NONOS - Data/nonos-install/install-record.txt` | 0644 | A copy of the record beside the stage |
| `NONOS - Data/nonos-install/recovery.log` | written by `recovery.sh` | the log of the recoveryOS step |

`~` is `/Users/$SUDO_USER` under sudo (`main.rs`). Folders the installer
makes in it are mode 0700 and those of the person.

## The install record

One line per entry, `key value`; any other line makes the record
unreadable (`record.rs`):

| Key | Value | Written by |
|---|---|---|
| `volume` | APFS volume UUID | prepare |
| `group` | APFS volume group UUID | stage |
| `store` | GPT partition UUID of macOS container physical store | partition, before the shrink |
| `store-size` | bytes, decimal | partition, before the shrink |
| `boot`, `data` | GPT partition UUID | partition, as each exists |

## boot.bin.sig

The hybrid signature bundle the kernel uses (`verify.rs`; made by
`sign-kernel --boot-object`):

| Bytes | Field |
|---|---|
| 0..8 | `NKRSIG2\0` |
| 8..40 | Ed25519 key id (BLAKE3 derive-key `NONOS:KEYID:ED25519:v1`) |
| 40..104 | Ed25519 signature |
| 104..136 | ML-DSA-65 key id (`NONOS:KEYID:MLDSA65:v1`) |
| 136.. | ML-DSA-65 signature |

Both sign `NONOS:APPLE:BOOT-OBJECT:v1\0`, then `boot.bin` length as a
little-endian u64, then its SHA-256 (`boot_object.rs`). A kernel
signature message is a different message, so it never admits a boot
object (`verify_tests.rs`).

## GPT partition types

| Type GUID | Partition |
|---|---|
| `E50AD0D6-B66B-4852-8A35-3EA49017E627` | NONOS boot area |
| `183E2CB4-0EF3-4FDC-81E1-328AE5BFE722` | NONOS data area |
