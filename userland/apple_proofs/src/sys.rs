// NONOS Operating System (AGPL-3.0-or-later)
//! The lock and the serial line of the kernel, over the standard library.

pub mod sync {
    use std::sync::{Mutex, MutexGuard};

    pub struct IrqMutex<T>(Mutex<T>);

    impl<T> IrqMutex<T> {
        pub const fn new(value: T) -> Self {
            Self(Mutex::new(value))
        }

        pub fn lock(&self) -> MutexGuard<'_, T> {
            self.0.lock().unwrap_or_else(|e| e.into_inner())
        }
    }
}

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
            self.0.push_str(&String::from_utf8_lossy(text));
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
        pub fn end(&mut self) {
            SAID.lock().unwrap().push(self.0.clone());
        }
    }
}
