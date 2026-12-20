# capsule_driver_buslogic: lifecycle, failures and the implemented surface

How `capsule_driver_buslogic` starts, serves and fails, and what it implements today; part of [capsule_driver_buslogic](../README.md).

## Runtime lifecycle

Claim, command bits, the port grant, the DMA grant. A hard reset, its
diagnostics awaited (up to 10 s), the adapter ready and asking for
mailboxes; DISABLE HOST ADAPTER INTERRUPT (an adapter without it is left to
Interrupt Disable); INQUIRE CONFIGURATION for the SCSI ID of the adapter;
INITIALIZE EXTENDED MAILBOX with one 32-bit pair at the start of the grant,
which the adapter must take. Each command goes byte by byte through the
command register, its reply bytes read back, its completion awaited and the
interrupt it latched cleared. Then targets 0 to 15 but the adapter:
REPORT LUNS on LUN 0 (a selection timeout costs that one request), each
listed LUN up to 7 probed through `nonos_scsi`. An adapter with nothing on
it is given back and the driver leaves.

One request at a time: the CCB (an initiator CCB that reports its residual,
the checked direction, the CDB up to 12 bytes, the data buffer and its
length or none, the sense buffer, the target and LUN), its address in the
outgoing mailbox and then the start action, START MAILBOX COMMAND, then the
incoming mailbox polled: 64 looks a yield apart, then a millisecond between
looks, up to 30 s.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last; the adapter is reset on the way out. A selection timeout ends a
command as no target; an unexpected bus free or a bus reset is tried again,
as is an aborted CCB (four sends at most, with unit attentions and BUSY
status under the same rule); any other adapter status fails it, as does a
completion for a CCB the driver did not send. A data underrun is a residual,
not an error. A request never completed resets the adapter and gives it its
mailboxes again; one that does not take them is given up on and every later
request answers -5.

## Current implemented surface

- Up to 16 units: disks of 512 to 4096-byte blocks up to 2^32 blocks (a
  CCB carries at most a 12-byte CDB, so READ CAPACITY (16) and READ (16)
  cannot be sent), and CD/DVD drives.
