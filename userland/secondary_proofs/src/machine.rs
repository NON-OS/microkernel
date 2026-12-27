// NONOS Operating System (AGPL-3.0-or-later)
//! Ten cores, a thread each. A wait ends for an interrupt that is pending and
//! for nothing else: there is no tick, so a wake that is lost stays lost.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use crate::arch::aarch64::user_cpu::{record::Record, unpublish};
use crate::arch::interrupt_controller::Ipi;
use crate::smp::state::CPU_DESCRIPTORS;
use crate::smp::types::CpuState;

pub const CORES: usize = 10;

thread_local! {
    static CPU: Cell<usize> = const { Cell::new(0) };
    static BORN_IN: Cell<u32> = const { Cell::new(0) };
    static MASKED: Cell<bool> = const { Cell::new(true) };
}
static TURN: Mutex<()> = Mutex::new(());
/// Which machine this is, so the cores of an earlier one stop for good.
static MACHINE: AtomicU32 = AtomicU32::new(0);
static PENDING: Mutex<[bool; CORES]> = Mutex::new([false; CORES]);
static ARRIVED: Condvar = Condvar::new();
/// The registers of each core, as it reads them back.
static HELD: Mutex<Vec<Record>> = Mutex::new(Vec::new());

/// A machine whose cores hold `held`, this thread the first of them. The rest
/// are up and wait for its word.
pub fn start(held: [Record; CORES]) -> MutexGuard<'static, ()> {
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let machine = MACHINE.fetch_add(1, SeqCst) + 1;
    BORN_IN.set(machine);
    *PENDING.lock().unwrap() = [false; CORES];
    *HELD.lock().unwrap() = held.to_vec();
    unpublish();
    crate::process::forget();
    crate::sys::serial::SAID.lock().unwrap().clear();
    for (cpu, descriptor) in CPU_DESCRIPTORS.iter().enumerate().take(CORES) {
        descriptor.set_identity(cpu as u32, cpu as u32, 0);
        descriptor.set_state(CpuState::Online);
        descriptor.idle.store(false, SeqCst);
    }
    for cpu in 1..CORES {
        std::thread::spawn(move || {
            BORN_IN.set(machine);
            CPU.set(cpu);
            crate::smp::run_secondary(cpu)
        });
    }
    turn
}

/// A core of an earlier machine goes no further.
pub fn alive() {
    while BORN_IN.get() != MACHINE.load(SeqCst) {
        std::thread::park();
    }
}

/// The calling thread, a test, as `cpu` of this machine.
pub fn run_as(cpu: usize) {
    BORN_IN.set(MACHINE.load(SeqCst));
    CPU.set(cpu);
}

pub fn cpu_id() -> usize {
    CPU.get()
}

pub fn this_cpu() -> Record {
    alive();
    HELD.lock().unwrap()[cpu_id()]
}

pub fn disable_interrupts() {
    alive();
    MASKED.set(true);
}

pub fn enable_interrupts() {
    MASKED.set(false);
}

pub fn masked() -> bool {
    MASKED.get()
}

/// The wait before there is anything to run, which a tick ends.
pub fn idle_cpu() {
    alive();
    std::thread::sleep(Duration::from_millis(1));
}

/// Whether an IPI waits for `cpu`.
pub fn pending(cpu: usize) -> bool {
    PENDING.lock().unwrap()[cpu]
}

/// WFI, masked going in: it ends for what is pending already.
pub fn wait_for_interrupt() {
    assert!(masked(), "an interrupt could be taken before the wait");
    let mut pending = PENDING.lock().unwrap();
    while !pending[cpu_id()] {
        pending = ARRIVED.wait_timeout(pending, Duration::from_millis(50)).unwrap().0;
        if BORN_IN.get() != MACHINE.load(SeqCst) {
            drop(pending);
            return alive();
        }
    }
    pending[cpu_id()] = false;
    drop(pending);
    crate::process::scheduler::preemption::set_reschedule();
}

pub fn send_ipi(target: u32, _: Ipi) -> Result<(), &'static str> {
    PENDING.lock().unwrap()[target as usize] = true;
    ARRIVED.notify_all();
    Ok(())
}

/// What a halt unwinds with, so a test sees the core go no further.
pub struct Stopped;

pub fn halt_loop() -> ! {
    std::panic::panic_any(Stopped)
}
