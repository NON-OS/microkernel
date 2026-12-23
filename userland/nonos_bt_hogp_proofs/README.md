# nonos_bt_hogp_proofs

Host tests for `nonos_bt_hogp`. The crate depends on `nonos_bt_hogp` and
`nonos_bt_wire` by path and calls their public API. Everything in `src/` is
`#[cfg(test)]`.

`sim/` has two parts:
- The ATT server of a peripheral, written from Vol 3, Part F, 3.4. It works
  over an attribute database built from GATT declarations, with the
  default ATT_MTU of 23. It answers discovery with as many entries of one
  length as fit, keeps every write, and can be told to misbehave.
- `Run`, which passes PDUs between the host and the peripheral.

116 tests. The table below covers the 33 on the bearer, the server and
the lock LEDs; the groups after it hold the rest.

| File | Tests | What it checks |
|---|---|---|
| `discovery_tests.rs` | 2 | a keyboard with a pointer: the right handles found past a vendor 128-bit characteristic and a Report Reference, boot mode by Write Command, both CCCDs by Write Request, reports become events, release on disconnect; a combined device with two HID services |
| `refuse_tests.rs` | 3 | no HID service, or no report that notifies; a report without a CCCD; security errors ask for pairing, other errors end discovery |
| `hostile_tests.rs` | 2 | a peripheral whose answers go back over earlier handles; more HID services than the bound; a descriptor outside its characteristic |
| `discovery_bounds_tests.rs` | 6 | one answer broken at a time: a service range backwards, a declaration below the handle asked from, in the HID or the battery service, a battery value past its service never read, an unreadable battery level not kept, more declarations than kept, and no descriptor search past a service's last handle |
| `bearer_tests.rs` | 6 | a request to the host answered from its database and commands ignored while discovery goes on; indications confirmed and reports before configuration ignored; responses that answer nothing, and malformed ones; a response after the timeout; a notification not confirmed, and a short one ending the bearer; the last response of discovery not taken twice |
| `timeout_tests.rs` | 1 | 30 s of silence ends the bearer, and nothing is sent after |
| `server_tests.rs` | 3 | the database of the host discovered as a client would: its two services and where each ends, by type and by UUID; its characteristics, and the Device Name read by a 16-bit and by a 128-bit UUID; Find Information cut where ATT_MTU ends |
| `server_refuse_tests.rs` | 3 | a start of 0 or past the end is Invalid Handle; only services group, and nothing is written; Exchange MTU answered with 23, malformed requests are Invalid PDU, Read Blob and Prepare Write are not supported |
| `led_tests.rs` | 2 | Caps Lock and Num Lock toggle the LED octet, written by Write Command, and nothing is written on a release or another key; no write without an output report that takes Write Without Response, though the lock is still kept |
| `led_set_tests.rs` | 2 | locks set before discovery ends are written when it ends; set when ready, written on a change only, padding bits cleared |
| `report_tests.rs` | 3 | keys and modifiers down and up, releases first; rollover, POSTFail, ErrorUndefined and wrong lengths change nothing; mouse motion, three buttons, extra bits and octets ignored |

| Group | Tests | What it checks |
|---|---|---|
| `map/` | 52 | the Report Map: parsing within its bounds, refusing a map out of shape, boot mode kept when a map does not lay out keys or a pointer, reports decoded into keys, pointer motion and LEDs |
| `battery_*_tests.rs` | 11 | the Battery Service client: levels read and notified, devices with none or many, and a battery that fails never ending HID |
| `mtu/` | 8 | the MTU exchange: an answer from 23 to the offer taken, every other answer ignored |
| `second/` | 8 | more than one HID service: two boot keyboards or mice kept apart, report-only services, and services past the bound left unread |
| `sweep/` | 4 | seeded lies: GATT answers, Report Maps and long maps changed, cut or run on, and the host's own GATT server under any request |

Twenty-one breaks were tried by hand, each on its own:
- handles allowed to go back;
- rollover not ignored;
- indications not confirmed;
- no boot-mode write;
- descriptors accepted outside their characteristic;
- the timer off;
- an Error Response for another request accepted;
- Find Information not stopped at ATT_MTU;
- the group of a service running to the end of the database;
- a start handle of 0 accepted;
- a secondary service taken as an unsupported group type;
- 128-bit UUIDs in the base range not read as 16-bit ones;
- Write Not Permitted given as Invalid Handle;
- the list of a Read By Type cut too early;
- an output report kept without Write Without Response;
- a lock set before discovery ends never written;
- a lock key that sets its lock and does not toggle it;
- padding bits written to the LEDs;
- the LEDs written with a Write Request;
- the LEDs written on every keyboard report;
- the wrong usage for Num Lock.

Each made at least one test fail. The parser's bounds and shape rules
are held by `verification/host_mutants/bt-hogp-map.json`.
