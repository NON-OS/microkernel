# nsh/1 padding, pacing and keepalive

From version 3 ([`nsh_wire/src/pad.rs:17`](../../userland/nsh_wire/src/pad.rs#L17 "Padding")), an observer of the connection learns as little as the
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
| padding | to the bucket | Zero bytes ([`nsh_wire/src/pad.rs:47-50`](../../userland/nsh_wire/src/pad.rs#L47-L50 "kind")). |

The whole plaintext is exactly one of three buckets: 256, 2048 or 16 387
bytes, the smallest that holds the type, the length and the body ([`nsh_wire/src/pad.rs:30`](../../userland/nsh_wire/src/pad.rs#L30 "BUCKETS"), [`nsh_wire/src/pad.rs:35-37`](../../userland/nsh_wire/src/pad.rs#L35-L37 "padded_len")). The
length field on the wire is the bucket plus the 16-byte tag ([`nsh_wire/src/frame.rs:74`](../../userland/nsh_wire/src/frame.rs#L74 "tag"), [`nsh_wire/src/limits.rs:22`](../../userland/nsh_wire/src/limits.rs#L22 "TAG_LEN")).

- A receiver refuses a session frame whose length field, less the tag, is
  not a bucket, before it reads the body (`Short`, [`nsh_wire/src/frame.rs:44-45`](../../userland/nsh_wire/src/frame.rs#L44-L45 "padded")).
- Once opened, it refuses a plaintext whose `body_len` does not fit
  (`Short`), and one with any padding byte other than zero (`Reserved`) ([`nsh_wire/src/pad.rs:60-67`](../../userland/nsh_wire/src/pad.rs#L60-L67 "u16")).
- The session cap (`SESSION_CAP`) is 16 387 bytes: the type, the length
  and the largest `INPUT`, `OUTPUT` or `RECORD` body of 16 384 bytes ([`nsh_wire/src/limits.rs:41`](../../userland/nsh_wire/src/limits.rs#L41 "SESSION_CAP"), [`nsh_wire/src/limits.rs:24`](../../userland/nsh_wire/src/limits.rs#L24 "MAX_DATA")).
- Every interactive frame fits the 256-byte bucket: a keystroke, its echo,
  `WINDOW`, `SIGNAL`, `KEEPALIVE`, `EXIT`, `CLOSE`, `ABORT`. A bigger
  bucket means a paste or bulk output ([`nsh_wire/src/pad.rs:30-32`](../../userland/nsh_wire/src/pad.rs#L30-L32 "BUCKETS")).

The handshake frames are not padded: their sizes are fixed by the suite
and say nothing about the user. Only the session stages pad ([`nsh_wire/src/expect.rs:49-50`](../../userland/nsh_wire/src/expect.rs#L49-L50 "padded")).

Implemented in: [`nsh_wire/src/pad.rs:42`](../../userland/nsh_wire/src/pad.rs#L42 "pad"), [`nsh_wire/src/pad.rs:56`](../../userland/nsh_wire/src/pad.rs#L56 "unpad"), [`nsh_wire/src/frame.rs:36`](../../userland/nsh_wire/src/frame.rs#L36 "wire_len"), [`nsh_wire/src/frame.rs:52`](../../userland/nsh_wire/src/frame.rs#L52 "split"), [`nsh_wire/src/frame.rs:80`](../../userland/nsh_wire/src/frame.rs#L80 "inner_len"), [`nsh_wire/src/frame.rs:89`](../../userland/nsh_wire/src/frame.rs#L89 "write_inner").

## KEEPALIVE

| Type | Frame | Sender | Body |
|---|---|---|---|
| `0x34` ([`nsh_wire/src/kind.rs:35`](../../userland/nsh_wire/src/kind.rs#L35 "Keepalive")) | `KEEPALIVE` | both | empty |

- The server admits it while the session runs ([`nsh_wire/src/expect.rs:71-72`](../../userland/nsh_wire/src/expect.rs#L71-L72 "ServerSession")). It is not input: it does
  not hold off the idle limit, so a client cannot keep an unattended
  session open forever with it ([`nsh_server/src/server/session.rs:56-60`](../../userland/nsh_server/src/server/session.rs#L56-L60 "KEEPALIVE")).
- The client admits it while the shell runs and after `EXIT`, never
  inside the record ([`nsh_client/src/client/session.rs:59-62`](../../userland/nsh_client/src/client/session.rs#L59-L62 "Keepalive"), [`nsh_client/src/client/session.rs:75-76`](../../userland/nsh_client/src/client/session.rs#L75-L76 "answerable")).
- It changes nothing on either side and is not written to the record:
  neither side raises an event for it.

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
`CLOSE` ([`nsh_client/src/connect/session_keys.rs:64-70`](../../userland/nsh_client/src/connect/session_keys.rs#L64-L70 "typed"), [`nsh_client/src/connect/session_keys.rs:83-84`](../../userland/nsh_client/src/connect/session_keys.rs#L83-L84 "typed"), [`nsh_client/src/connect/term.rs:28`](../../userland/nsh_client/src/connect/term.rs#L28 "CLOSE_KEY")).

The times are [`nsh_client/src/pace.rs:34-38`](../../userland/nsh_client/src/pace.rs#L34-L38 "TICK_MS"), and the
frame choice is [`nsh_client/src/pace.rs:85-105`](../../userland/nsh_client/src/pace.rs#L85-L105 "due"). Each tick
draws 4 bytes from `/dev/urandom` ([`nsh_client/src/connect/session_keys.rs:30-32`](../../userland/nsh_client/src/connect/session_keys.rs#L30-L32 "r"), [`nsh_client/src/connect/input.rs:24-25`](../../userland/nsh_client/src/connect/input.rs#L24-L25 "urandom")).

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

Implemented in: [`nsh_server/src/server/pace.rs:34-35`](../../userland/nsh_server/src/server/pace.rs#L34-L35 "LINGER_MS") (the 3 s and
100 ms), [`nsh_server/src/server/pace.rs:45-53`](../../userland/nsh_server/src/server/pace.rs#L45-L53 "answer_paced"), [`nsh_server/src/server/pace.rs:56-64`](../../userland/nsh_server/src/server/pace.rs#L56-L64 "hold"), [`nsh_server/src/server/pace.rs:72-80`](../../userland/nsh_server/src/server/pace.rs#L72-L80 "flush_quiet"), [`nsh_server/src/server/exit.rs:41`](../../userland/nsh_server/src/server/exit.rs#L41 "take_held") (before `EXIT`), [`nsh_server/src/server/api.rs:32-35`](../../userland/nsh_server/src/server/api.rs#L32-L35 "hold") (the record keeps held output).

## What an observer still learns

- That a session exists, when it starts and ends, and its peers.
- When a typing spell starts: the first key after a quiet spell starts
  the ticks. Inside the spell, key timing is hidden to the tick.
- That a paste or bulk output happened, and its bucket: 256, 2048 or
  16 387 bytes per frame, and how many frames.
- Timing at the TCP layer the kernel controls, such as retransmissions.

Proofs: [`nsh_wire_proofs/src/tests/pad.rs:17-19`](../../userland/nsh_wire_proofs/src/tests/pad.rs#L17-L19 "Padding") (the padding), [`nsh_server_proofs/src/tests/pace_signal.rs:17-23`](../../userland/nsh_server_proofs/src/tests/pace_signal.rs#L17-L23 "recorded"): a recorded typing session
over the real client and server, whose wire shows one length for every
session frame while typing, and the same frames at the same times for two
recordings with different text and key timings but the same first and
last key.
