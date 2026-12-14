// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! The person is asked on the kernel strip, through the same call the
//! kernel serves and the C library names, and nowhere else.

const HANDLE: &str = include_str!("../../capsule_keyring/src/devkey/handle.rs");
const ASKED: &str = include_str!("../../capsule_keyring/src/devkey/handle_publish.rs");
const CONSENT: &str = include_str!("../../capsule_keyring/src/devkey/consent.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("no {needle}"))
}

#[test]
fn the_person_is_asked_on_the_kernel_strip_and_nowhere_else() {
    assert!(ASKED.contains("flow_ask(t, w.pid, proposal, s, app, nonce, now, kernel_ask)"));
    assert!(ASKED.contains("|d: &_, n: &_, r, a: &_| consent::ask(d, n, r, a, quoted)"));
    let flow = include_str!("../../capsule_keyring/src/devkey/flow.rs");
    let ask_body = &flow[at(flow, "pub fn ask(")..at(flow, "pub fn done(")];
    assert!(!ask_body.contains("apply"), "only a poll of its asker collects an answer");
    assert!(ask_body.contains("table.sweep(now_ms);"));
    assert!(ASKED.contains("flow_done(t, w.pid, ticket, consent::apply, seal)"));
    assert!(CONSENT.contains("const WORKBENCH_CONSENT: i64 = tag4(b\"MWBC\");"));
    assert!(CONSENT.contains("const ASK_PUBLISH: u64 = 7;"));
    assert!(CONSENT.contains("const APPLY_PUBLISH: u64 = 8;"));
    let libc = include_str!("../../libc/src/syscall/numbers/foreign.rs");
    assert!(libc.contains("N_MK_WORKBENCH_CONSENT: i64 = tag4(b\"MWBC\");"), "the same call");
    let kernel = include_str!("../../../src/syscall/microkernel/workbench_consent/ops.rs");
    assert!(kernel.contains("pub const ASK_PUBLISH: u64 = 7;"));
    assert!(kernel.contains("pub const APPLY_PUBLISH: u64 = 8;"));
    assert!(!HANDLE.contains("mk_workbench_of") && !ASKED.contains("mk_workbench_of"));
    let nonce = at(ASKED, "gather_secret(&mut seed)");
    assert!(nonce < at(ASKED, "flow_ask("), "a nonce only from seeded entropy, before asking");
}

#[test]
fn the_publish_quote_is_operation_16_with_the_record_the_kernel_reads() {
    let call = include_str!("../../capsule_keyring/src/devkey/quote_call.rs");
    let kernel = include_str!("../../../src/syscall/microkernel/workbench_consent/ops.rs");
    let quote = include_str!("../../../src/syscall/microkernel/workbench_consent/quote.rs");
    assert!(call.contains("const QUOTE_PUBLISH: u64 = 16;"));
    assert!(kernel.contains("pub const QUOTE_PUBLISH: u64 = 16;"));
    assert!(call.contains("let mut rec = [0u8; 64];") && quote.contains("QUOTE_LEN: usize = 64;"));
    for (at, field) in [("[..32]", "app_key"), ("[32..40]", "caps"), ("[48..52]", "r_len")] {
        assert!(call.contains(&format!("rec{at}.copy_from_slice(")), "{field}");
    }
    assert!(quote.contains("let app_key: [u8; 32] = word(&raw[..32]);"));
    assert!(quote.contains("let caps = u64::from_le_bytes(word(&raw[32..40]));"));
    assert!(call.contains("use super::consent::WORKBENCH_CONSENT;"));
}
