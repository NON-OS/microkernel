# Proposal: spare-slot updates

Status: proposal. Nothing here is built. It sets out what the self-update
gate in [release 0.9.4](../roadmap/os.md#installer-and-self-update) needs
from each part of the system, so the owners can agree on it before code
lands.

## What the gate asks

A machine fetches a new release over Tor or Nym. It checks the receipt, the
owner signature and the rollback floor, and installs the release to a
spare slot. It boots the spare slot. When the new image fails its boot
test, the machine goes back to the slot it came from, with no person
needed.

## What exists

- **Reproducible builds.** `ci-reproducible` builds the artifacts on two
  machines with no shared cache, and `nonos-verify reproducible` fails
  unless both name the same bytes. The sealed image is not compared,
  because sealing draws fresh randomness.
- **One slot.** The loader reads `\EFI\nonos\kernel.bin`, or `\kernel.bin`,
  from the EFI partition (`nonos-bootloader/src/loader/file/load.rs`).
  Nothing names a second kernel.
- **An in-place update.** the update of the installer rewrites the boot partition
  and the store in a set order, and keeps the data volume
  ([Update](../install/update.md)). It is run from a stick, by a person, and
  it has no way back.
- **The rollback floor.** The loader raises the TPM floor to the index of
  each kernel it verifies, and refuses a kernel below it.

## What has to change

### Disk (installer)

Two boot slots on the EFI partition, `\EFI\nonos\a\` and `\EFI\nonos\b\`,
each holding a kernel and its store image. Next to them goes a slot record,
`\EFI\nonos\slot`, which names three things:

- the slot to boot;
- the number of tries left on it;
- whether that slot has passed its boot test.

An install writes slot `a` and a record that says `a`, confirmed. An install
over a disk that has slots keeps the layout. One open question below is
whether the EFI partition grows, because the partition of the today holds only one
release.

### Loader (bootloader owner)

At each boot the loader reads the record:

- **The record names a confirmed slot.** The loader boots it, as today.
- **It names an unconfirmed slot with tries left.** The loader takes one try
  off, writes the record back, then boots that slot.
- **It names an unconfirmed slot with no tries left.** The loader writes the
  other slot into the record as confirmed, and boots that one. This is the
  rollback.

The kernel of every slot is verified as kernels are verified today, and is held
to the floor. The record decides which verified kernel boots. It never
decides whether an unverified one may boot.

### The update command

`nonos update` runs on the trusted console path, under the person standing
consent. In order, it:

1. Fetches the release through net.sockets' mixnet kind, or through Tor. It
   never fetches directly.
2. Checks the receipt, the release signer signature and the version against the TPM
   floor. If any check fails, it stops and says which one.
3. Writes the spare slot, reads it back, and only then writes the record:
   the spare slot, one try, unconfirmed.
4. Restarts.

### The boot test (kernel)

Once selftest passes on the new slot, the kernel marks the slot confirmed in
the record. A boot that dies before then leaves the record unconfirmed, and
the next pass rolls back of the loader.

### Proofs

The gate asks for a theorem each on the install, verify and rollback rules,
over extracted code. These are pure functions over the record:

- **Install.** It writes the record only after the slot reads back whole.
- **Verify.** No path boots a kernel the loader did not verify, or one below
  the floor.
- **Rollback.** An unconfirmed slot is booted at most as many times as its
  tries, and then never again until a new install.

## Open questions

1. **Loader ownership.** The loader change touches the measured bootloader.
   Its hash is in PCR 4, under which data volumes are keyed to the
   release-approved chain. Who owns that change, and how is the handover
   carried for the first boot after it?
2. **Partition size.** Does the EFI partition grow to hold two releases? Or
   does each slot hold only the kernel, with one store shared, which would
   mean the store has to be readable by both releases?
3. **Where the record lives.** Is it a file on the EFI partition, written
   through FAT? Or is it a UEFI variable, as the boot entries of the loader are
   (`nonos-bootloader/src/boot_entry/vars.rs`)? It cannot be a field the
   kernel writes and the loader only reads, as the floor shadow is in the
   the key header of data volume (`loader/file/floor_shadow.rs`): the loader
   takes a try off before it boots, so it must write the record itself.
4. **The handover for an unattended update.** A TPM-keyed data volume opens
   under the new release only after "Prepare this computer for an update".
   An update with no person present has to make that handover itself, on the
   console path where the person gave standing consent.
