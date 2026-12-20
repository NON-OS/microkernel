# capsule_driver_vmmouse: release and verification

This page covers the release target, the release evidence and checklist, and how the capsule is verified.

## Release target

The pointer follows the host in VMware Workstation, Fusion and ESXi, and
in QEMU default `pc` and `q35` machines, without a capture.

## Release evidence

`vmmouse_proofs` runs the shipping source against a model of QEMU
vmmouse behind the kernel allowlist of backdoor calls (included by
path). It checks:
- the bring-up calls in order;
- every host refused, and a port that does not answer;
- a vmport with no pointer, a wrong identity, a pointer that queues
  nothing or stays in error, and one left on with packets queued;
- positions scaled and posted once, and again after motion;
- buttons, the wheel sign, relative motion, and a position past the grid;
- the bound on one look;
- a lost pointer brought back, and one that stays lost;
- the console lines.

A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_vmmouse` keys).
- `vmmouse_proofs` passes.
- VMware or QEMU (`-machine pc`, vmport on): the pointer follows the host
  without a capture, and clicks and the wheel land under it.

## Verification

- Build: `make -B nonos-mk-driver-vmmouse`
- Proofs: `cd userland/vmmouse_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
