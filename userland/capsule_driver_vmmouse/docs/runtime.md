# capsule_driver_vmmouse: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

GETVERSION, with the magic back in EBX and a version in EAX (else the
driver says so and leaves, `EXIT_ABSENT`). Then, on the shared bounded
bring-up schedule:
1. the pointer disabled, so its queue starts empty;
2. enabled;
3. its status read, which must be free of error with a word queued;
4. that word read, which must be the identity of the pointer, 0x3442554A;
5. absolute positions requested, last, because the host then stops moving
   the PS/2 pointer.

Then poll: status, and while whole packets are queued, four words each
read and posted.

## Failure model

A host whose pointer status flags an error, or whose queue is no whole
number of packets, has lost the pointer. The driver:
- turns it off;
- lets go of any button it still holds;
- after a second, enables it again, as the vmmouse of Linux does;
- keeps trying each second while that fails, reading no packet meanwhile.

A bring-up that never takes ends the driver with `EXIT_GAVE_UP` after the
shared schedule; the PS/2 mouse keeps working throughout.

If the capsule dies once absolute positions are requested, they stay
requested: the backdoor pointer is no claimed device, so the broker has no
release to run for it, and the kernel has no hook that undoes a device
mode at the death of a capsule. The host queues positions nobody reads and no
longer moves the PS/2 pointer, which stays still until the VM is reset or
the driver comes up again. This is a known limitation.

## Current implemented surface

- Absolute position, three buttons and the wheel from the host.
- Relative packets (a host with the pointer grabbed) posted as motion.

## Wire format

The backdoor: `in eax, dx` on port 0x5658 with EAX 0x564D5868 (`VMXh`),
EBX the argument, ECX the command; EAX to EDX come back. A packet is four
words: flags and buttons (left 0x20, right 0x10, middle 0x08, relative
0x10000), X, Y, and the wheel as a signed byte, +1 a notch toward the user.

## State ownership

The host owns the pointer; the capsule owns only the last position and
buttons it posted. The input router owns where the cursor is drawn.

## Operating rules

- Ask for absolute positions last, and only once the identity is through.
- Read no more words than the status says are queued, and only whole
  packets.
- Never ask the kernel for a backdoor call outside those of the pointer.
