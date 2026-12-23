// NONOS Operating System (AGPL-3.0-or-later)
//! A lapsed deadline and a nonblocking socket with nothing ready are the
//! raw OS errors Linux gives (toolchain/nonos-std transport/status.rs):
//! ETIMEDOUT and EAGAIN, of the kinds `TimedOut` and `WouldBlock`, and the
//! socket2 of NONOS says them alike. No source of the net layer of std or
//! of that socket2 makes either from a kind alone, with no errno.

use crate::net_status::status::{lapsed, not_ready};
use crate::os_error_tests::number;
use std::io::{self, ErrorKind};
use std::path::Path;

#[path = "../../vendor/socket2-shim/src/lapse.rs"]
mod socket2_lapse;

const NET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../toolchain/nonos-std/sys/net");
const SHIM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../vendor/socket2-shim/src");

#[test]
fn a_lapse_is_etimedout_and_nothing_ready_is_eagain() {
    let lapse = (lapsed().kind(), lapsed().raw_os_error());
    assert_eq!(lapse, (ErrorKind::TimedOut, Some(number("ETIMEDOUT"))));
    let ready = (not_ready().kind(), not_ready().raw_os_error());
    assert_eq!(ready, (ErrorKind::WouldBlock, Some(number("EAGAIN"))));
    assert_eq!(lapsed().to_string(), io::Error::from_raw_os_error(110).to_string());
    let shim = [socket2_lapse::lapsed(), socket2_lapse::not_ready()];
    let std = [lapsed(), not_ready()];
    for (shim, std) in shim.iter().zip(&std) {
        assert_eq!((shim.kind(), shim.raw_os_error()), (std.kind(), std.raw_os_error()));
    }
}

/// The source of every file below `dir`.
pub(crate) fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("the net sources") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("a source");
            out.push((path.display().to_string(), text));
        }
    }
}

/// The places in `text` an `io::Error` of `kind` is made from the kind alone.
pub(crate) fn made_from(text: &str, kind: &str) -> usize {
    let makers = ["Error::from(", "Error::new(", "const_error!("];
    let after = makers.iter().flat_map(|m| text.split(m).skip(1));
    let path = |rest: &str| -> String {
        let rest = rest.trim_start();
        rest.chars().take_while(|c| c.is_alphanumeric() || ":_".contains(*c)).collect()
    };
    after.filter(|rest| path(rest).rsplit("::").next() == Some(kind)).count()
}

#[test]
fn no_net_source_makes_a_lapse_or_a_block_from_its_kind() {
    let mut all = Vec::new();
    sources(Path::new(NET), &mut all);
    sources(Path::new(SHIM), &mut all);
    assert!(all.len() >= 30, "read {} files", all.len());
    for (path, text) in &all {
        for kind in ["TimedOut", "WouldBlock"] {
            assert_eq!(made_from(text, kind), 0, "{path} makes {kind} with no errno");
        }
    }
    let planted = "Err(io::Error::from(\n    io::ErrorKind::WouldBlock))";
    assert_eq!(made_from(planted, "WouldBlock"), 1, "the scan sees a planted one");
    assert_eq!(made_from("io::Error::new(TimedOut, \"x\")", "TimedOut"), 1);
}
