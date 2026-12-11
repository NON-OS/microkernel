# nsh/1 padding, pacing and keepalive

From version 3, an observer of the connection learns as little as the
protocol can hide about what crosses it: not how long each frame is, not
when each key is pressed, and not whether the person is typing or idle
inside a typing spell. A quiet session also stays open through NAT.

What this does not hide is listed at the end.

## Padding

Once the session runs (after `AUTH_OK`), the plaintext of every sealed
frame, in both directions, is:

| Field | Size | Rule |
|---|---|---|
| `type` | 1 | The frame type. |
| `body_len` | `u16` LE | The length of the body. |
| `body` | `body_len` | The body as [nsh-v1-wire-session.md](nsh-v1-wire-session.md) defines it. |
| padding | to the bucket | Zero bytes. |

The whole plaintext is exactly one of three buckets: 256, 2048 or 16 387
bytes, the smallest that holds the type, the length and the body. The
length field on the wire is the bucket plus the 16-byte tag.

- A receiver refuses a session frame whose length field, less the tag, is
  not a bucket, before it reads the body (`Short`).
- Once opened, it refuses a plaintext whose `body_len` does not fit, and
  one with any padding byte other than zero (`Reserved`).
- The session cap (`SESSION_CAP`) is 16 387: the type, the length and the
  largest `INPUT`, `OUTPUT` or `RECORD` body.
- Every interactive frame fits the 256-byte bucket: a keystroke, its echo,
  `WINDOW`, `SIGNAL`, `KEEPALIVE`, `EXIT`, `CLOSE`, `ABORT`. A bigger
  bucket means a paste or bulk output.

The handshake frames are not padded: their sizes are fixed by the suite
and say nothing about the user.

Implemented in: `userland/nsh_wire/src/pad.rs`,
`userland/nsh_wire/src/frame.rs` (`inner_len`, `write_inner`, `split`,
`wire_len`), `userland/nsh_wire/src/expect.rs` (`padded`).

## KEEPALIVE

| Type | Frame | Sender | Body |
|---|---|---|---|
| `0x34` | `KEEPALIVE` | both | empty |

- The server admits it while the session runs. It is not input: it does
  not hold off the idle limit, so a client cannot keep an unattended
  session open forever with it.
- The client admits it while the shell runs and after `EXIT`, never
  inside the record.
- It changes nothing on either side and is not written to the record.

## Pacing

### The client

While someone types, and for 3 seconds after the last key, the client
sends exactly one frame per tick: the keys typed since the last tick as
`INPUT`, or a `KEEPALIVE` when there are none. Ticks fall every 15 ms
plus a random 0 to 10 ms, drawn fresh from the system generator for each
tick. Both fit the 256-byte bucket, so the wire shows one frame of one
size at one cadence whether or not a key was pressed. More keys than the
smallest bucket holds (a paste) go at once.

While nobody types, the client sends a `KEEPALIVE` every 15 seconds plus
a random 0 to 5 seconds, which keeps the connection through NAT and
stateful firewalls.

Closing (Ctrl-] or the end of input) sends any held keys at once, then
`CLOSE`.

Implemented in: `userland/nsh_client/src/pace.rs`,
`userland/nsh_client/src/connect/session_keys.rs`.

### The server

The server answers every `INPUT`, `WINDOW`, `SIGNAL` and `KEEPALIVE` with
exactly one frame: the shell output held since its last answer, or a
`KEEPALIVE`. While the client has sent such a frame in the last 3 seconds,
output that fits the smallest bucket (the echo of a keystroke) is held for
the next answer instead of sent when the shell writes it. So the frames the
server sends follow the client ticks, not the keys, and the echo cannot
mark which tick carried a key. Larger output goes at once. Held output
goes at the first server tick once the client has sent nothing for 100 ms,
and always before `EXIT`. The record keeps output when the shell writes
it, whatever the wire timing.

Implemented in: `userland/nsh_server/src/server/pace.rs`,
`userland/nsh_server/src/server/api.rs`,
`userland/nsh_server/src/server/session.rs`.

## What an observer still learns

- That a session exists, when it starts and ends, and its peers.
- When a typing spell starts: the first key after a quiet spell starts
  the ticks. Inside the spell, key timing is hidden to the tick.
- That a paste or bulk output happened, and its bucket: 256, 2048 or
  16 387 bytes per frame, and how many frames.
- Timing at the TCP layer the kernel controls, such as retransmissions.

Proofs: `userland/nsh_wire_proofs` (the padding),
`userland/nsh_server_proofs` (`pace_signal`: a recorded typing session
over the real client and server, whose wire shows one length for every
session frame while typing and a frame count that depends on the ticks
alone).
