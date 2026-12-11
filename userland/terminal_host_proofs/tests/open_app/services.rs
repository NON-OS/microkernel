// NONOS Operating System (AGPL-3.0-or-later)
//! Terminal state and IPC fixtures for the app command.
use std::cell::Cell;

thread_local! { static REFUSE: Cell<bool> = const { Cell::new(false) }; }

pub(super) fn refuse(value: bool) {
    REFUSE.with(|f| f.set(value));
}

pub mod term {
    pub mod state {
        #[derive(Default)]
        pub struct State {
            pub scrollback: Scrollback,
        }

        #[derive(Default)]
        pub struct Scrollback {
            pub line: Vec<u8>,
        }

        impl Scrollback {
            pub fn push_error(&mut self, line: &[u8]) {
                self.line = line.to_vec();
            }

            pub fn push_line(&mut self, line: &[u8]) {
                self.line = line.to_vec();
            }
        }
    }
}

pub mod world {
    pub mod rooms {
        pub struct Room {
            pub kind: u8,
            pub label: Vec<u8>,
        }

        pub mod call {
            use super::Room;
            pub fn list() -> Result<Vec<Room>, &'static str> {
                Ok(vec![Room { kind: 1, label: b"Wallet".to_vec() }])
            }
            pub fn launch(label: &[u8]) -> Result<(bool, Vec<u8>), &'static str> {
                assert_eq!(label, b"Wallet");
                if crate::services::REFUSE.with(|f| f.get()) {
                    Ok((false, b"Wallet is turned off in setup".to_vec()))
                } else {
                    Ok((true, b"Wallet is opening".to_vec()))
                }
            }
        }
    }
}

pub mod slice {
    pub mod service {
        pub fn service_lookup_into(name: &[u8], _: Option<&mut u32>, pid: Option<&mut u32>) -> i64 {
            if name != b"app.terminal" {
                return -1;
            }
            *pid.unwrap() = 11;
            0
        }
    }
}

pub fn ipc_send_to_pid(pid: u32, frame: &[u8]) -> i64 {
    assert_eq!(pid, 11);
    assert_eq!(frame, b"NCTL\x01\0\x01\0");
    0
}
