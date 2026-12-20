# capsule_driver_mpt: lifecycle and failures

This page covers what the driver keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

The driver keeps no block beyond the request it serves. The console names
each unit address, vendor, product and size, never its serial number.

## Runtime lifecycle

Claim, command bits, the register window, the DMA grant. Every interrupt
masked; the IOC ready (a message unit reset when it is not, up to 10 s);
IOC FACTS through the doorbell handshake (the start word, each message
dword acked, the reply sixteen bits per doorbell interrupt and one more to
end it): its request frame size checked against those of the SCSI request, its
device count, one bus; IOC INIT through the handshake (the host driver,
those devices on one bus, 128-byte reply frames, every high address half
zero, MPI 1.5) and the IOC operational; the eight reply frames handed to
the reply free FIFO; PORT ENABLE through the request FIFO. Then every
target the facts give: REPORT LUNS on LUN 0 (no device there costs that one
request), each listed LUN up to 7 probed through `nonos_scsi`. An IOC with
nothing behind it is given back and the driver leaves.

One request at a time: the frame (target, bus 0, the CDB up to 16 bytes,
96 bytes of sense and its buffer, a fresh context, the LUN in byte 1 of the
LUN field, the direction, the length, one simple 32-bit SGE ending buffer
and list, host to IOC for a write), posted to the request FIFO, then the
reply FIFO polled: 64 looks a yield apart, then a millisecond between
looks, up to 30 s. A context reply is a request that went well, all of
it; an address reply is read from its frame and the frame given back.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last; the IOC is reset on the way out. A missing bus, target or
device ends a command as no target; a busy IOC or a terminated task is
tried again (four sends at most, with unit attentions and BUSY status under
the same rule); any other IOC status fails it, as does a reply for a
context the driver did not send. A recovered error or an underrun is not an
error; the residual is the length less the transfer count. A request never
completed resets the IOC and brings it up again; one that does not come
back is given up on and every later request answers -5.

## Current implemented surface

- Up to 16 units: disks of 512 to 4096-byte blocks and CD/DVD drives, as
  `nonos_scsi` serves them.
