# capsule_driver_vmxnet3: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

Claim, map BAR0 and BAR1, take the three grants; select revision 1 and UPT 1
(VRRS, UVRS); RESET_DEV; draw the station address; clear both queues and hand
31 of 32 ring 0 descriptors over (ring 1 stays empty: no frame outgrows a
2 KiB head buffer); write DriverShared and the queue table; set MACL/MACH and
DSAL/DSAH; ACTIVATE_DEV, whose answer in CMD must be 0; mask interrupt 0;
write RXPROD; UPDATE_RX_MODE, UPDATE_VLAN_FILTERS, UPDATE_MAC_FILTERS; serve.
Teardown is QUIESCE_DEV, RESET_DEV and a cleared shared address before the
first grant goes back.

## Failure model

A host without revision 1, no entropy, or a refused activation fails the
attempt with a named reason; the device is quiesced and reset, the shared
address cleared, and every grant and the claim go back, last taken first.
Bring-up is tried a bounded number of times (`nonos_libc::bring_up`): exit 2
with no vmxnet3 present, 6 when one never comes up. No wait loops: every
command answers synchronously.

## Current implemented surface

- Revision 1, one transmit and one receive queue, 32 slots each, 2 KiB
  buffers, generation-bit ownership on every ring.
- Unicast to the drawn address and broadcast; VLAN 0 (untagged) only.
- No checksum offload, LRO, VLAN stripping or RSS: frames arrive as they were
  on the wire.

## Wire format

`NNET` header, version `1`, 20-byte envelope, payload length exactly matching
the message. Replies start with a status word: `-22` bad request, `-90` size
mismatch, `-11` nothing received or no free transmit slot, `-5` a stopped
queue.

## State ownership

The capsule owns the control grant, both pools, the register grants and the
station address. `net.core` and `net.l2` own Ethernet and ARP.

## Operating rules

- The generation bit is written last on every descriptor, after a release
  fence; a completion is read only after its generation bit matches.
- A receive completion for any slot but the next expected is ignored.
- Never ask the device for its permanent address.
