// NONOS Operating System (AGPL-3.0-or-later)
//! The enqueue wakes the owner of the inbox (nonos_inbox/enqueue_wake.rs),
//! and `try_enqueue_strict` does it after the message is in, on every path
//! that put one in: read from the source, as no host build holds the
//! registry the function needs.

use super::enqueue_wake::woken;

const KERNEL: u32 = 0;
const SOURCE: &str = include_str!("../../../../../../src/ipc/nonos_inbox/enqueue.rs");

#[test]
fn a_message_that_went_in_wakes_its_owner() {
    assert_eq!(woken(80, KERNEL, true), Some(80));
}

#[test]
fn a_refused_message_wakes_nobody_and_a_kernel_inbox_has_no_owner_to_wake() {
    assert_eq!(woken(80, KERNEL, false), None);
    assert_eq!(woken(KERNEL, KERNEL, true), None);
}

/// The body of `try_enqueue_strict`, from its signature to the end of the file.
fn body() -> &'static str {
    let at = SOURCE.find("pub fn try_enqueue_strict(").expect("the function");
    let end = SOURCE[at..].find("\nfn ").map_or(SOURCE.len(), |n| at + n);
    &SOURCE[at..end]
}

#[test]
fn the_strict_enqueue_wakes_after_the_message_is_in_and_returns_what_it_got() {
    let b = body();
    let put = b.find("inbox.try_enqueue(msg)").expect("the enqueue");
    let ask = b.find("woken(owner, KERNEL_OWNER, sent.is_ok())").expect("the wake rule asked");
    let wake = b.find("crate::sched::wake_process(pid)").expect("the wake");
    assert!(put < ask && ask < wake, "enqueue, then the rule, then the wake");
    assert_eq!(b.matches("try_enqueue(").count(), 1, "one enqueue, the one followed by the wake");
    let tail = b[wake..].trim_end().trim_end_matches('}').trim_end();
    assert!(tail.ends_with("sent"), "the result of the enqueue is returned after the wake");
}
