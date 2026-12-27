# capsule_driver_i2c_hid: contract

What the capsule may call, what it answers, and what it keeps. The summary is
in [README.md](README.md).

## Microkernel contract

The manifest grants `IPC`, `Memory` and `InputSource`:

```text
CAPSULE_REQUIRED_CAPS = 0x200018
CAPSULE_OPTIONAL_CAPS = 0x100
```

The optional bit is `Debug`, which only a `capsule-serial-debug` build grants.
`InputSource` admits `MkInputEventPost`. The consumer gate of the kernel for
`MkInputEventDrain` and `MkInputEventWait` also accepts `InputSource`, so this
capsule could drain the keystroke ring as `input_router` does; nothing in its
code calls those.

The capsule resolves `driver.i2c_pci0` with `MkServiceLookup`, sends bounded IPC
requests with `MkIpcSend`, receives replies with `MkIpcRecv`, and serves callers
with `MkIpcRecvFrom` plus `MkIpcSendToPid`. The kernel runs the image twice,
as `driver.i2c_hid0` and `driver.i2c_hid1`, each instance driving one device so
a touchpad and an I2C keyboard are each driven by a process that reaches its
own device alone (`src/userspace/capsule_driver_i2c_hid/second/spawn.rs`). Setup
alone may send to either: the kernel holds each endpoint to `app.setup_wizard`
(`src/services/registry/held_table.rs`), which asks whether a keyboard is
there. The serving loop answers only a non-zero sender
(`src/server/runner/run.rs`), and the health answer to a capsule is the found
flag and the keyboard byte alone (`src/server/handlers/health.rs`); the work of
the driver is the input it posts.

## Interface contract

| Operation | Input | Output |
|---|---|---|
| `OP_HEALTHCHECK` | none | found flag, address, keyboard byte, counts; to a capsule, the found flag and keyboard byte alone |
| `OP_DESCRIPTOR` | none | cached HID descriptor bytes |

Unknown operations reply `E_BAD_OP`; op 2, a re-probe nothing sent, is gone and
is one. Malformed bodies reply `E_INVAL`. Requests use the `NHID` capsule
header, version `1`, and the shared 20-byte driver envelope. Replies begin with
a 4-byte signed status word. All multi-byte integers are little-endian.

## Authority

The capsule may talk to the I2C controller capsule over IPC and post events to
the kernel input ring. It has no PCI, MMIO, IRQ, DMA, PIO, filesystem, network,
display, or focus-routing authority. Through `driver.i2c_pci0` it reaches only
the addresses that controller has in reach, and once it has read the pad HID
descriptor there, the pad alone; every other transfer is refused before the
bus.

## Privacy and persistence

The capsule stores no touch events, gestures, keystrokes, sensor samples, or
history. It keeps the I2C address, probe counter, HID and report descriptor
state, the last button mask and the current gesture in volatile memory; each
report is decoded and posted, then its read buffer is cleared. The repeat
check keeps the last decoded pointer sample, not the bytes of the report, and
a report of no collection it reads, a keyboard keys above all, is
dropped unread.

## State ownership

`driver.i2c_hid0` owns HID-over-I2C class state: descriptor bytes, selected I2C
address, probe counters, and the decode state. `driver.i2c_pci0` owns controller
registers, bus transactions and the reach. `input_router` owns focus, event
routing, and policy.

## Operating rules

- Do not map hardware or request Driver/DeviceEnum/Mmio/Irq/Dma/Pio caps.
- Do not persist reports, touches, gestures, or keystrokes.
- Do not route input focus here.
- Keep every transfer bounded by the I2C controller capsule limits.
