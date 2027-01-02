// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The Linux box as the test box of a run: each try starts `python3 -` in a
//! box of its own, hands it the script on its input, holds it to its limits
//! with agent_run::watch, and reads the verdict it printed. A box that does
//! not start, is killed at its time limit, or ends with no verdict costs the
//! try, with the reason in words.

use agent_run::tide::Clock;
use agent_run::watch::{watch, Child, Limits};
use agent_run::{BoxEnd, Lang, Sealed, TestBox, Verdict};

use crate::script;

/// The errnos the start of a box comes back with, negative.
pub const ENOENT: i64 = -2;
pub const EPERM: i64 = -1;
pub const EEXIST: i64 = -17;
pub const EACCES: i64 = -13;
/// A stdin queue that is full: feed again once the box has read.
pub const EBUSY: i64 = -16;

/// The most bytes handed to the input of the box at once.
pub const FEED_BYTES: usize = 32 * 1024;
/// How many times a full input is waited out before the box is given up.
pub const FEED_TRIES: u32 = 200;

/// The limits of one run of the sealed test.
pub const LIMITS: Limits = Limits { wall_ms: 120_000, output_bytes: 256 * 1024, slice_ms: 200 };

/// The limits of a run in `lang`: a Rust test is built by rustc first, which
/// took 9 s on the host where a C build took 0.2 s, so it has five times
/// the time; a Go test build with its library prebuilt took 0.7 s at most
/// on the host, and has the time of C.
pub fn limits(lang: Lang) -> Limits {
    match lang {
        Lang::Rust => Limits { wall_ms: 600_000, ..LIMITS },
        Lang::Python | Lang::C | Lang::Go => LIMITS,
    }
}

/// What the box prints when the image of the toolchain is not installed
/// (capsule_linux terminal_launch/within.rs).
pub const NOT_IN_IMAGE: &str = "[LINUX] not started in its image";

/// A box started, as its parent reaches it.
pub trait Boxed: Child {
    /// Queues `bytes` on the input of the box; an empty write closes it.
    /// The bytes taken, or the negative errno.
    fn feed(&mut self, bytes: &[u8]) -> i64;
}

/// Starts a box running `python3 -`.
pub trait Starter {
    fn start(&mut self) -> Result<Box<dyn Boxed>, i64>;

    /// Starts the box of `lang`: the python3 of the strict box for Python,
    /// the shell of the image of its toolchain in the same strict box for
    /// the others. One that cannot says ENOENT.
    fn start_in(&mut self, lang: Lang) -> Result<Box<dyn Boxed>, i64> {
        match lang {
            Lang::Python => self.start(),
            _ => Err(ENOENT),
        }
    }
}

/// Why the box of `lang` did not start, in words.
pub fn not_started_in(lang: Lang, errno: i64) -> &'static str {
    match (lang, errno) {
        (Lang::Rust, ENOENT) => {
            "this image has no Linux box, or the agent starts no Rust box in it"
        }
        (Lang::C, ENOENT) => "this image has no Linux box, or the agent starts no C box in it",
        (Lang::Go, ENOENT) => "this image has no Linux box, or the agent starts no Go box in it",
        _ => not_started(errno),
    }
}

/// Why a box did not start, in words.
pub fn not_started(errno: i64) -> &'static str {
    match errno {
        ENOENT => "this image has no Linux box",
        EPERM => {
            "the agent may not start the box: it holds ProcessSpawn in a development image only"
        }
        EEXIST => "another Linux box is running, and only one runs at a time",
        EACCES => "the Linux box is turned off in this setup",
        _ => "the Linux box did not start",
    }
}

/// The test box of one run: its sealed test, the word of its verdicts, and
/// the count of tries, so each try has a word of its own.
pub struct SealedBox<'a> {
    pub starter: &'a mut dyn Starter,
    pub clock: &'a mut dyn Clock,
    pub sealed: Sealed,
    pub word: String,
    pub limits: Limits,
    pub lang: Lang,
    tries: u32,
}

impl<'a> SealedBox<'a> {
    pub fn new(
        starter: &'a mut dyn Starter,
        clock: &'a mut dyn Clock,
        sealed: Sealed,
        word: &str,
    ) -> Self {
        SealedBox {
            starter,
            clock,
            sealed,
            word: word.into(),
            limits: LIMITS,
            lang: Lang::Python,
            tries: 0,
        }
    }

    /// The box, for a run in `lang`, with its limits.
    pub fn in_lang(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self.limits = limits(lang);
        self
    }

    /// The word of the verdict of the next try.
    pub fn next_word(&self) -> String {
        format!("{}-{}", self.word, self.tries + 1)
    }
}

impl TestBox for SealedBox<'_> {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        let (path, text) = (self.sealed.path.clone(), self.sealed.text.clone());
        self.run_test(files, &path, &text, true)
    }

    /// The check of an objection of the reviewer: its test run as the
    /// sealed test is, in a box of its own, with a word of its own.
    fn check(
        &mut self,
        files: &[(String, Vec<u8>)],
        test: (&str, &str),
    ) -> Result<Verdict, BoxEnd> {
        self.run_test(files, test.0, test.1, false)
    }
}

impl SealedBox<'_> {
    fn run_test(
        &mut self,
        files: &[(String, Vec<u8>)],
        test_path: &str,
        test_text: &str,
        sealed: bool,
    ) -> Result<Verdict, BoxEnd> {
        let word = self.next_word();
        self.tries += 1;
        let text = match script::build_for(self.lang, test_path) {
            Some(build) => script::driver_sh(build, files, test_path, test_text, &word, sealed),
            None => script::driver(files, test_path, test_text, &word),
        };
        let start = self.clock.now_ms();
        let lang = self.lang;
        let mut child = self.starter.start_in(lang).map_err(|e| BoxEnd {
            why: not_started_in(lang, e),
            started: false,
            exit: e as i32,
        })?;
        let early = feed(child.as_mut(), text.as_bytes(), self.limits)?;
        let mut ended = watch(child.as_mut(), self.clock, self.limits)?;
        let mut output = early;
        output.append(&mut ended.output);
        let duration_ms = self.clock.now_ms().saturating_sub(start).min(u64::from(u32::MAX)) as u32;
        let v = script::verdict(&output, &word).map_err(|why| BoxEnd {
            why: if String::from_utf8_lossy(&output).contains(NOT_IN_IMAGE) {
                match self.lang {
                    Lang::Rust => "the rust image is not installed: install it from the stick",
                    Lang::C => "the gcc image is not installed: install it from the stick",
                    Lang::Go => "the go image is not installed: install it from the stick",
                    Lang::Python => "the box did not start in its image",
                }
            } else if String::from_utf8_lossy(&output).contains(script::NO_GO_STD) {
                "the go image carries no prebuilt standard library, and a Go test build \
                 does not fit the box without it: install a go image that carries it"
            } else if ended.exit == 0 {
                why
            } else {
                "the box ended before its verdict"
            },
            started: true,
            exit: ended.exit,
        })?;
        Ok(Verdict {
            passed: v.passed,
            failed: v.failed,
            duration_ms,
            said: v.said,
            sealed_digest: v.sealed,
        })
    }
}

/// Hands `bytes` to the box and closes its input, draining what it prints
/// meanwhile; that output is returned for the verdict.
fn feed(child: &mut dyn Boxed, bytes: &[u8], limits: Limits) -> Result<Vec<u8>, BoxEnd> {
    let mut early = Vec::new();
    let mut buf = [0u8; 4096];
    let mut at = 0;
    let mut waits = 0;
    loop {
        let piece = &bytes[at..(at + FEED_BYTES).min(bytes.len())];
        let n = child.feed(piece);
        if n == EBUSY || (n == 0 && !piece.is_empty()) {
            waits += 1;
            if waits > FEED_TRIES {
                child.kill();
                return Err(BoxEnd {
                    why: "the box took none of its input",
                    started: true,
                    exit: -9,
                });
            }
            loop {
                let got = child.drain(&mut buf).min(buf.len());
                if got == 0 {
                    break;
                }
                if early.len() + got > limits.output_bytes {
                    child.kill();
                    return Err(BoxEnd {
                        why: "it printed more than its output limit",
                        started: true,
                        exit: -9,
                    });
                }
                early.extend_from_slice(&buf[..got]);
            }
            if let Ok(Some(exit)) = child.wait(limits.slice_ms.min(50)) {
                return Err(BoxEnd {
                    why: "the box ended before it read its script",
                    started: true,
                    exit,
                });
            }
            continue;
        }
        if n < 0 {
            child.kill();
            return Err(BoxEnd {
                why: "the input of the box was refused",
                started: true,
                exit: n as i32,
            });
        }
        if piece.is_empty() {
            return Ok(early);
        }
        at += (n as usize).min(piece.len());
        waits = 0;
    }
}
