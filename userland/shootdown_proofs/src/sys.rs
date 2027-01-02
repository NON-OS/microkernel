// NONOS Operating System (AGPL-3.0-or-later)
//! The serial log, kept by the thread that writes it.

pub mod boot_log {
    pub fn ok(_tag: &str, _text: &str) {}
}

pub mod serial {
    use std::cell::RefCell;

    thread_local! {
        pub static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    #[derive(Default)]
    pub struct Line(String);

    impl Line {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn str(&mut self, text: &[u8]) -> &mut Self {
            self.0 += std::str::from_utf8(text).unwrap();
            self
        }

        pub fn dec(&mut self, n: u64) -> &mut Self {
            self.0 += &n.to_string();
            self
        }

        pub fn end(&mut self) {
            SAID.with_borrow_mut(|said| said.push(std::mem::take(&mut self.0)));
        }
    }
}
