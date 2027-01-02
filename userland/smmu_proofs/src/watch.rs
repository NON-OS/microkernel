// NONOS Operating System (AGPL-3.0-or-later)
//! The lines the driver wrote to the log, each thread its own.

use std::cell::RefCell;

thread_local! {
    pub static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn println(line: &[u8]) {
    Line::new().str(line).end();
}

/// A line of the log.
pub struct Line(String);

impl Line {
    pub fn new() -> Self {
        Line(String::new())
    }
    pub fn str(&mut self, text: &[u8]) -> &mut Self {
        self.0 += std::str::from_utf8(text).unwrap();
        self
    }
    pub fn dec(&mut self, value: u64) -> &mut Self {
        self.0 += &value.to_string();
        self
    }
    pub fn hex(&mut self, value: u64) -> &mut Self {
        self.0 += &format!("{value:#x}");
        self
    }
    pub fn end(&mut self) {
        LOG.with_borrow_mut(|log| log.push(std::mem::take(&mut self.0)));
    }
}
