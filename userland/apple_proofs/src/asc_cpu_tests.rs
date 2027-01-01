// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor whose CPU the boot loader left halted, over the mailbox
//! model: it says hello only once it runs, and nothing is sent to it before.
//! One already running is woken and never halted. Whatever ends the bring-up
//! of one started here, its CPU is halted before the first run is unmapped.

use std::cell::{Cell, RefCell};

use crate::apple::asc_cpu::*;
use crate::apple::coproc_memory::{CoprocMemory, DmaSpace, Mapped};
use crate::apple::mtp_bring_up::*;
use crate::apple::mtp_hold::{CpuAndMemory, Hold};
use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::SessionError;
use crate::asc_mailbox_tests::Model;
use crate::coproc_memory_tests::{Frames, WINDOW};

const OTHER_BITS: u32 = 1 << 9 | CPU_RUN_LATE;

/// The ASC of one coprocessor, which fills its FIFO when it starts to run.
struct Asc {
    mailbox: Model,
    control: Cell<u32>,
    outbox: Cell<u32>,
    says: RefCell<Vec<(u64, u64)>>,
    log: RefCell<Vec<String>>,
}

impl Asc {
    fn new(control: u32, says: &[(u64, u64)]) -> Self {
        Asc {
            mailbox: Model::new(16),
            control: Cell::new(control),
            outbox: Cell::new(1 << 17),
            says: RefCell::new(says.to_vec()),
            log: RefCell::default(),
        }
    }
    fn did(&self, what: impl Into<String>) {
        self.log.borrow_mut().push(what.into());
    }
    fn runs(&self) -> bool {
        self.control.get() & CPU_RUN != 0
    }
}

impl CpuRegs for &Asc {
    fn read(&self, r: CpuReg) -> u32 {
        match r {
            CPU_CONTROL => self.control.get(),
            CPU_STATUS => u32::from(!self.runs()),
            OUTBOX_CONTROL => self.outbox.get(),
            _ => panic!("no such register"),
        }
    }
    fn write(&self, r: CpuReg, value: u32) {
        match r {
            CPU_CONTROL => {
                self.did(format!("control {value:#x}"));
                self.control.set(value);
                if self.runs() {
                    self.mailbox.to_ap.borrow_mut().extend(self.says.take());
                }
            }
            OUTBOX_CONTROL => {
                self.did("outbox");
                self.outbox.set(value);
            }
            _ => panic!("written and not a register to write"),
        }
    }
    fn barrier(&self) {
        self.did("barrier");
    }
}

/// A domain that says in the log of the ASC when a run leaves it.
struct Space<'a>(&'a Asc);

impl DmaSpace for Space<'_> {
    fn map(&mut self, _: u64, _: u64, _: u64) -> Mapped {
        Mapped::Yes
    }
    fn unmap(&mut self, _: u64, _: u64) -> bool {
        self.0.did("unmap");
        true
    }
}

type Held<'a> = CpuAndMemory<&'a Asc, Space<'a>, Frames>;

fn start(asc: &Asc) -> (BringUp<&Model>, Held<'_>) {
    let memory = CoprocMemory::new(Space(asc), Frames::default(), WINDOW).unwrap();
    let cpu = Cpu::start(asc).unwrap();
    let bring_up = match cpu.started_here() {
        true => BringUp::listen(&asc.mailbox, 0),
        false => BringUp::wake(&asc.mailbox, 0),
    };
    (bring_up, CpuAndMemory { cpu, memory })
}

fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    (kind << 52 | low, 0)
}

const HELLO: (u64, u64) = (1 << 52 | 12 << 16 | 11, 0);

/// Hello, a map with the crash log and syslog, both power states ON, and
/// before the last a buffer for the syslog.
fn all() -> Vec<(u64, u64)> {
    let map = 1 << 51 | 1 << ep::CRASHLOG | 1 << ep::SYSLOG;
    let buffer = (1 << 52 | 2 << 44, u64::from(ep::SYSLOG));
    vec![HELLO, mgmt(8, map), mgmt(7, 0x20), buffer, mgmt(0xb, 0x20)]
}

#[test]
fn a_halted_cpu_is_started_and_its_hello_waited_for_in_silence() {
    let asc = Asc::new(OTHER_BITS, &[]);
    let (bring_up, mut held) = start(&asc);
    let on = format!("control {:#x}", OTHER_BITS | CPU_RUN);
    assert_eq!(*asc.log.borrow(), ["outbox", "barrier", &on]);
    assert_eq!(asc.outbox.get(), 1 << 17 | OUTBOX_ON, "its other bits are kept");
    let Ok(Came::Waking(bring_up)) = bring_up.step(&mut held, 1) else { panic!("not waking") };
    assert!(asc.mailbox.to_iop.borrow().is_empty(), "sent before the hello");
    asc.mailbox.to_ap.borrow_mut().extend(all());
    assert!(matches!(bring_up.step(&mut held, 2), Ok(Came::Up(_))));
    assert_eq!(held.cpu.found_and_left().1, Words { control: OTHER_BITS | CPU_RUN, status: 0 });
}

#[test]
fn one_running_already_is_woken_and_never_halted() {
    let asc = Asc::new(CPU_RUN, &[]);
    let (_, mut held) = start(&asc);
    assert_eq!(asc.mailbox.to_iop.borrow().len(), 1, "the wake");
    held.release();
    assert!(asc.log.borrow().is_empty() && asc.runs(), "a register was written");
}

#[test]
fn nothing_at_the_window_is_not_a_cpu() {
    let asc = Asc::new(u32::MAX, &[]);
    assert!(Cpu::start(&asc).is_err());
    assert!(asc.log.borrow().is_empty());
}

/// What was done after the start, and whether the CPU was left running.
fn ending(says: &[(u64, u64)], now: u64) -> (Option<BringUpError>, Vec<String>, bool) {
    let asc = Asc::new(OTHER_BITS, says);
    let (bring_up, mut held) = start(&asc);
    asc.log.borrow_mut().clear();
    let why = bring_up.step(&mut held, now).err().map(|f| f.why);
    held.release();
    let (found, left) = held.cpu.found_and_left();
    assert_eq!((found.control, left.control), (OTHER_BITS, OTHER_BITS | CPU_RUN), "before a halt");
    let log = asc.log.borrow().clone();
    (why, log, asc.runs())
}

#[test]
fn a_silent_one_and_one_that_crashes_are_halted_before_their_memory_goes() {
    let halt = [OTHER_BITS, OTHER_BITS & !CPU_RUN_LATE].map(|c| format!("control {c:#x}"));
    let [first, second] = &halt;
    let (why, log, runs) = ending(&[], BRING_UP_NS);
    assert_eq!((why, runs), (Some(BringUpError::Timeout), false));
    assert_eq!(log, [first, second, "barrier"], "once, though released twice");
    // Its crash log given a buffer and asking for one again.
    let crash = (1 << 52 | 1 << 44, u64::from(ep::CRASHLOG));
    let mut says = all();
    says.pop();
    says.extend([crash, crash]);
    let (why, log, runs) = ending(&says, 1);
    assert_eq!((why, runs), (Some(BringUpError::Session(SessionError::Crashed)), false));
    assert_eq!(log, [first, second, "barrier", "unmap", "unmap"]);
}
