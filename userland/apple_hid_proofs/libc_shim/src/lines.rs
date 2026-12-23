// NONOS Operating System (AGPL-3.0-or-later)
//! The console lines of the driver, kept so a test can read every one.

use std::cell::RefCell;

thread_local! {
    static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn debug_line(line: &[u8]) -> i64 {
    LINES.with(|l| l.borrow_mut().push(String::from_utf8_lossy(line).into_owned()));
    line.len() as i64
}

/// Every line said since the last take, in order.
pub fn take_lines() -> Vec<String> {
    LINES.with(|l| std::mem::take(&mut *l.borrow_mut()))
}
