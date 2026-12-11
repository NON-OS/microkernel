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

24 tests:

| File | Tests | What it checks |
|---|---|---|
| `discovery_tests.rs` | 2 | a keyboard with a pointer: the right handles found past a vendor 128-bit characteristic and a Report Reference, boot mode by Write Command, both CCCDs by Write Request, reports become events, release on disconnect; a combined device with two HID services |
| `refuse_tests.rs` | 3 | no HID service, or no report that notifies; a report without a CCCD; security errors ask for pairing, other errors end discovery |
| `hostile_tests.rs` | 2 | a peripheral whose answers go back over earlier handles; more HID services than the bound; a descriptor outside its characteristic |
| `bearer_tests.rs` | 3 | a request to the host answered from its database and commands ignored while discovery goes on; indications confirmed and reports before configuration ignored; responses that answer nothing, and malformed ones |
| `timeout_tests.rs` | 1 | 30 s of silence ends the bearer, and nothing is sent after |
| `server_tests.rs` | 3 | the database of the host discovered as a client would: its two services and where each ends, by type and by UUID; its characteristics, and the Device Name read by a 16-bit and by a 128-bit UUID; Find Information cut where ATT_MTU ends |
| `server_refuse_tests.rs` | 3 | a start of 0 or past the end is Invalid Handle; only services group, and nothing is written; Exchange MTU answered with 23, malformed requests are Invalid PDU, Read Blob and Prepare Write are not supported |
| `led_tests.rs` | 2 | Caps Lock and Num Lock toggle the LED octet, written by Write Command, and nothing is written on a release or another key; no write without an output report that takes Write Without Response, though the lock is still kept |
| `led_set_tests.rs` | 2 | locks set before discovery ends are written when it ends; set when ready, written on a change only, padding bits cleared |
| `report_tests.rs` | 3 | keys and modifiers down and up, releases first; rollover and wrong lengths change nothing; mouse motion, three buttons, extra bits and octets ignored |

Twenty-one breaks were tried, each on its own:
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

Each made at least one test fail.
