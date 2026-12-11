// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

extern crate alloc;
extern crate self as nonos_libc;

use std::cell::RefCell;
use std::rc::Rc;

use capture::{After, Capture};
use command::output::Output;

pub const TAG_STDOUT: u8 = 1;
pub const TAG_STDERR: u8 = 2;

mod command {
    pub mod dispatch {
        pub const REDIRECT_MAX: usize = 1 << 20;

        pub fn write_out(_: u32, _: &[u8], _: &[u8], _: bool) -> Result<(), &'static str> {
            panic!("a build capture must not write a redirected file")
        }

        pub fn not_written(_: &[u8], _: &str) -> Vec<u8> {
            panic!("unexpected write error")
        }

        pub fn wrote_to(_: &[u8]) -> Vec<u8> {
            panic!("unexpected file written")
        }
    }

    pub mod output {
        #[derive(Default)]
        pub struct Output<'a> {
            pub screen: Vec<u8>,
            pub errors: Vec<u8>,
            scope: core::marker::PhantomData<&'a ()>,
        }

        impl Output<'_> {
            pub fn feed_raw(&mut self, line: &[u8]) {
                self.screen.extend_from_slice(line);
            }

            pub fn writeln_error(&mut self, line: &[u8]) {
                self.errors.extend_from_slice(line);
            }

            pub fn writeln(&mut self, _: &[u8]) {
                panic!("unexpected file status")
            }
        }
    }
}

#[path = "../../capsule_terminal/src/jobs/capture.rs"]
mod capture;

struct Built(Rc<RefCell<Vec<u8>>>);

impl After for Built {
    fn done(self: Box<Self>, owner: u32, held: Vec<u8>, status: i32, _: &mut Output<'_>) -> bool {
        assert_eq!((owner, status), (7, 0));
        *self.0.borrow_mut() = held;
        true
    }
}

#[test]
fn build_delivers_binary_stdout_and_displays_diagnostics() {
    let binary = Rc::new(RefCell::new(Vec::new()));
    let mut capture = Capture::then(7, Box::new(Built(Rc::clone(&binary)))).split_by(b"linux");
    let mut out = Output::default();
    capture.route(b"[LINUX] process 2 exited, status 0\n", &mut out);
    capture.route(&[TAG_STDOUT, 0x7f, b'E', b'L'], &mut out);
    capture.route(&[TAG_STDERR, b'o', b'k'], &mut out);
    capture.route(&[TAG_STDOUT, b'F', 0], &mut out);
    assert!(capture.finish(&mut out, 0));
    assert_eq!(&*binary.borrow(), b"\x7fELF\0");
    assert_eq!(out.screen, b"[LINUX] process 2 exited, status 0\nok");
    assert!(out.errors.is_empty());
}

#[test]
fn dev_null_still_discards_output() {
    let mut capture = Capture::discard().split_by(b"linux");
    let mut out = Output::default();
    capture.route(&[TAG_STDOUT, b'x'], &mut out);
    capture.route(&[TAG_STDERR, b'y'], &mut out);
    capture.interrupted(&mut out);
    assert!(capture.finish(&mut out, 0));
    assert_eq!(out.screen, b"y");
}
