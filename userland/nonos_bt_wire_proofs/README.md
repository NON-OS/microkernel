# nonos_bt_wire_proofs

Host tests for `nonos_bt_wire`. The crate depends on `nonos_bt_wire` by path
and calls its public API. Everything in `src/` is `#[cfg(test)]`.

48 tests:

| File | Tests | What it checks |
|---|---|---|
| `cursor_tests.rs` | 2 | little-endian fields both ways; reading past the end is `Short`, leftovers are `Length` |
| `addr_tests.rs` | 2 | random address kinds from the top two bits; address types, including the identity types an advertising report can carry |
| `command_tests.rs` | 4 | Reset is `03 0c 00`; each opcode field held to its width, LE Enable Encryption 0x2019; LE opcodes are OGF 8, LE Set Random Address 0x2005 among them; a command round-trips; the parameter length is checked and capped at 255 |
| `event_tests.rs` | 5 | Command Complete for Reset; Command Status; Disconnection Complete; Encryption Change; Number of Completed Packets; events whose length disagrees |
| `le_meta_tests.rs` | 3 | LE Connection Complete; LE Long Term Key Request; advertising reports, including a truncated report and data over 31 octets |
| `acl_tests.rs` | 2 | handle and flags in one word; reserved handles, broadcast, and bad lengths refused |
| `l2cap_tests.rs` | 2 | basic frames round-trip; LE fixed channel IDs |
| `signal_tests.rs` | 2 | a signaling command round-trips, identifier 0 and short data refused, Command Reject laid out; connection parameters inside and just outside each range, and at each range's own edge with the timeout covering the gaps |
| `central_tests.rs` | 2 | a parameter update in range accepted and handed on, one out of range rejected; other requests and malformed updates rejected as not understood; a reject not answered; an unparsable frame an error |
| `att_tests.rs` | 3 | ATT requests byte by byte; responses parsed and bad lengths refused; 16-bit and base-range 128-bit UUIDs, and which opcodes are requests |
| `reassembly_tests.rs` | 4 | fragments join; a header split across fragments; out-of-order, oversized and overlong fragments refused; a start over an unfinished PDU drops it and keeps the new one |
| `data_length_tests.rs` | 4 | LE Data Length Extension's two commands, laid out and bounded |
| `directed_tests.rs` | 3 | LE Directed Advertising Report laid out by hand, count, addresses and RSSI |
| `sweep/` | 10 | seeded sweeps: each input built sound, then one lie per rule, over ACL, ATT, events, frames, reassembly, report lists and signaling |

Each expected byte string is laid out by hand from the cited section of the
Core Specification. None is taken from the tests of another project. The decoders' bounds
are held by `verification/host_mutants/bt-wire.json`.
