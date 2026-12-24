# capsule_driver_nvme: recovery

How the driver answers every request within the bound when an I/O command gets no completion, and how it aborts the command or resets the controller; part of the [failure model](failures.md#failure-model) of [capsule_driver_nvme](../README.md).

## Recovery

### Answering within the bound

An I/O command with no completion in its 30 s
stays those of the controller, its buffer untouched, until its completion is seen;
a late completion of any status retires it. Every read, write and flush is
answered within 33 s of the driver taking it from its inbox (to a 2 ms
park), inside the 35 s of the kernel, which runs from when the kernel queued
it. A timed-out request is answered `E_TIMEDOUT` first, and recovery runs
before the next request is taken. A request already waiting when it is
taken (the kernel queues its next as the reply reaches it) is answered
within 33 s of that reply, its waits cut to what is left, or refused
`E_TIMEDOUT` with nothing sent if no time is left; a kernel request (pid
0) refused this way hands the next waiting one a bound 35 s on, as the
kernel queues its next only once it stopped waiting. The bound is the
kernel request. The request of Another sender (the installers capsule_install
and tool_install hold StoreWrite and reach driver.nvme0 through
`nonos_blk_client`; vfs or capsule_linux could) is held to it but leaves it.
The bound lasts until the inbox is seen empty (a 1 ms receive) or any of the
first four other senders it served sends again: a sender has one call out at
a time and the inbox is FIFO, so by then every request queued while the
recovery ran was taken. A fifth sender is not named, so its next request
ends nothing: the bound lasts longer than it need, and that sender
requests are refused, nothing sent, once it passes. After a recovery that
followed the kernel request the request of the kernel is answered within
its 35 s or refused with nothing sent; after one that followed another
the stall of the sender, too, the bound then counting from when that sender request
was taken. All this guesses at what the kernel knows; the K14 of the plan (a
message kernel-stamped `timestamp_ms`, and a true try-receive) replaces
the guess: D5b then removes these heuristics and bounds each request from
its kernel-stamped enqueue time. Until it lands these remain: a kernel
request queued before the request of the stalled sender was taken; a sender with
two requests queued at once; a sender resending each refusal at once, which
keeps the bound and the request of the kernel refused; a non-I/O request, which
never touches the bound; the request of another sender taken after a long
recovery, which can be served after it stopped waiting (its call waits 65 s
from a send the driver cannot see); and, with no recovery at all, a kernel
request queued behind the slow command of another sender, which can be answered
after the kernel stopped waiting. The refusals are conservative: the bound
assumes the kernel queued once every 35 s, so a request with time left can
be refused, nothing sent. A bound set while the clock cannot be read counts
from when its request was taken, which came before the reply.

### Abort and reset

A drive pulled out mid-request is not waited out: the I/O wait reads CSTS
at each park, and all ones ends it at once. The request is answered
`E_NODEV`, the console says in plain words that the disk is gone and its
files' reads and writes now fail at once, and the queue goes with it.

Recovery: CSTS all ones names the controller gone; one ready and not fatal
is sent an Abort for the command (on the admin deadline); if it says it
aborted it (DW0 bit 0 clear) the command gets 2 s to come back, and
otherwise the ring is looked at once, for a command done before the Abort
reached it. A command
still out is reset away: CC.EN cleared within CAP.TO, the admin and I/O
rings zeroed, the controller enabled, the host memory buffer given again,
and the I/O queues created again in the same DMA frames. One console line
names how it ended (it came back, reset, gone, reset failed). Gone or a
failed reset ends all I/O (`E_NODEV`), as the device may still own the
data buffer. A failed command without Do Not Retry and not a media error
is sent again, at most twice, while it goes out within 3 s of the
the start of the request, so its own 30 s still ends by 33 s.
