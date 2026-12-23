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

//! Where the NVMe driver answers (NKA-2026-111): the client of the kernel,
//! pid 0, on the kernel reply endpoint; every other sender, refused or
//! served, at its own pid, so no capsule can put a reply in the kernel
//! inbox. Every reply the driver sends goes through that one choice.

use crate::reply_dest::{dest, Dest};

const SERVER: &str = "../capsule_driver_nvme/src/server";

fn sources() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).expect("the server sources") {
            let p = e.expect("an entry").path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push((p.display().to_string(), std::fs::read_to_string(&p).expect("a source")));
            }
        }
    }
    let mut out = Vec::new();
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SERVER), &mut out);
    out
}

#[test]
fn only_the_kernel_is_answered_on_the_kernel_endpoint() {
    assert_eq!(dest(0), Dest::Kernel);
    for pid in (1..=70_000u32).chain([u32::MAX - 1, u32::MAX]) {
        assert_eq!(dest(pid), Dest::Sender(pid));
    }
}

#[test]
fn every_reply_goes_through_the_one_choice() {
    let all = sources();
    assert!(all.len() > 10);
    for (path, text) in &all {
        if path.ends_with("reply_to.rs") {
            continue;
        }
        assert!(!text.contains("mk_ipc_send("), "{path} sends on its own");
        assert!(!text.contains("KERNEL_REPLY_ENDPOINT"), "{path} names the kernel endpoint");
    }
    let runner = &all.iter().find(|(p, _)| p.ends_with("runner.rs")).expect("the runner").1;
    let serving =
        runner.find("super::reply_to::serving(sender_pid);").expect("the sender recorded");
    assert!(serving < runner.find("decode_request(").expect("the decode"), "before any reply");
}
