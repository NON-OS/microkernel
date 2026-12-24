// NONOS Operating System (AGPL-3.0-or-later)
//! What a `[CAP-DENY]` line becomes on the console (src/sys/serial/
//! cap_deny_line.rs): a caller-chosen name cannot end the line, write a
//! second one or move the cursor, and a long one is cut and marked.

#[path = "../../../../../src/sys/serial/cap_deny_line.rs"]
mod cap_deny_line;

use cap_deny_line::{clean, MAX};

fn shown(line: &[u8]) -> Vec<u8> {
    let mut out = [0u8; MAX];
    let n = clean(line, &mut out);
    out[..n].to_vec()
}

#[test]
fn a_plain_line_is_shown_as_it_is() {
    let line = b"[CAP-DENY] pid=7 (net.tor) lookup systems.nonos.power: not listed";
    assert_eq!(shown(line), line.to_vec());
}

#[test]
fn every_control_byte_is_replaced() {
    let line = b"[CAP-DENY] lookup a\r\n[CAP-DENY] forged\x1b[2J\x00\x7f\x1f end";
    let out = shown(line);
    assert_eq!(out.len(), line.len());
    assert!(out.iter().all(|&b| (0x20..0x7f).contains(&b)), "{out:?}");
    assert_eq!(out.iter().filter(|&&b| b == b'?').count(), 6);
    assert!(out.ends_with(b"? end"));
}

#[test]
fn a_long_line_is_cut_at_max_and_marked() {
    let mut line = b"[CAP-DENY] lookup ".to_vec();
    line.extend(std::iter::repeat_n(b'a', 2 * MAX));
    let out = shown(&line);
    assert_eq!(out.len(), MAX);
    assert_eq!(out[MAX - 1], b'~');
    assert_eq!(out[..MAX - 1], line[..MAX - 1]);
    let exact = vec![b'b'; MAX];
    assert_eq!(shown(&exact), exact, "a line of exactly MAX bytes is not marked");
}

/// The kernel side, which takes a lock and the clock and so runs only in
/// the kernel: it admits the cleaned bytes under the log echo's budget
/// (log_budget holds that), stops a line over it, and prints the cleaned
/// buffer, never the caller's line.
#[test]
fn the_kernel_writes_the_cleaned_line_under_the_budget() {
    let src = include_str!("../../../../../src/sys/serial/cap_deny.rs");
    let body = &src[src.find("pub fn cap_deny(line: &str) {").expect("the helper")..];
    let at = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s} in {body}"));
    assert!(at("clean(line.as_bytes(), &mut buf)") < at("admit(&buf[..n]"));
    assert!(at("admit(&buf[..n]") < at("Echo::Not => return"));
    assert!(at("Echo::Not => return") < at("super::println(&buf[..n])"));
    assert!(at("note(&buf[..n])") < at("admit(&buf[..n]"), "a repeat is told by its clean line");
    assert!(body.contains("from_utf8(&buf[..n])"), "a repeat's count follows its clean line");
    assert_eq!(body.matches("println(").count(), 3, "the held count, a repeat and the line");
    assert!(body.contains("tag(&buf[..n])"), "the held count names the cleaned line's tag");
    assert!(!body.contains("line.as_bytes())") || body.matches("line.as_bytes()").count() == 1);
    assert!(src.contains("#[path = \"../../log/backend/serial_budget.rs\"]"));
}
