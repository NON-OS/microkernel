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
    pub struct Line;

    impl Default for Line {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Line {
        pub fn new() -> Self {
            Self
        }
        pub fn str(&mut self, _: &[u8]) -> &mut Self {
            self
        }
        pub fn hex(&mut self, _: u64) -> &mut Self {
            self
        }
        pub fn dec(&mut self, _: u64) -> &mut Self {
            self
        }
        pub fn end(&mut self) {}
    }
}
