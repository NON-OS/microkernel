// NONOS Operating System (AGPL-3.0-or-later)
//! The console of the kernel, kept so a test can read what was said.

pub mod serial {
    use std::sync::Mutex;

    pub static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());

    #[derive(Default)]
    pub struct Line(String);

    impl Line {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn str(&mut self, text: &[u8]) -> &mut Self {
            self.0.push_str(std::str::from_utf8(text).unwrap());
            self
        }
        pub fn hex(&mut self, value: u64) -> &mut Self {
            self.0.push_str(&format!("{value:#x}"));
            self
        }
        pub fn dec(&mut self, value: u64) -> &mut Self {
            self.0.push_str(&value.to_string());
            self
        }
        pub fn end(&self) {
            SAID.lock().unwrap().push(self.0.clone());
        }
    }
}
