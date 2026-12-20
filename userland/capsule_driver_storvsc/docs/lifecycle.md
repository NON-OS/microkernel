# capsule_driver_storvsc: lifecycle and failures

This page covers how the capsule starts, runs and stops, how it fails and what
it implements today.

## Runtime lifecycle

Claim, the DMA grant, both rings' headers set empty (pending_send_sz
honoured), the GPADL over the 64 ring pages and its answer, OPENCHANNEL
naming the host ring 32 pages in and its answer; a step that fails undoes
the ones before it (`nonos_vmbus::open`). Then the start of the protocol, as
Linux `storvsc_channel_init`: BEGIN_INITIALIZATION, QUERY_PROTOCOL_VERSION
for WIN10 (6.2) then WIN8.1 (6.0), QUERY_PROPERTIES for the host largest
transfer (the buffer is held to it, in whole pages), END_INITIALIZATION;
each in band on the id of the start, 10 s each. One channel: no
sub-channels. Then targets 0 and 1: REPORT LUNS on LUN 0, each listed LUN
up to 254 probed through `nonos_scsi`. A controller with nothing on it is
closed and given back, and the driver leaves.

One request at a time: EXECUTE_SRB as Linux `storvsc_queuecommand` fills
it (the 52-byte request, sense of 20 bytes, untagged simple queueing,
synchronous transfer off, 60 s for the host), sent in band when no data
moves and as a GPA-direct packet naming the pages of the buffer when it does;
then the ring of the host polled for the completion with the request id: 64
looks a yield apart, then a millisecond between looks, up to 30 s.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last. A completion is read as Linux reads it: success and a short
transfer say how much moved, never more than asked; a CHECK CONDITION
brings its sense; an invalid LUN or a selection timeout is no target; a
bus reset or an abort is tried again; a host timeout is a timeout; any
other failure fails the command, but those of TEST UNIT READY, whose status byte
the layer above reads. INQUIRY and MODE SENSE, which Hyper-V answers
wrongly, count as success with what moved (`storvsc_host_mishandles_cmd`).
A completion for another id is dropped; a packet the host sends of its own
accord (a bus enumerated, a device removed) is noted, and one too long to
be an answer is skipped. The clock is read before every packet, so a host
that keeps its ring full of other packets cannot hold a wait past its
deadline. A request never completed resets the bus, which
the host answers once nothing is out; a host that does not answer that,
or a ring whose index the host put out of bounds, is given up on and every
later request answers -5.

When the driver leaves, it closes the channel and tears the GPADL down. A
host that does not confirm the pages gone leaves them to the kernel, which
keeps them until it does.

## Current implemented surface

- Up to 16 units: disks of 512 to 4096-byte blocks and CD/DVD drives, as
  `nonos_scsi` serves them, on Hyper-V SCSI controller.
