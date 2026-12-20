# capsule_driver_smbus: runtime

This page covers what is implemented today, the wire format, the state the driver owns, its operating rules, what it keeps, its runtime lifecycle and its failure model.

## Current implemented surface

- Quick, byte, byte data, word data and block (through the 32-byte buffer)
  transfers, each planned from the request (`xfer/plan.rs`): a busy host
  refused, the flags a transfer left cleared first, a 200 ms bounded wait
  polled 1 ms apart (SMBus 2.0 clock-stretch and timeout limits with
  room), a kill on timeout, and the INUSE semaphore given back to firmware
  and ACPI after every transfer.
- At start, a read of byte 2 of each SPD device at 0x50 to 0x57, logged as
  "byte 2": the DRAM type on a DDR3 or DDR4 EEPROM, but on DDR5 the SPD
  hub register MR2, its device revision, so the line does not name it.

## Wire format

A 20-byte header (magic, version, op, flags, reserved, request id, payload
length), then a 4-byte status and the payload of the op.

## State ownership

The capsule owns the claim and the port grant. Devices on the bus own their
own state; the driver keeps none of it.

## Operating rules

No port outside the granted BAR. The semaphore is released after every
transfer, failed ones included, so the SMI handlers of firmware can use the host.

## Privacy and persistence

Transfers pass through without being kept or logged; the start SPD line
logs only each module byte 2.

## Runtime lifecycle

Spawned once, where the inventory saw the host. With no host it logs one line and exits `EXIT_ABSENT` (2) before
claiming anything; a failed bring-up is retried on the shared bounded
schedule and ends in `EXIT_GAVE_UP` (6). Once up it waits in the kernel for
each request.

## Failure model

The failure of a transfer is its reply; the host stays served. I/O decode left off
by firmware, a refused HOSTC write or a refused grant fails the bring-up
attempt, which puts HOSTC back if it was changed and releases the claim.
