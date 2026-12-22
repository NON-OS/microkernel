# nonos_bt_smp_proofs

Host tests for `nonos_bt_smp`. The crate depends on `nonos_bt_smp` and
`nonos_bt_wire` by path and calls their public API. Everything in `src/` is
`#[cfg(test)]`.

`sim/` is a responder written from Vol 3, Part H, 2.3.5.6, separately from
the initiator under test. It checks the initiator commitments and DHKey
check itself, and it can be told to cheat. `Run` passes PDUs between the
two sides one at a time and plays both users as the test asks.

52 tests:

| File | Tests | What it checks |
|---|---|---|
| `cmac_tests.rs` | 2 | RFC the four examples of 4493; a message given in parts is one message |
| `funcs_tests.rs` | 5 | f4, f5, f6 and g2 against the sample data of Vol 3, Part H, Appendix D; the f5 address form |
| `ecdh_tests.rs` | 4 | the debug secret gives the debug public key; two pairs agree on a DHKey; off-curve, infinity and debug keys refused; zero and out-of-range secrets refused |
| `method_tests.rs` | 3 | a keyboard types what the host shows; a mouse, or no MITM, is Just Works; the rest of the table |
| `pdu_tests.rs` | 4 | the Pairing Request byte of this host by byte; bad pairing parameters refused; exact lengths, unknown codes refused; air order is reversed function order |
| `pairing_tests.rs` | 3 | Just Works with a device that has no IO, with four PDUs and no commitment from this side; numeric comparison shows the number of the responder; a responder that wants no keys is paired at encryption |
| `pairing_passkey_tests.rs` | 2 | passkey shown here and typed here, each twenty rounds |
| `pairing_fail_tests.rs` | 3 | a confirm its random does not open; a wrong DHKey check; the debug key, an off-curve key and the key of the local device sent back. Each ends with the right reason and no LTK |
| `pairing_user_tests.rs` | 5 | the user sees different numbers; a passkey cancelled or out of range; a mistyped passkey, caught by the responder; an answer after 30 seconds timed out; an answer in time restarting the timer |
| `pairing_refuse_tests.rs` | 4 | legacy-only, short-key and OOB responses refused before the local public key goes out; PDUs out of place, unknown or malformed; identity keys in the wrong order, an IRK sent twice, an identity of another type |
| `pairing_identity_tests.rs` | 4 | this host IRK and identity address sent after those of the responder, in order; none when the response does not ask; sent at encryption when the responder has none of its own; offers this host cannot keep refused |
| `privacy_tests.rs` | 4 | ah against Vol 3, Part H, D.7; the D.7 address resolvable and resolving; prand marked 0b01 and never all 0 or all 1; another key, a flipped bit, or a matching hash under another kind does not resolve |
| `privacy_draw_tests.rs` | 1 | a thousand drawn addresses each resolvable, resolving under their key and no other |
| `pairing_timer_tests.rs` | 2 | 30 s of silence ends pairing, silently, and nothing is answered after; calls in the wrong state, a request without Secure Connections, and a broken random source refused |
| `auth_level_tests.rs` | 2 | a bond is authenticated exactly when a MITM-protecting user step ran, over every responder IO capability and MITM choice |
| `identity_level_tests.rs` | 1 | what the host does today: its identity goes to any bond that asked for identity keys, authenticated or not |
| `sweep_key_tests.rs` | 2 | a key size other than 16, or a public key off the curve or past the field, leaves pairing failed with no key |
| `sweep_tests.rs` | 1 | pairing parameters read as sent when sound; a lying length, key size, OOB flag or IO capability refused |

Every whole pairing checks that both sides derive the same LTK.

Six of the tests were checked against broken code, each break on its own:
- the wrong passkey bit per round;
- one round too few;
- the IOcap of the wrong side in Ea;
- no check for the key of the local device sent back;
- identity address accepted before the IRK;
- the SMP timer off.

Each made at least one test fail.

Eight more were tried for privacy and identity distribution (E-21), each
caught: the octets of the ah block; the 0b01 prefix; all-one prand allowed; the
hash octets' order; the kind check in resolving; identity sent unasked;
its two PDUs swapped; an LTK offer allowed.

Pairing against any responder is also fuzzed: [`fuzz/`](fuzz/README.md)
holds the `smp` target, run nightly from `fuzz/targets.json`.
