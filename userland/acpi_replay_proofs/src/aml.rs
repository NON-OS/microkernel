// NONOS Operating System (AGPL-3.0-or-later)
//! The definition of a machine blocks through nonos_aml, as capsule_acpi loads
//! them (boot/load.rs): the DSDT, then each SSDT in the order the firmware
//! listed them, every one through a Machine so its load-time code runs. A
//! refused DSDT leaves no AML served, so the SSDTs after it are not loaded.
//!
//! The host has no hardware behind it: every region read is refused, every
//! write declined and no table is admitted at run time. Load-time code that
//! needs an answer from the machine meets the same refusal the capsule
//! gives a region it holds no grant for. The FACS Global Lock is a word
//! no firmware contends for, so a Lock field takes it at once.

use nonos_aml::arena::Limits;
use nonos_aml::error::ErrorKind;
use nonos_aml::exec::{ExecLimits, Host, Machine, RegionAccess};
use nonos_aml::load::Aml;
use nonos_aml::object::Object;

use crate::outcome::Outcome::{self, Refused, Taken};

pub struct NoHardware {
    clock: u64,
    // The FACS Global Lock word, in memory no firmware contends for.
    lock: u32,
}

impl NoHardware {
    pub fn new() -> Self {
        NoHardware { clock: 0, lock: 0 }
    }
}

impl Default for NoHardware {
    fn default() -> Self {
        Self::new()
    }
}

impl Host for NoHardware {
    fn sleep(&mut self, ms: u64) {
        self.clock = self.clock.saturating_add(ms.saturating_mul(10_000));
    }
    fn stall(&mut self, us: u64) {
        self.clock = self.clock.saturating_add(us.saturating_mul(10));
    }
    fn timer(&mut self) -> u64 {
        self.clock = self.clock.saturating_add(10);
        self.clock
    }
    fn debug(&mut self, _: &Object) {}
    fn fatal(&mut self, _: u8, _: u32, _: u64) {}
    fn region_read(&mut self, _: &RegionAccess<'_>) -> Option<u64> {
        None
    }
    fn region_write(&mut self, _: &RegionAccess<'_>, _: u64) -> bool {
        false
    }
    fn transaction(
        &mut self,
        _: &RegionAccess<'_>,
        _: [u8; 3],
        _: Option<&[u8]>,
        _: &mut Vec<u8>,
    ) -> bool {
        false
    }
    fn gpio(&mut self, _: &[u8], _: u32, _: u32, _: Option<u64>) -> Option<u64> {
        None
    }
    fn table(&mut self, _: &[u8], _: &[u8], _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn admit_table(&mut self, _: &[u8]) -> bool {
        false
    }
    fn lock_word(&mut self, old: u32, new: u32) -> Option<u32> {
        let found = self.lock;
        if found == old {
            self.lock = new;
        }
        Some(found)
    }
    fn lock_released(&mut self) {}
}

pub fn refusal(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Truncated => "aml-truncated",
        ErrorKind::PkgLength => "aml-pkglength",
        ErrorKind::PastParent => "aml-past-parent",
        ErrorKind::Name => "aml-name",
        ErrorKind::String => "aml-string",
        ErrorKind::Opcode(_) => "aml-opcode",
        ErrorKind::Misplaced(_) => "aml-misplaced",
        ErrorKind::Depth => "aml-depth",
        ErrorKind::Nodes => "aml-nodes",
        ErrorKind::Size => "aml-size",
        ErrorKind::Header => "aml-header",
        ErrorKind::Checksum => "aml-checksum",
        ErrorKind::Signature => "aml-signature",
        ErrorKind::Budget => "aml-budget",
    }
}

/// One outcome per block, in the order given (the DSDT first).
pub fn load(blocks: &[Vec<u8>]) -> Vec<Outcome> {
    loaded(blocks).1
}

/// The namespace the blocks leave, and one outcome per block. As the
/// capsule does, a refused DSDT leaves no AML: the namespace is an empty one.
pub fn loaded(blocks: &[Vec<u8>]) -> (Aml, Vec<Outcome>) {
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut host = NoHardware::new();
    let mut out = Vec::with_capacity(blocks.len());
    for (i, block) in blocks.iter().enumerate() {
        if i > 0 && matches!(out.first(), Some(Refused(_))) {
            out.push(Refused("aml-dsdt-refused-first"));
            continue;
        }
        let before = aml.ns.len();
        let r = Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT)
            .load_table(&mut aml, block.clone());
        out.push(match r {
            Ok(_) => Taken(format!("{} objects", aml.ns.len().saturating_sub(before))),
            Err(e) => Refused(refusal(e.kind)),
        });
    }
    if matches!(out.first(), Some(Refused(_))) {
        aml = Aml::new(Limits::DEFAULT);
    }
    (aml, out)
}
