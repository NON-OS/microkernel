# nsh/1 session frames

The frames sent after `AUTH_OK`, under the session keys. Framing, sealing
and the handshake are in [nsh-v1-wire.md](nsh-v1-wire.md). Every session
frame is padded to a fixed bucket, and the client and server pace what they
send ([nsh-v1-wire-pace.md](nsh-v1-wire-pace.md)).

## Parts

- [The frame bodies](nsh-v1-wire-session-bodies.md)
- [What each side may receive, and the ending order](nsh-v1-wire-session-receive.md)
- [The reason codes and which frame may carry each](nsh-v1-wire-session-reasons.md)
