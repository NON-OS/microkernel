# capsule_driver_netvsc: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

Network on a Hyper-V Generation 2 guest (and Azure): a DHCP lease and
traffic through net.core, on the drawn address where MAC spoofing is on and
on the host-assigned one, said so, where it is off.

## Release evidence

`netvsc_proofs` runs the shipping source against a Hyper-V network host
model: `nonos_vmbus` host model for the GPADLs, the open and the close,
and a network VSP written from the netvsp of OpenVMM (the host side Microsoft
publishes), each behaviour cited to its line; past it, a switch that drops a
spoofed source unless MAC spoofing is on, and a DHCP server. It covers the
start in the order of netvsp and every version fallback with its NDIS version,
frames both ways, every receive range given back, a range past the buffer,
sections held by the host, the link indications, a broken ring, the
messages byte by byte, the DISCOVER against the egress rules, and the
station address: kept where the host carries it, refused at once, and
fallen back only after the whole bounded wait. QEMU has no network VSP, so
a boot is on Hyper-V, and those of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_netvsc` keys); the
  capsule is in no release profile until then.
- `netvsc_proofs` and `nonos_vmbus` tests pass.
- A Hyper-V Generation 2 guest gets a DHCP lease through it, with MAC
  spoofing on (the drawn address) and off (the fallback, and its line).

## Explicit non-goals today

No sub-channels or receive-side scaling, no checksum or segmentation
offload, no VLAN, no SR-IOV data path switch, no interrupts.

## Verification

- Build: `make -B nonos-mk-driver-netvsc`
- Proofs: `cd userland/netvsc_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
