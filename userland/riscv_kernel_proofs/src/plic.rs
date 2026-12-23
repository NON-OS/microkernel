// NONOS Operating System (AGPL-3.0-or-later)
//! A PLIC by its specification: a source is sent once until it is
//! completed, and a completion for a source the hart has not enabled is
//! ignored. Each mask and unmask is kept with the count a driver polls then.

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
    enabled: BTreeSet<u32>,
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

/// One test at a time, over a PLIC with nothing asserted or enabled.
pub fn reset() -> MutexGuard<'static, ()> {
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    *CHIP.lock().unwrap() = Some(Chip::default());
    CALLS.lock().unwrap().clear();
    *WATCH.lock().unwrap() = None;
    turn
}

fn chip<R>(act: impl FnOnce(&mut Chip) -> R) -> R {
    let mut chip = CHIP.lock().unwrap();
    let chip = chip.as_mut().unwrap();
    let done = act(chip);
    chip.gateways();
    done
}

/// The level of the line of a device.
pub fn line(source: u32, asserted: bool) {
    chip(|c| if asserted { c.asserted.insert(source) } else { c.asserted.remove(&source) });
}

/// Whether this hart would take an interrupt now.
pub fn interrupted() -> bool {
    chip(|c| c.pending.iter().any(|&s| c.enabled.contains(&s)))
}

fn record(call: &'static str, source: u32) {
    if let Some((pid, grant)) = *WATCH.lock().unwrap() {
        let seq = poll::poll(pid, grant).unwrap().seq;
        CALLS.lock().unwrap().push((call, source, seq));
    }
}

pub fn enable_irq(source: u32) -> Result<(), ()> {
    record("enable", source);
    chip(|c| c.enabled.insert(source));
    Ok(())
}

pub fn disable_irq(source: u32) -> Result<(), ()> {
    record("disable", source);
    chip(|c| c.enabled.remove(&source));
    Ok(())
}

pub fn claim_interrupt() -> Result<Option<u32>, ()> {
    Ok(chip(|c| {
        let best = c.pending.iter().copied().find(|&s| c.enabled.contains(&s));
        best.inspect(|s| _ = c.pending.remove(s))
    }))
}

pub fn complete_interrupt(source: u32) -> Result<(), ()> {
    chip(|c| c.enabled.contains(&source) && c.in_service.remove(&source));
    Ok(())
}
