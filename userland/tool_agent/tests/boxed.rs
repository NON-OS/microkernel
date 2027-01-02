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

//! The box as the test box of a run, against stand-in boxes: a start the
//! kernel refuses says why in words, the script reaches the box whole in
//! pieces and its input is closed, a full input is waited out, a box that
//! never ends is killed at its time limit, and only the verdict of the word
//! of the try counts.

use std::cell::RefCell;
use std::rc::Rc;

use agent_run::tide::Clock;
use agent_run::watch::Child;
use agent_run::{Lang, Sealed, TestBox};
use nonos_agent::boxed::{
    limits, Boxed, SealedBox, Starter, EACCES, EBUSY, EEXIST, ENOENT, EPERM, FEED_BYTES, LIMITS,
};
use nonos_agent::script::TAG;

/// What the stand-in box does once its input is closed.
#[derive(Clone, Copy, PartialEq)]
enum Then {
    /// Prints the verdict of the word it was given, and exits.
    Verdict { passed: u32, failed: u32, exit: i32 },
    /// Exits with nothing printed.
    Silent(i32),
    /// Never ends.
    Hangs,
}

#[derive(Default)]
struct Seen {
    fed: Vec<Vec<u8>>,
    killed: bool,
    started: u32,
    langs: Vec<Lang>,
}

struct FakeBox {
    seen: Rc<RefCell<Seen>>,
    then: Then,
    busy: u32,
    closed: bool,
    out: Vec<u8>,
    sealed: [u8; 32],
}

impl Child for FakeBox {
    fn wait(&mut self, _ms: u32) -> Result<Option<i32>, &'static str> {
        if self.seen.borrow().killed {
            return Ok(Some(-9));
        }
        Ok(match (self.closed, self.then) {
            (true, Then::Verdict { exit, .. }) | (true, Then::Silent(exit)) => Some(exit),
            _ => None,
        })
    }
    fn drain(&mut self, buf: &mut [u8]) -> usize {
        let n = self.out.len().min(buf.len());
        buf[..n].copy_from_slice(&self.out[..n]);
        self.out.drain(..n);
        n
    }
    fn kill(&mut self) {
        self.seen.borrow_mut().killed = true;
    }
}

impl Boxed for FakeBox {
    fn feed(&mut self, bytes: &[u8]) -> i64 {
        if self.busy > 0 {
            self.busy -= 1;
            return EBUSY;
        }
        self.seen.borrow_mut().fed.push(bytes.to_vec());
        if bytes.is_empty() {
            self.closed = true;
            let script: Vec<u8> = self.seen.borrow().fed.concat();
            let script = String::from_utf8(script).unwrap();
            let word = script
                .split(&format!("{TAG} "))
                .nth(1)
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
                .to_string();
            if let Then::Verdict { passed, failed, exit } = self.then {
                let hex: String = self.sealed.iter().map(|b| format!("{b:02x}")).collect();
                self.out.extend_from_slice(b"| test_add (test_calc.T) ... ok\n");
                self.out.extend_from_slice(
                    format!(
                        "{TAG} {word} passed={passed} failed={failed} sealed={hex} exit={exit}\n"
                    )
                    .as_bytes(),
                );
            }
        }
        bytes.len() as i64
    }
}

struct Start {
    seen: Rc<RefCell<Seen>>,
    refuse: Option<i64>,
    then: Then,
    busy: u32,
    sealed: [u8; 32],
}

impl Starter for Start {
    fn start_in(&mut self, lang: Lang) -> Result<Box<dyn Boxed>, i64> {
        self.seen.borrow_mut().langs.push(lang);
        self.start()
    }
    fn start(&mut self) -> Result<Box<dyn Boxed>, i64> {
        if let Some(e) = self.refuse {
            return Err(e);
        }
        self.seen.borrow_mut().started += 1;
        self.seen.borrow_mut().fed.clear();
        Ok(Box::new(FakeBox {
            seen: self.seen.clone(),
            then: self.then,
            busy: self.busy,
            closed: false,
            out: vec![],
            sealed: self.sealed,
        }))
    }
}

struct Tick(u64);
impl Clock for Tick {
    fn now_ms(&mut self) -> u64 {
        self.0 += 100;
        self.0
    }
}

fn sealed() -> Sealed {
    Sealed::new("test_calc.py", "import calc\n")
}

fn start(then: Then) -> Start {
    Start { seen: Rc::default(), refuse: None, then, busy: 0, sealed: sealed().digest }
}

fn files(n: usize) -> Vec<(String, Vec<u8>)> {
    vec![("calc.py".into(), vec![b'#'; n])]
}

#[test]
fn a_verdict_of_the_word_of_the_try_is_the_verdict_of_the_run() {
    let mut s = start(Then::Verdict { passed: 2, failed: 0, exit: 0 });
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "run7");
    assert_eq!(b.next_word(), "run7-1");
    let v = b.run(&files(10)).unwrap();
    assert_eq!((v.passed, v.failed), (2, 0));
    assert_eq!(v.sealed_digest, sealed().digest);
    assert!(v.said.contains("test_add"));
    assert!(v.duration_ms > 0);
    assert_eq!(b.next_word(), "run7-2", "each try has a word of its own");
}

#[test]
fn the_script_reaches_the_box_whole_in_pieces_and_its_input_is_closed() {
    let mut s = start(Then::Verdict { passed: 1, failed: 0, exit: 0 });
    let seen = s.seen.clone();
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
    b.run(&files(3 * FEED_BYTES)).unwrap();
    let fed = &seen.borrow().fed;
    assert!(fed.len() >= 4, "{} pieces", fed.len());
    assert!(fed[..fed.len() - 1].iter().all(|p| !p.is_empty() && p.len() <= FEED_BYTES));
    assert!(fed.last().unwrap().is_empty(), "the input is closed last");
    let script = String::from_utf8(fed.concat()).unwrap();
    assert!(script.contains("subprocess.run") && script.contains("b'test_calc.py'"));
}

#[test]
fn a_full_input_is_waited_out() {
    let mut s = start(Then::Verdict { passed: 1, failed: 0, exit: 0 });
    s.busy = 5;
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
    assert_eq!(b.run(&files(10)).unwrap().passed, 1);
}

#[test]
fn an_input_that_stays_full_gives_the_box_up() {
    let mut s = start(Then::Verdict { passed: 1, failed: 0, exit: 0 });
    s.busy = u32::MAX;
    let seen = s.seen.clone();
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
    let end = b.run(&files(10)).unwrap_err();
    assert_eq!(end.why, "the box took none of its input");
    assert!(seen.borrow().killed);
}

#[test]
fn each_refused_start_says_why_in_words() {
    for (e, words) in [
        (ENOENT, "this image has no Linux box"),
        (
            EPERM,
            "the agent may not start the box: it holds ProcessSpawn in a development image only",
        ),
        (EEXIST, "another Linux box is running, and only one runs at a time"),
        (EACCES, "the Linux box is turned off in this setup"),
        (-5, "the Linux box did not start"),
    ] {
        let mut s = start(Then::Silent(0));
        s.refuse = Some(e);
        let mut clock = Tick(0);
        let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
        let end = b.run(&files(1)).unwrap_err();
        assert_eq!((end.why, end.started, end.exit), (words, false, e as i32));
    }
}

#[test]
fn a_box_that_never_ends_is_killed_at_its_time_limit() {
    let mut s = start(Then::Hangs);
    let seen = s.seen.clone();
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
    let end = b.run(&files(1)).unwrap_err();
    assert_eq!(end.why, "killed at its time limit");
    assert_eq!(end.exit, -9);
    assert!(seen.borrow().killed);
}

#[test]
fn a_box_that_ends_with_no_verdict_says_so_by_its_exit() {
    let mut s = start(Then::Silent(0));
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
    assert_eq!(b.run(&files(1)).unwrap_err().why, "the box printed no verdict of this run");
    let mut s = start(Then::Silent(137));
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "w");
    let end = b.run(&files(1)).unwrap_err();
    assert_eq!((end.why, end.exit), ("the box ended before its verdict", 137));
}

/// The check of an objection runs in a box of its own, as the sealed test
/// does: its own test file is laid and run, with a word of its own.
#[test]
fn a_check_runs_its_own_test_in_a_box_of_its_own() {
    let check = ("objection_check.py", "import calc\nprint('check')\n");
    let mut s = start(Then::Verdict { passed: 1, failed: 0, exit: 0 });
    s.sealed = nonos_hash::sha256(check.1.as_bytes());
    let seen = s.seen.clone();
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "run3");
    let v = b.check(&files(10), check).unwrap();
    assert_eq!((v.passed, v.failed), (1, 0));
    assert_eq!(v.sealed_digest, nonos_hash::sha256(check.1.as_bytes()));
    let script = String::from_utf8(seen.borrow().fed.concat()).unwrap();
    assert!(
        script.contains("b'objection_check.py'") && script.contains("b'objection_check'"),
        "{script}"
    );
    assert!(!script.contains("b'test_calc.py'"), "the sealed test is not what the check runs");
    assert!(script.contains(&format!("{TAG} run3-1 ")), "the word of the check");
    assert_eq!(b.next_word(), "run3-2");
    assert_eq!(seen.borrow().started, 1);
}

/// A box of Rust starts as the box of Rust, with the shell script that
/// builds with rustc and the longer time a build takes.
#[test]
fn a_box_of_a_language_starts_its_own_box_with_its_script_and_time() {
    let mut s = start(Then::Verdict { passed: 2, failed: 0, exit: 0 });
    let seen = s.seen.clone();
    let mut clock = Tick(0);
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "r").in_lang(Lang::Rust);
    assert_eq!(b.limits, limits(Lang::Rust));
    assert!(b.limits.wall_ms > LIMITS.wall_ms);
    assert_eq!(b.run(&files(10)).unwrap().passed, 2);
    assert_eq!(seen.borrow().langs, vec![Lang::Rust]);
    let script = String::from_utf8(seen.borrow().fed.concat()).unwrap();
    assert!(
        script.contains("rustc --edition 2021 --test") && script.contains("sha256sum"),
        "{script}"
    );
    assert!(!script.contains("subprocess.run"), "no python in the box of Rust");
    let mut s = start(Then::Verdict { passed: 1, failed: 0, exit: 0 });
    let seen = s.seen.clone();
    let mut b = SealedBox::new(&mut s, &mut clock, sealed(), "p");
    b.run(&files(10)).unwrap();
    assert_eq!(seen.borrow().langs, vec![Lang::Python], "python by default");
}

/// A Rust box whose image is not installed says which, in words.
#[test]
fn a_box_in_an_image_not_installed_says_which() {
    struct NoImage;
    impl Starter for NoImage {
        fn start(&mut self) -> Result<Box<dyn Boxed>, i64> {
            self.start_in(Lang::Rust)
        }
        fn start_in(&mut self, _: Lang) -> Result<Box<dyn Boxed>, i64> {
            let seen: Rc<RefCell<Seen>> = Rc::default();
            Ok(Box::new(FakeBox {
                seen,
                then: Then::Silent(1),
                busy: 0,
                closed: false,
                out: b"[LINUX] not started in its image\n".to_vec(),
                sealed: [0; 32],
            }))
        }
    }
    let mut clock = Tick(0);
    let mut n = NoImage;
    let mut b = SealedBox::new(&mut n, &mut clock, sealed(), "n").in_lang(Lang::Rust);
    let end = b.run(&files(1)).unwrap_err();
    assert_eq!(end.why, "the rust image is not installed: install it from the stick");
}

/// A Go box in an image that carries no prebuilt library says so, in words.
#[test]
fn a_go_box_without_the_prebuilt_library_says_so() {
    struct NoStd(Rc<RefCell<Seen>>);
    impl Starter for NoStd {
        fn start(&mut self) -> Result<Box<dyn Boxed>, i64> {
            self.start_in(Lang::Go)
        }
        fn start_in(&mut self, lang: Lang) -> Result<Box<dyn Boxed>, i64> {
            self.0.borrow_mut().langs.push(lang);
            Ok(Box::new(FakeBox {
                seen: self.0.clone(),
                then: Then::Silent(112),
                busy: 0,
                closed: false,
                out: format!("{}\n", nonos_agent::script::NO_GO_STD).into_bytes(),
                sealed: [0; 32],
            }))
        }
    }
    let mut clock = Tick(0);
    let mut n = NoStd(Rc::default());
    let seen = n.0.clone();
    let mut b = SealedBox::new(&mut n, &mut clock, sealed(), "g").in_lang(Lang::Go);
    let end = b.run(&files(1)).unwrap_err();
    assert_eq!(
        end.why,
        "the go image carries no prebuilt standard library, and a Go test build does not fit \
         the box without it: install a go image that carries it"
    );
    assert_eq!(seen.borrow().langs, vec![Lang::Go]);
    assert_eq!(limits(Lang::Go).wall_ms, 120_000);
}

/// The box of a program test builds the program as ./prog first, with the
/// files beside it; the box of a library test does not.
#[test]
fn a_program_box_builds_prog_before_its_test() {
    let fed = |test: &str| {
        let sealed = Sealed::new(test, "int main(void) { return 0; }\n");
        let mut s = start(Then::Verdict { passed: 1, failed: 0, exit: 0 });
        s.sealed = sealed.digest;
        let seen = s.seen.clone();
        let mut clock = Tick(0);
        let files = vec![("calc.c".to_string(), b"int add(int a, int b);\n".to_vec())];
        let mut b = SealedBox::new(&mut s, &mut clock, sealed, "c").in_lang(Lang::C);
        let _ = b.run(&files);
        let all: Vec<u8> = seen.borrow().fed.concat();
        String::from_utf8_lossy(&all).to_string()
    };
    let program = fed("test_main.c");
    assert!(
        program
            .contains("gcc -O0 -std=c11 -o prog 'calc.c' && gcc -O0 -std=c11 -o t 'test_main.c'"),
        "{program}"
    );
    let library = fed("test_calc.c");
    assert!(!library.contains("-o prog") && library.contains("-o t 'test_calc.c'"), "{library}");
}
