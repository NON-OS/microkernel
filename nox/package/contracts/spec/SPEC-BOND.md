# NoxMachineBond specification

A machine is keyed by `machineId = keccak256(MACHINE_TAG, ekHash)`. Its
status is one of None, Active, Exiting, Closed or Slashed. `isActive` is
true only for an Active machine whose current release is published and not
revoked; only such a machine can take a lock.

## Parts

- [Registration, reattestation, bond size, warm-up, exit and locks](SPEC-BOND-REGISTRATION.md)
- [Slash, forfeit, jury seats and releases](SPEC-BOND-SLASH.md)
