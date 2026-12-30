// NONOS Operating System (AGPL-3.0-or-later)
//! What a capsule printed lies in its own `stdout.<pid>`, for a parent to
//! drain, and most have no parent that does: it fills once with the lines
//! of the capsule and stays full. The stuck line counted those lines as
//! messages the capsule left unread, named programs that read every request
//! they got (the Terminal, the disk driver), and spent the programs a boot
//! may name on them. The scan passes them over, as it passes the answers of
//! calls, and says the inbox of the oldest message it does count.

use super::output_name::is_output;
use super::own_names::{requests, stderr, stdin, stdout};

#[test]
fn the_output_of_a_capsule_is_passed_over_and_its_requests_and_input_are_not() {
    assert!(is_output(&stdout(70)) && is_output(&stderr(70)));
    assert!(!is_output(&requests(70)) && !is_output(&stdin(70)));
    assert!(!is_output("answers.70") && !is_output("stdout.") && !is_output("stdout.7x"));
    assert!(!is_output("driver.stdout.70") && !is_output("stdoutx.70"));
}

#[test]
fn the_scan_passes_over_output_and_names_the_inbox_it_counts() {
    const SCAN: &str = include_str!("../../../../src/ipc/nonos_inbox/stuck_scan.rs");
    const LOOK: &str = include_str!("../../../../src/process/stuck/look.rs");
    assert!(SCAN.contains("|| is_answers(name) || is_output(name) {"));
    assert!(SCAN.contains("f(owner, oldest, len, name);"));
    assert!(LOOK.contains("say(now, now.saturating_sub(oldest), owner, &inbox.0[..inbox.1]);"));
    assert!(LOOK.contains("line(&mut out, waited, inbox, &hops[..len], ring)"));
}
