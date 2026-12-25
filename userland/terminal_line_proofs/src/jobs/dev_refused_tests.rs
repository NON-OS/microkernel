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

//! What a person reads when a program `nonos dev run` started was refused:
//! the two forms of the kernel's `[CAP-DENY]` line read for the pid it names,
//! and a line said only for a refusal a grant would undo, with how to give
//! it (the gates themselves in dev_gates_tests.rs).

use super::dev_gates::GATES;
use super::dev_refused::{lacked, said, DevApp};
use super::dev_words::{bits_of, word_of, WORDS};

const NETWORK: u64 = 1 << 2;
const IPC: u64 = 1 << 3;
const CRYPTO: u64 = 1 << 5;
const RUN: u64 = 1 | (1 << 4);

fn net_call() -> u64 {
    GATES.iter().find(|(_, b)| *b == NETWORK).expect("a call gated by Network alone").0
}

#[test]
fn a_call_line_names_what_its_gate_needs_and_was_not_held() {
    let nr = net_call();
    let line = format!("[CAP-DENY] pid=12 syscall=MkNet({nr})");
    assert_eq!(lacked(line.as_bytes(), 12, RUN | IPC, GATES), Some(NETWORK));
    // Held, so the refusal was for something no grant gives.
    assert_eq!(lacked(line.as_bytes(), 12, RUN | NETWORK, GATES), None);
    // Another process, whose number begins the same.
    assert_eq!(lacked(line.as_bytes(), 1, RUN, GATES), None);
    assert_eq!(lacked(line.as_bytes(), 123, RUN, GATES), None);
    // A call with no grantable gate, or a number none has.
    assert_eq!(lacked(b"[CAP-DENY] pid=12 syscall=MkX(7)", 12, 0, GATES), None);
    // Said again by `log`, or not a refusal at all.
    assert_eq!(lacked(format!("[LOG] {line}").as_bytes(), 12, RUN, GATES), None);
    assert_eq!(lacked(b"[CAP-DENY] pid=12 install: loses Network", 12, RUN, GATES), None);
}

#[test]
fn an_ipc_line_names_what_the_service_needs_and_was_not_held() {
    let line = b"[CAP-DENY] pid=40 ipc to net.sockets needs caps 0xc, holds 0x19";
    assert_eq!(lacked(line, 40, 0, GATES), Some(NETWORK));
    let all = b"[CAP-DENY] pid=40 ipc to net.sockets needs caps 0xc, holds 0x1d";
    assert_eq!(lacked(all, 40, 0, GATES), None);
    let other = b"[CAP-DENY] pid=40 ipc to pid 9 fails a gate it serves, holds 0x19";
    assert_eq!(lacked(other, 40, 0, GATES), None);
}

fn app(optional: u64) -> DevApp {
    DevApp { name: "hello".into(), held: RUN | IPC, optional }
}

#[test]
fn a_refusal_a_grant_undoes_says_how_to_grant_it() {
    let tail = format!(
        "[BOOT] up\n[CAP-DENY] pid=7 syscall=MkNet({})\r\n[APP] hello: no network\n",
        net_call()
    );
    let lines = said(&app(NETWORK), 7, tail.as_bytes(), WORDS, GATES);
    assert_eq!(
        lines,
        ["hello was refused: it wanted to use the network. To allow it, type \
          \"nonos dev grant hello use the network\", then \"nonos dev confirm\" with \
          the code the console shows, and run it again."]
    );
    // The phrase the line names is the one `nonos dev grant` takes.
    assert_eq!(bits_of("use the network"), Some(NETWORK));
    assert_eq!(word_of(NETWORK), Some("use the network"));
}

#[test]
fn a_refusal_the_manifest_does_not_ask_for_says_the_line_to_add() {
    let tail = b"[CAP-DENY] pid=7 ipc to net.sockets needs caps 0xc, holds 0x19\n";
    let lines = said(&app(0), 7, tail, WORDS, GATES);
    assert_eq!(
        lines,
        ["hello was refused: it wanted to use the network, which its manifest does not \
          ask for. To allow it, add \"use the network\" to the \"may ask for:\" line of \
          hello/app.manifest, run \"nonos dev build hello\", then \
          \"nonos dev grant hello use the network\"."]
    );
}

#[test]
fn nothing_is_said_where_no_grant_would_undo_the_refusal() {
    let crypto =
        format!("[CAP-DENY] pid=7 ipc to keyring needs caps {:#x}, holds 0x19\n", CRYPTO | NETWORK);
    assert!(said(&app(NETWORK), 7, crypto.as_bytes(), WORDS, GATES).is_empty());
    let other = format!("[CAP-DENY] pid=8 syscall=MkNet({})\n", net_call());
    assert!(said(&app(NETWORK), 7, other.as_bytes(), WORDS, GATES).is_empty());
    assert!(said(&app(NETWORK), 7, b"", WORDS, GATES).is_empty());
}

#[test]
fn each_phrase_is_said_once_in_the_order_of_the_words() {
    let window = 0xF << 11;
    let tail = format!(
        "[CAP-DENY] pid=7 syscall=MkNet({nr})\n\
         [CAP-DENY] pid=7 ipc to compositor needs caps {:#x}, holds 0x19\n\
         [CAP-DENY] pid=7 syscall=MkNet({nr})\n",
        IPC | (1 << 12),
        nr = net_call()
    );
    let lines = said(&app(NETWORK | window), 7, tail.as_bytes(), WORDS, GATES);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("wanted to use the network."));
    assert!(lines[1].contains("wanted to show a window."));
}
