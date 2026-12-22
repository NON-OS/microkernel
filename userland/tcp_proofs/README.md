# tcp_proofs

Host-runnable proofs for `net.tcp`. The crate includes the source of the capsule,
everything but its entry point and inbox loop, by `#[path]`, and drives it
through its real request handlers against a peer played on the host behind a
stand-in `nonos_libc`: segments go out through the IP client of the capsule and come
back the same way, so the state machine under test is the one that ships.

The tests (`src/tests/`) cover the handshake, passive open and the first ACK of
an accepted connection; RTT and retransmission; the MSS of the peer; the ACK range
(RFC 5961 5.2); resets believed only where RFC 9293 and RFC 5961 allow;
segments to or from impossible addresses; overlapping and wrapped segments;
FIN order after the local FIN and in CLOSE-WAIT; the persist timer and window
updates; a read bounded by its reply; half-open connections under a SYN flood;
TIME-WAIT and FIN-WAIT-2 lingering; the reset of the connections of an ended owner;
hostile input; and the reply a refused frame gets.

The packetdrill-format runner (`src/drill/`) plays the scripts in
`drill/nonos`, every one of which must pass: a SYN to a closed port, a
connect reset, a reset in SYN-SENT of the wrong number ignored, a SYN-ACK of the wrong number
reset, a passive open and close, a reset in SYN-RECEIVED
and an ACK there of the wrong number reset, a SYN
sent again to a listener, data on the final ACK of the handshake, an ACK left unanswered, a segment
or reset outside the window, a reset inside it, data with a FIN, the first
retransmission timeout and its doubling, the fast retransmit on the third
duplicate ACK, data held behind a zero window and the probe of it, and
a local close through TIME-WAIT and a reset outside the window there,
a FIN sent again on its timer, a passive one through LAST-ACK and a
simultaneous close, data taken in FIN-WAIT-1, a gap held and filled, and the
challenge ACK a SYN, open or closing, or an inexact reset draws and the ACK a segment
acknowledging unsent bytes draws (RFC 5961). `drill/run.sh` runs packetdrill's own TCP
suite as a report.

Run: `cd userland/tcp_proofs && cargo test --release`. `nix flake check` runs it as
`proofs-tcp_proofs` (`tools/nix/checks.nix`): `cargo test --release` with overflow
checks on, then clippy; CI runs `nix flake check` in `.github/workflows/verify.yml`. The segment parser and reassembly buffer are
also in `net_proofs`.

See [the network stack](../../docs/using/wifi-and-networking.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
