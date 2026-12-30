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

//! Every bound on the path of a block from a stick, read from each crate as
//! it ships, held in order: the kernel waits longest, usb_msc answers each
//! request inside it, every caller of driver.xhci0 waits what this server
//! counts on, and this server answers inside that, so no one can raise an
//! inner bound past an outer one without this test failing.

use crate::controller::budget::{REPLY_MS, REQUEST_WAITS_MS};
use crate::rings::command::ABORT_TIMEOUT_MS;
use crate::server::late_line::CALLER_WAIT_MS;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The value of `const NAME: u64 = N;` in `file`, under the tree's root.
fn bound(file: &str, name: &str) -> u64 {
    let text =
        std::fs::read_to_string(format!("{ROOT}/{file}")).unwrap_or_else(|e| panic!("{file}: {e}"));
    let key = format!("const {name}: u64 = ");
    let at = text.find(&key).unwrap_or_else(|| panic!("{file}: no {name}"));
    let rest = &text[at + key.len()..];
    let digits: String =
        rest[..rest.find(';').expect("a ;")].chars().filter(|c| *c != '_').collect();
    digits.parse().unwrap_or_else(|_| panic!("{file}: {name} is no number literal"))
}

const MSC: &str = "userland/capsule_driver_usb_msc/src";
const XHCI: &str = "userland/capsule_driver_xhci/src";

/// This server answers strictly inside its callers' wait: its waits, one
/// abort and the reply.
const _: () = assert!(REQUEST_WAITS_MS + ABORT_TIMEOUT_MS + REPLY_MS < CALLER_WAIT_MS);

#[test]
fn every_bound_on_the_path_of_a_block_from_a_stick_nests_in_the_one_outside_it() {
    let kernel = bound("src/services/lifecycle/reply_wait.rs", "SLOW_BUDGET_MS");
    let deadline = bound(&format!("{MSC}/server/serve.rs"), "REQUEST_DEADLINE_MS");
    let floor = bound(&format!("{MSC}/server/serve.rs"), "START_FLOOR_MS");
    let step = bound(&format!("{MSC}/server/serve.rs"), "STEP_BOUND_MS");
    let window = bound(&format!("{MSC}/server/serve.rs"), "REQUEST_MS");
    let recovery = bound(&format!("{MSC}/disk/recover.rs"), "RECOVERY_MS");
    let msc_call = bound(&format!("{MSC}/xhci/call.rs"), "CALL_TIMEOUT_MS");
    let hid_call = bound("userland/capsule_driver_usb_hid/src/xhci/call.rs", "CALL_TIMEOUT_MS");

    // The kernel's wait holds usb_msc's whole request, from its arrival.
    assert!(deadline < kernel, "{deadline} ms against the kernel's {kernel} ms");
    // A request begun has one whole call to driver.xhci0, after a step.
    assert!(step + floor <= deadline && floor >= msc_call);
    assert!(window + recovery <= deadline);
    // usb_msc takes a call left unanswered this long as the host's.
    let answers = bound(&format!("{MSC}/xhci/heard_rule.rs"), "HOST_ANSWERS_MS");
    assert_eq!(answers, REQUEST_WAITS_MS + ABORT_TIMEOUT_MS + REPLY_MS);
    assert!(answers < msc_call);
    // Every caller of driver.xhci0 waits what this server counts on.
    assert_eq!((msc_call, hid_call), (CALLER_WAIT_MS, CALLER_WAIT_MS));
    // Each wait on a request's path is held to the request's waits.
    for (file, name) in [
        ("controller/transfer/wait_transfer_completion.rs", "TRANSFER_TIMEOUT_MS"),
        ("controller/transfer/bulk/wait.rs", "BULK_TIMEOUT_MS"),
        ("controller/command/wait_command_completion.rs", "COMPLETION_TIMEOUT_MS"),
        ("controller/command/issue_address_device.rs", "ADDRESS_TIMEOUT_MS"),
    ] {
        let wait = bound(&format!("{XHCI}/{file}"), name);
        assert!(
            wait <= REQUEST_WAITS_MS,
            "{name} {wait} ms past a request's {REQUEST_WAITS_MS} ms"
        );
    }
}

/// The crates that call a USB host over its wire: those whose code holds
/// the wire's magic, the host servers, the proofs and the attack capsule
/// left out.
fn host_clients() -> Vec<std::path::PathBuf> {
    let servers = [
        "capsule_driver_xhci",
        "capsule_driver_ehci",
        "capsule_driver_ohci",
        "capsule_driver_uhci",
    ];
    let mut out = Vec::new();
    for crate_dir in std::fs::read_dir(format!("{ROOT}/userland")).expect("userland").flatten() {
        let name = crate_dir.file_name().to_string_lossy().into_owned();
        if servers.contains(&name.as_str()) || name.ends_with("_proofs") || name == "capsule_attack"
        {
            continue;
        }
        let src = crate_dir.path().join("src");
        if rs_files(&src)
            .iter()
            .any(|f| std::fs::read_to_string(f).is_ok_and(|t| t.contains("0x4E58_4843")))
        {
            out.push(src);
        }
    }
    out.sort();
    out
}

fn rs_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(rs_files(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    out
}

#[test]
fn every_client_of_the_host_wire_waits_what_this_server_counts_on() {
    let clients = host_clients();
    let names: Vec<String> = clients
        .iter()
        .map(|c| c.parent().and_then(|p| p.file_name()).unwrap().to_string_lossy().into_owned())
        .collect();
    for known in [
        "capsule_driver_usb_hid",
        "capsule_driver_usb_hub",
        "capsule_driver_usb_msc",
        "nonos_usbnet",
    ] {
        assert!(
            names.iter().any(|n| n == known),
            "{known} is no longer found as a client: {names:?}"
        );
    }
    for src in &clients {
        for file in rs_files(src) {
            let text = std::fs::read_to_string(&file).expect("a source file");
            if !text.contains("ipc_call(") {
                continue;
            }
            let shown = file.strip_prefix(ROOT).unwrap_or(&file).display().to_string();
            let rel = file
                .to_string_lossy()
                .split_once("/userland/")
                .map(|(_, r)| format!("userland/{r}"));
            let wait = bound(&rel.expect("under userland"), "CALL_TIMEOUT_MS");
            assert_eq!(wait, CALLER_WAIT_MS, "{shown}: a caller of the host waits {wait} ms");
            for call in text
                .lines()
                .filter(|l| l.contains("ipc_call(") && !l.trim_start().starts_with("use "))
            {
                let last =
                    call.trim_end().trim_end_matches(';').trim_end_matches(')').rsplit(',').next();
                assert_ne!(
                    last.map(str::trim),
                    Some("0"),
                    "{shown}: a call to the host with no bound"
                );
            }
        }
    }
}

#[test]
fn the_reading_takes_the_literal_and_refuses_anything_else() {
    assert_eq!(bound(&format!("{XHCI}/server/late_line.rs"), "CALLER_WAIT_MS"), CALLER_WAIT_MS);
    assert_eq!(
        bound(&format!("{XHCI}/rings/command/abort.rs"), "ABORT_TIMEOUT_MS"),
        ABORT_TIMEOUT_MS
    );
}
