// NONOS Operating System (AGPL-3.0-or-later)
//! Model cores: a thread each, with the MPIDR_EL1, the timer and the fast IPI
//! registers of an Apple core. The registers are laid out by hand from the
//! names `sysregs.rs` gives them, so a request goes where the core sends it
//! and not where the kernel meant it to go.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::arch::aarch64::apple::fast_ipi::FastIpi;
use crate::arch::aarch64::apple::fiq_sources::Snapshot;
use crate::arch::aarch64::boot::multicore::checkin_wait::CHECKIN_NS;
use crate::arch::aarch64::boot::multicore::{
    aarch64_ap_entry, is_left_out, online_cpu_count, roster,
};
use crate::arch::aarch64::interrupt_controller as controller;

/// Bit 31 of MPIDR_EL1, RES1, which is no part of the affinity.
const MPIDR_RES1: u64 = 1 << 31;
pub const TICK_PERIOD_NS: u64 = 10_000_000;
/// The line the timer node of the device tree gives the tick.
pub const TICK: u32 = 30;

/// How a core answers the start it is given.
#[derive(Clone, Copy, PartialEq)]
pub enum Answer {
    Comes,
    /// Comes, and no fast IPI ever reaches it.
    Deaf,
    /// Takes the start and is never seen again.
    Never,
    /// Firmware refuses the start.
    Refused,
    /// Its share of the interrupt controller does not come up.
    NoController,
    /// Reaches its entry once the boot CPU has gone on without it.
    Late,
    /// Registers itself in its check-in and is never seen again.
    Stops,
    /// Stops in its check-in, and registers once the boot CPU has gone on.
    Returns,
    /// Reads at EL1 the id of the first secondary, as a VMPIDR_EL2 nobody
    /// wrote may have it.
    Another,
    /// Still in its check-in when the time is up, and done with it soon after.
    Slow,
}

#[derive(Default)]
pub struct Core {
    pub block: Option<usize>,
    pub registered: Option<(usize, u32)>,
    pub ticks: u32,
    /// The IPI lines served, in order.
    pub served: Vec<u32>,
    pub parked: bool,
    pub up: bool,
    joining: bool,
    pub fast_ipi: bool,
    /// Between two waits, when a fast IPI may be half taken.
    busy: bool,
    timer_on: bool,
    order: Option<Order>,
}

#[derive(Clone, Copy)]
pub enum Order {
    Send(u32, u32),
    Broadcast(u32),
}

thread_local! {
    static MPIDR: Cell<u64> = const { Cell::new(0) };
    static BORN_IN: Cell<u32> = const { Cell::new(0) };
}
static CORES: Mutex<BTreeMap<u64, Core>> = Mutex::new(BTreeMap::new());
/// Which machine this is, so the cores of an earlier one stop for good.
static MACHINE: AtomicU32 = AtomicU32::new(0);
static ANSWERS: Mutex<BTreeMap<u64, Answer>> = Mutex::new(BTreeMap::new());
/// How many cores will be up.
static LIVE: AtomicU32 = AtomicU32::new(0);
static STARTED: Mutex<Option<Instant>> = Mutex::new(None);
static NOW: AtomicU64 = AtomicU64::new(0);
/// When this machine began.
static BEGAN: AtomicU64 = AtomicU64::new(0);

/// A machine of these cores, with this thread the first of them.
pub fn machine(affinities: &[(u64, Answer)]) {
    let mut cores = CORES.lock().unwrap_or_else(|e| e.into_inner());
    cores.clear();
    BORN_IN.set(MACHINE.fetch_add(1, Ordering::SeqCst) + 1);
    cores.extend(affinities.iter().map(|&(affinity, _)| (affinity, Core::default())));
    *ANSWERS.lock().unwrap() = affinities.iter().copied().collect();
    let comes = |answer| matches!(answer, Answer::Comes | Answer::Deaf);
    let live = affinities.iter().filter(|(_, answer)| comes(*answer)).count();
    *STARTED.lock().unwrap() = Some(Instant::now());
    LIVE.store(live as u32, Ordering::SeqCst);
    BEGAN.store(NOW.load(Ordering::SeqCst), Ordering::SeqCst);
    MPIDR.set(affinities[0].0 | MPIDR_RES1);
}

pub fn own<R>(act: impl FnOnce(&mut Core) -> R) -> R {
    let mut cores = CORES.lock().unwrap();
    if BORN_IN.get() != MACHINE.load(Ordering::SeqCst) {
        drop(cores);
        loop {
            std::thread::park();
        }
    }
    act(cores.get_mut(&(MPIDR.get() & !MPIDR_RES1)).expect("a core of this machine"))
}

pub fn of<R>(affinity: u64, act: impl FnOnce(&mut Core) -> R) -> R {
    act(CORES.lock().unwrap().get_mut(&affinity).expect("a core of this machine"))
}

/// MIDR_EL1.Implementer of an Apple core.
pub fn implementer() -> u8 {
    0x61
}

pub fn mpidr() -> u64 {
    MPIDR.get()
}

/// `start_one::start`: the core begins at its entry with its own MPIDR.
pub fn start(
    _: &info::BootInfo,
    index: usize,
    affinity: u64,
    _stack: u64,
) -> Result<(), &'static [u8]> {
    let answer = ANSWERS.lock().unwrap()[&affinity];
    match answer {
        Answer::Refused => return Err(b"PSCI CPU_ON refused it"),
        Answer::Never => return Ok(()),
        Answer::Comes | Answer::Deaf | Answer::NoController | Answer::Late => {}
        Answer::Stops | Answer::Returns | Answer::Slow | Answer::Another => {}
    }
    let machine = MACHINE.load(Ordering::SeqCst);
    std::thread::spawn(move || {
        BORN_IN.set(machine);
        let first = roster::affinity_of(1).unwrap();
        let reads = if answer == Answer::Another { first } else { affinity };
        MPIDR.set(reads | MPIDR_RES1);
        while answer == Answer::Late && !is_left_out(index) {
            std::thread::yield_now();
        }
        aarch64_ap_entry(index)
    });
    Ok(())
}

/// The check-in of this core, at `index`, in which `register` is its last
/// store but one.
pub fn check_in_slowly(index: usize, register: impl Fn()) {
    let answer = ANSWERS.lock().unwrap()[&(mpidr() & !MPIDR_RES1)];
    if answer == Answer::Stops {
        register();
    }
    own(|core| core.joining = true);
    while match answer {
        Answer::Stops => true,
        Answer::Returns => !is_left_out(index),
        Answer::Slow => !is_late(),
        _ => false,
    } {
        own(|_| ());
        std::thread::yield_now();
    }
    register();
}

/// Whether the time for every core to check in is up, and one second more.
fn is_late() -> bool {
    NOW.load(Ordering::SeqCst) - BEGAN.load(Ordering::SeqCst) >= CHECKIN_NS + 1_000_000_000
}

/// Time stands still until every core that will come, or give up, has, and has
/// taken its fast IPI, so a slow host never turns one of them away; then each look at the clock is a second on.
pub fn current_time_ns() -> u64 {
    let since = STARTED.lock().unwrap().unwrap();
    assert!(since.elapsed() < Duration::from_secs(20), "the boot CPU waits for ever");
    let answers = ANSWERS.lock().unwrap().clone();
    let cores = CORES.lock().unwrap();
    let dropped = cores.iter().all(|(affinity, core)| match answers[affinity] {
        Answer::NoController => core.parked || core.registered.is_some(),
        Answer::Slow => core.up || core.joining && !is_late(),
        Answer::Stops | Answer::Returns => core.joining,
        Answer::Another => is_left_out(roster::index_of(*affinity).unwrap()),
        _ => true,
    });
    let taken = cores.values().all(|core| !core.fast_ipi && !core.busy);
    let all = dropped && taken && online_cpu_count() >= LIVE.load(Ordering::SeqCst);
    NOW.fetch_add(if all { 1_000_000_000 } else { 0 }, Ordering::SeqCst)
}

pub fn give(affinity: u64, order: Order) {
    of(affinity, |core| core.order = Some(order));
}

/// What a core does between two waits: an order of the test, then one FIQ.
pub fn idle_cpu() {
    own(|core| core.busy = true);
    match own(|core| core.order.take()) {
        Some(Order::Send(target, line)) => controller::send(target, line),
        Some(Order::Broadcast(line)) => controller::broadcast(line),
        None => {}
    }
    if own(|core| core.fast_ipi || core.timer_on) {
        match controller::take_fiq() {
            Some(TICK) => timer_tick(TICK),
            Some(line) => own(|core| core.served.push(line)),
            None => {}
        }
    }
    own(|core| core.busy = false);
    std::thread::sleep(Duration::from_millis(1));
}

pub fn timer_tick(_: u32) {
    own(|core| core.ticks += 1);
    set_timer(TICK_PERIOD_NS);
}

pub fn set_timer(_: u64) {
    own(|core| core.timer_on = true);
}

pub fn park() -> ! {
    own(|core| core.parked = true);
    loop {
        std::thread::park();
    }
}

pub fn park_outside_roster(affinity: u64) -> ! {
    panic!("{affinity:#x} is not in the roster")
}

pub mod sysregs {
    use super::*;

    pub fn snapshot() -> Snapshot {
        let (ipi, timer) = own(|core| (core.fast_ipi, core.timer_on));
        Snapshot {
            fast_ipi: true,
            ipi_sr: u64::from(ipi),
            // Enabled with its condition met: every period is over at once.
            cntp_ctl: if timer { 0b101 } else { 0b010 },
            ..Default::default()
        }
    }

    pub fn clear_fast_ipi() {
        own(|core| core.fast_ipi = false);
    }

    /// IPI_RR_LOCAL_EL1 reaches a CPU of the cluster of the sender by its
    /// number; IPI_RR_GLOBAL_EL1 takes the cluster at bit 16.
    pub fn send_fast_ipi(request: FastIpi) {
        let (cluster, cpu) = match request {
            FastIpi::Local(cpu) => (mpidr() >> 8 & 0xff, cpu),
            FastIpi::Global(value) => (value >> 16, value & 0xffff),
        };
        let mut cores = CORES.lock().unwrap();
        let deaf = |a: &u64| ANSWERS.lock().unwrap()[a] == Answer::Deaf;
        let mut hit = cores.iter_mut().filter(|(a, _)| *a & 0xffff == cluster << 8 | cpu);
        let (affinity, core) = hit.next().expect("a request to a core that is not there");
        core.fast_ipi = !deaf(affinity);
    }

    pub fn mask_phys_timer() {
        own(|core| core.timer_on = false);
    }
    pub fn mask_virt_timer() {}
    pub fn quiet_counters() {}
}

pub mod bring_up {
    use super::*;

    pub fn bring_up_cpu() -> Result<(), &'static str> {
        if ANSWERS.lock().unwrap()[&(mpidr() & !MPIDR_RES1)] == Answer::NoController {
            return Err("the Apple AIC was not brought up on the boot CPU");
        }
        sysregs::clear_fast_ipi();
        sysregs::mask_phys_timer();
        Ok(())
    }
}

pub mod lines {
    use std::sync::atomic::{AtomicBool, Ordering};

    static CLAIMED: AtomicBool = AtomicBool::new(false);

    pub fn claim(line: u32, _: fn(u32)) -> Result<(), &'static str> {
        assert_eq!(line, super::TICK);
        CLAIMED.store(true, Ordering::SeqCst);
        Ok(())
    }
    pub fn held_by(_: u32, _: fn(u32)) -> bool {
        CLAIMED.load(Ordering::SeqCst)
    }
    /// An AIC has nothing to open for the tick: the timer masks itself.
    pub fn open(_: u32) {}
}

pub mod info {
    pub struct BootInfo;
}

pub mod stack {
    pub const MAX_CPUS: usize = crate::smp::MAX_CPUS;

    pub fn get_kernel_stack(index: usize) -> Option<u64> {
        Some(0x10_0000 * (index as u64 + 1))
    }
}
