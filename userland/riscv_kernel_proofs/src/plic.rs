// NONOS Operating System (AGPL-3.0-or-later)
//! A PLIC of two harts by its specification: a source is sent once until it is
//! completed, and a completion for a source the hart has not enabled is
//! ignored. Each mask and unmask is kept with the count a driver polls then.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};

use crate::hardware::broker::irq::riscv64::poll;

#[path = "../../../src/arch/riscv64/plic/irq_handlers/mod.rs"]
pub mod irq_handlers;
pub use irq_handlers::dispatch as dispatch_irq;

#[derive(Default)]
struct Chip {
    asserted: BTreeSet<u32>,
    pending: BTreeSet<u32>,
    /// Sent and not completed: its gateway sends nothing more.
    in_service: BTreeSet<u32>,
    enabled: BTreeSet<(usize, u32)>,
}

impl Chip {
    fn gateways(&mut self) {
        let sent: Vec<_> = self.asserted.difference(&self.in_service).copied().collect();
        self.pending.extend(&sent);
        self.in_service.extend(sent);
    }
}

static CHIP: Mutex<Option<Chip>> = Mutex::new(None);
static TURN: Mutex<()> = Mutex::new(());
/// The call, its source, and the count of the watched grant.
pub static CALLS: Mutex<Vec<(&str, u32, u64)>> = Mutex::new(Vec::new());
/// The holder and the grant whose count each call reads.
pub static WATCH: Mutex<Option<(u32, u64)>> = Mutex::new(None);
/// What another hart does once a claim is made, run once.
pub static AFTER_CLAIM: Mutex<Option<fn()>> = Mutex::new(None);

thread_local!(static HART: Cell<usize> = const { Cell::new(0) });

/// One test at a time, over a PLIC with nothing asserted or enabled.
pub fn reset() -> MutexGuard<'static, ()> {
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    *CHIP.lock().unwrap() = Some(Chip::default());
    CALLS.lock().unwrap().clear();
    *WATCH.lock().unwrap() = None;
    turn
}

/// Run `act` on `hart`.
pub fn on_hart<R>(hart: usize, act: impl FnOnce() -> R) -> R {
    let was = HART.replace(hart);
    let done = act();
    HART.set(was);
    done
}

fn chip<R>(act: impl FnOnce(&mut Chip, usize) -> R) -> R {
    let mut chip = CHIP.lock().unwrap();
    let chip = chip.as_mut().unwrap();
    let done = act(chip, HART.get());
    chip.gateways();
    done
}

/// The level of the line of a device.
pub fn line(source: u32, asserted: bool) {
    chip(|c, _| if asserted { c.asserted.insert(source) } else { c.asserted.remove(&source) });
}

/// Whether this hart would take an interrupt now.
pub fn interrupted() -> bool {
    chip(|c, hart| c.pending.iter().any(|&s| c.enabled.contains(&(hart, s))))
}

fn record(call: &'static str, source: u32) {
    if let Some((pid, grant)) = *WATCH.lock().unwrap() {
        let seq = poll::poll(pid, grant).unwrap().seq;
        CALLS.lock().unwrap().push((call, source, seq));
    }
}

/// The refusal of the PLIC, which this model never gives.
#[derive(Debug)]
pub struct Refused;

pub fn enable_irq(source: u32) -> Result<(), Refused> {
    record("enable", source);
    chip(|c, hart| c.enabled.insert((hart, source)));
    Ok(())
}

pub fn disable_irq(source: u32) -> Result<(), Refused> {
    record("disable", source);
    chip(|c, hart| c.enabled.remove(&(hart, source)));
    Ok(())
}

pub fn claim_interrupt() -> Result<Option<u32>, Refused> {
    let claimed = chip(|c, hart| {
        let best = c.pending.iter().copied().find(|&s| c.enabled.contains(&(hart, s)));
        best.inspect(|s| _ = c.pending.remove(s))
    });
    let meanwhile = AFTER_CLAIM.lock().unwrap().take();
    if let Some(run) = meanwhile {
        on_hart(1, run);
    }
    Ok(claimed)
}

pub fn complete_interrupt(source: u32) -> Result<(), Refused> {
    chip(|c, hart| c.enabled.contains(&(hart, source)) && c.in_service.remove(&source));
    Ok(())
}
