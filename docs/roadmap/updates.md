# Updates and recovery

How a NØNOS machine is installed, updated, rolled back, migrated and
recovered. Rows O-I1 to O-I11 in
[the release rows](../release/0.9.4/os-apps.md).

## Install

The installer writes NØNOS beside Windows or in its place on x86-64 laptops,
and beside macOS on the Apple M5 ([apple.md](apple.md)). The disk is
encrypted from the first write with keys sealed to the TPM. The target is
under 10 minutes from boot of the installer to the first desktop.

## Two slots

A machine holds two system slots. The running slot is never written. An
update goes to the other slot; the next boot tries it once:

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
    Running --> Staged: signed image verified, written to the spare slot
    Staged --> Trial: next boot
    Trial --> Running: desktop reached, health checks pass
    Trial --> Rolledback: boot fails or health check fails
    Rolledback --> Running: previous slot booted, failure recorded locally
```

## Where an update comes from

An update is a content-addressed image or a delta against the running image,
signed by the release signer. It is fetched over Tor or Nym from any mirror
or peer ([decentralisation.md](decentralisation.md)). The machine checks the
signature, the digest of the full image the delta produces, and the rollback
floor, which refuses any image older than the floor
([rollback.md](../apple/rollback.md) for the M5; the TPM counter on x86-64).
No update is fetched until the user says yes.

## Reproducible builds

Every release image is rebuilt by a second machine from the tagged source,
and the two digests must match before the release signer signs (SC-4).

## Migration, uninstall, recovery

- Migration: a newer version reads the data formats of the older version and
  converts them in the trial boot; a rollback restores the older copy.
- Uninstall removes only the volumes and boot entries of NØNOS itself, leaving the
  other system booting with its data intact.
- Recovery: a boot menu entry starts a minimal recovery system from the
  spare slot: roll back, restore from backup, or reinstall.
- Restore to a new machine from an encrypted backup, with the
  recovery words of the user.
