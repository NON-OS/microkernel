# nonos_bt_hci_proofs

Host tests for `nonos_bt_hci`. The crate depends on `nonos_bt_hci` and
`nonos_bt_wire` by path and calls their public API. Everything in `src/` is
`#[cfg(test)]`.

`sim/` is a simulated controller behind `UsbPipes`. It answers the
standard commands as the cited sections describe, or with the events a
test scripts for an opcode. It cuts each event into
16-octet interrupt transfers, as a device sends a long event. It records
every command and bulk transfer the host makes. So each test runs the host,
the USB transport and the joiner together.

95 tests. The first table covers the 41 over USB; the second the groups
added since, and `src/uart/`.

| File | Tests | What it checks |
|---|---|---|
| `descriptor_tests.rs` | 3 | the Bluetooth interface and its three endpoints found, the voice interface ignored; another class skipped, only alternate setting 0 used; missing endpoints and broken descriptor lengths refused |
| `joiner_tests.rs` | 4 | an event over three transfers; two events in one transfer; an event of 255 parameter octets taken whole; ACL joined by its two-octet length, a packet past the bound refused and the buffer cleared |
| `transport_tests.rs` | 3 | a command is class request 0x20/0 with the packet as data; ACL out on bulk, a partial take refused; ACL in joined across bulk transfers |
| `bringup_tests.rs` | 3 | the seven commands in order, what is read back, both event masks byte by byte; shared buffers read with Read Buffer Size, no buffers refused; no LE, a failed Reset, and a silent controller (exactly the budget of pauses) each stop bring-up |
| `flow_tests.rs` | 4 | no command sent while the controller takes none; Command Status for a pending command, and for one that should complete; events met while waiting kept in order; a flood keeps only the newest `QUEUE_MAX` |
| `acl_tests.rs` | 3 | a PDU cut into first and continuing packets; a PDU needing more buffers than free not started, buffers given back by Number of Completed Packets and capped at the total; no ACL before bring-up, no empty PDU |
| `scan_tests.rs` | 3 | scan parameters and enable laid out byte by byte; out-of-range timing refused before anything is sent; an advertising report arrives whole through `next_event` |
| `connect_tests.rs` | 3 | LE Create Connection laid out byte by byte and the link read back; scan or link timing out of range refused unsent; a report met while connecting stays queued, a failed connection is its status |
| `connect_cancel_tests.rs` | 3 | a peer not heard within the budget is cancelled and its Unknown Connection Identifier taken; a cancel after the link came up is disallowed and the link kept, its event before or after the answer of the cancel; any other refused cancel is its status |
| `encrypt_tests.rs` | 3 | LE Enable Encryption with Rand and EDIV zero and the LTK least significant octet first, a reserved handle refused; the Encryption Change of another link kept; a refusal, and a change that leaves the link clear, are statuses |
| `encrypt_end_tests.rs` | 2 | a link that drops ends the wait with its reason and its Disconnection Complete stays queued; no change within the budget is a timeout |
| `address_tests.rs` | 3 | LE Set Random Address laid out byte by byte, then scan and connection made as random; the reserved kind and forbidden random parts refused unsent; an address the controller refuses leaves scans public |
| `update_tests.rs` | 4 | LE Connection Update laid out byte by byte and taken on Command Status; a refusal is its status; a Command Complete in its place is no Command Status; timing out of range or a reserved handle refused unsent |

| Group | Tests | What it checks |
|---|---|---|
| `credit_*_tests.rs` | 3 | command credits a controller grants unasked clamped to the host's bound; Number of Completed Packets that names more than a link holds refused |
| `events_hostile/` | 2 | seeded frames: only the waited command completes, an unknown event completes nothing, a lying length is refused |
| `filter_tests.rs` | 3 | the extended scanner filter policy used only by a controller with the feature |
| `length_tests/` | 5 | what the host asks a connection's data length for, and nothing asked of a controller without the feature, one that refuses or one out of range |
| `liar/` | 8 | a link the controller no longer knows, unanswered commands and floods, ACL buffers held per link, and a Hardware Error or a Reset the host did not send |
| `uart/` | 33 | H4 and Three-wire, as below |

Each expected byte string is laid out by hand from the cited section of the
Core Specification. None is taken from the tests of another project.

Seven of the tests were checked against broken code; each break makes a
test fail:
- sending without a command credit;
- dropping one event-mask bit;
- sending the LTK unreversed;
- not searching the kept events while waiting;
- not keeping the Disconnection Complete that ends an encryption wait;
- taking a disallowed cancel as an error;
- taking the Encryption Change of another link.

Three more were tried for the random address (E-21), each caught: the scan
made as public regardless; the address taken before the controller agreed;
the random part of an RPA checked as those of a static one.

The UART proofs (`src/uart/`) put the simulated controller behind an H4
port and behind a second Three-wire side. Bring-up over each matches bring-up
over USB. The Three-wire octets a side sends are laid out by hand from
Vol 4, Part D: the SYNC, a header with every field set, SLIP with and
without out-of-frame flow control, CONFIG, and a first command and its
acknowledgement. Hostile lines are covered too: H4 cut at every octet,
indicators that are none, lengths over their bound, random lines,
undefined escapes, overlong frames, every flipped header and CRC bit,
acknowledgements naming packets never sent, a peer that never answers
and one that starts over. Every command crosses a line losing up to half
its frames exactly once and in order. A sleeping peer is woken for
waiting data once each resend and left asleep with none, nothing is
queued before the link is Active, and an agreed CRC rides every packet.
The CRC is held to its known
answer, and a frame cut inside an escape, a reliable packet of a kind
HCI does not carry, and reliable link control are each refused.

The UART readers are also fuzzed: [`fuzz/`](fuzz/README.md) holds the
`uart` target, run nightly from `fuzz/targets.json`.

