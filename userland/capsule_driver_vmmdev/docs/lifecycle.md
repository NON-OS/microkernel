# capsule_driver_vmmdev: lifecycle, wire and release

This page covers how the capsule starts, runs and stops, how it fails, what it
implements today, the wire format, the state it owns, its operating rules, its
release target, the release evidence and the release checklist.

## Runtime lifecycle

Claim and grants; the event page checked to be VMMDevMemory (version 1,
size at least 32 and within BAR1); the version of the host asked (a host that
does not answer is no VMMDev); the guest info; the event filter set to the
the position event of mouse alone; every capability cleared; events already
pending cleared; mouse integration turned on last. Then poll: when the page
flags events they are acknowledged, and a position event is followed by a
mouse status read and a post.

## Failure model

Every bring-up step names its failure and gives back the request page, the
event page, the port grant and the claim, newest first. Integration is
turned on last because the host then stops moving the PS/2 pointer: a
bring-up that failed after it would leave the guest without one. A
request the host refuses at runtime is skipped; the next event carries the
position anew. Bring-up is tried a bounded number of times
(`nonos_libc::start_driver`).

If the capsule dies once integration is on, nothing turns it off. The
the exit path of broker runs no driver code: it stops Bus Master and resets the
function only by an FLR (`src/hardware/broker/claim/exit.rs`,
`reset_rule.rs`), which VMMDev does not offer, and a PCI reset is not the
VMMDev reset that clears the mouse status. The host goes on sending
absolute positions nobody reads, and the PS/2 pointer stays still until
the VM is reset or the driver comes up again. The kernel has no hook that
undoes the mode of a device at the death of a capsule; this is a known limitation.

## Current implemented surface

- Absolute pointer position from the host, with buttons and wheel left to
  the PS/2 mouse, which VirtualBox keeps feeding them.

## Wire format

VMMDev requests: a 24-byte header (size, version 0x10001, type, status,
reserved, requestor) and the body, at the start of the request page; the
page 32-bit bus address written to the request port carries it out.

## State ownership

The capsule owns the device and the request page. The input router owns
where the cursor is drawn.

## Operating rules

- Ask for no event and offer no capability beyond those of the mouse.
- Turn integration on last, and only once everything else is through.
- Never connect to an HGCM service.

## Release target

The pointer follows the host in VirtualBox without a capture.

## Release evidence

`vmmdev_proofs` runs the shipping source against a model of VMMDev that
checks every request header and exact size and refuses all but the host
version before the guest info: the grant order, the introduction and its
order, every refusal and what it gives back, integration never turned on
after a failure, positions scaled and posted once, filtered events never
flagged, and integration off. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_vmmdev` keys).
- `vmmdev_proofs` passes.
- VirtualBox with mouse integration: the pointer follows the host without
  a capture, and clicks land under it.
