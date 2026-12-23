// NONOS Operating System (AGPL-3.0-or-later)
//! The wake the trampoline asks for; no process waits in these tests.

pub mod scheduler {
    pub mod dispatch {
        pub mod try_wake {
            pub fn try_wake_process(_pid: u32) -> bool {
                true
            }
        }
    }
}
