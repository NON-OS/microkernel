# nonos_drives

The logic of the drive service: a USB stick someone plugged in, looked for,
looked at, shown to Files in words, and ejected so that what was written
reaches it before it is pulled. A `no_std` library over the `Stick` trait,
which stands for the kernel's calls for the stick, so the same rules run in
the capsule and in the host tests.

## How it works

- `Watch::tick` asks the kernel twice a second what it serves. A stick that
  appears, or whose generation or size says it is another medium, is looked
  at once (`nonos_foreign_fs::look`) and shown by its label and size. One in
  use is not read again by the watch
  ([`src/watch.rs:75-100`](src/watch.rs#L75-L100 "tick")).
- What may be done to it is decided there, once
  ([`src/access.rs:52-60`](src/access.rs#L52-L60 "access")):
  - written, when its format is written here and the kernel grants this
    service writes;
  - read only, for NTFS, when the kernel grants no writes, or when the
    read through a FAT or exFAT volume its look makes finds damage a write
    would make worse (`nonos_foreign_fs::check`);
  - not opened and never written, when no format is read here or its
    volume does not read.
- A write names the generation it was decided under, and the kernel refuses
  it under any other, so a stick put in place of the one shown is never
  written ([`src/stick.rs:81-88`](src/stick.rs#L81-L88 "write")).
- `eject` stops every write first. A stick written to this boot has its own
  cache put on its medium, and only then is it safe to remove; a flush
  that fails keeps writes stopped and lets Eject be chosen again
  ([`src/eject.rs:35-43`](src/eject.rs#L35-L43 "eject")). An ejected stick
  stays "safe to remove" until it is pulled.
- `words` gives what Files says: the label, or "USB drive"; the size as the
  box counts it with the format, "16 GB · FAT32"; and a line when it is
  not opened, opened read only, or ejected
  ([`src/words.rs:52-79`](src/words.rs#L52-L79 "note")).

- `wire` is what the drive service is asked over IPC and answers: the
  card Files draws, in words already chosen here, so Files keeps no rule of
  its own about sticks. Op 1 asks for the card, op 2 ejects and answers the
  card after ([`src/wire.rs`](src/wire.rs)).

## What a person sees

| The stick | Files says |
|---|---|
| FAT, exFAT or ext4, with writes granted | its name and size, nothing more |
| any readable one, without writes granted | "Writing to USB drives isn't available yet, so this drive opens read-only" |
| NTFS | "NTFS drives open read-only" |
| a FAT or exFAT volume damaged deeper down: two files on the same space, a folder inside itself, a file cut short | "This drive is damaged: (what). It opens read-only, so nothing on it is changed; repair it on another computer", the damage said as "two of its files use the same space", "a folder on it contains itself" or "a file or folder on it is cut short" |
| a format not read here | "NONOS can't read this drive's format, so nothing on it is changed" |
| a volume whose boot sector or tables do not add up (a table shorter than its clusters, a drive shorter than its volume) | "This drive can't be read (the reason), so nothing on it is changed" |
| no read granted to the service | "USB drives can't be opened on this build yet" |
| ejected | "Safe to remove" and its name |
| ejected, but the flush failed | its name, then "could not finish writing. Keep it plugged in and choose Eject again" |

## Limits

- The kernel grants no right to a stick yet. Until it does, the capsule's
  `Stick` is refused and Files shows the line for that.
- One stick at a time, as driver.usb_msc0 serves one device.

## Check it yourself

```sh
cd userland/nonos_drives
cargo +nightly-2026-01-16 test
```

The tests use the images of `nonos_foreign_fs`
([its testimages page](../nonos_foreign_fs/testimages/README.md)), served by
a fake stick with a cache of its own (`tests/common/fake.rs`).
`tests/unreadable.rs` hands the stick the damaged drives that
`nonos_foreign_fs` builds to mislead a reader
(`../nonos_foreign_fs/tests/common/hostile.rs`): each damaged where the
first look reads is shown as "This drive can't be read" and never
written, and one damaged only in a folder or a file opens as any other.
