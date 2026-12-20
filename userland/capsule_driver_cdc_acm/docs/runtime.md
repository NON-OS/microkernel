# capsule_driver_cdc_acm: runtime

This page covers what is implemented today, the state the driver owns, its operating rules, what it keeps, its runtime lifecycle and its failure model.

## Current implemented surface

- One ACM function: a communications interface (class 2, subclass 2) whose
  Union names a data interface with a bulk pair. The ACM functional
  the capabilities of the descriptor decide which requests are sent.
- 115200 8N1 set at bind where the device takes a line coding.
- SERIAL_STATE from the interrupt IN endpoint where it has one.

## State ownership

The capsule owns the slot of the device from bind until it leaves, the holder,
the read buffer (16 KiB) and the last line state.

## Operating rules

One holder at a time. Nothing is read from the device while no one holds
the line, and no read is armed that would not fit whole, so a slow client
leaves bytes in the device (which holds them off) rather than losing them
here. DTR is down until OPEN, so a modem does not answer before someone
listens, and dropped at CLOSE, so it hangs up.

## Privacy and persistence

What was read is kept only for the holder, at most 16 KiB, and forgotten
at OPEN, CLOSE, a holder gone or the device gone. Nothing is written
anywhere.

## Runtime lifecycle

Spawned once, after the USB hosts and usb_hub0. It looks for a line every
second until one binds. While the line is held it looks at the device
every 5 ms between requests; otherwise it waits in the kernel.

## Failure model

A device whose bulk pipes, configuration or line coding is refused is not
bound and is tried again. A refused notification endpoint leaves the line
working without DCD, DSR or errors. A halted bulk IN pipe is cleared. A
holder the kernel says is gone is let go within a second. A device that
leaves its port is given back and its holder let go.
