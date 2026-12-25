// NONOS Operating System (AGPL-3.0-or-later)
//! The lines one boot's ACPI scan says of what failed, counted on every
//! committed machine with no hardware answering: every region read and
//! write is refused, as a machine whose tables reach for what they cannot
//! have, so _REG, _PIC, the _STA and _INI walk and the inventory each run
//! into the same refused regions again. A step says its failures in one
//! line of counts, and a refused region is told once for the whole boot,
//! by capsule_acpi's own rule (host/told.rs), up to its bound and one line
//! more; the namespace and the device list stand all the same.

use std::collections::HashMap;

use acpi_replay_proofs::aml::NoHardware;
use acpi_replay_proofs::told::{tell, Tell, BOUND};
use nonos_aml::arena::Limits;
use nonos_aml::exec::{ExecLimits, Host, Machine, RegionAccess};
use nonos_aml::load::Aml;
use nonos_aml::object::Object;
use nonos_aml::platform::{initialize, inventory, set_pic, PIC_APIC};
use nonos_aml::region::Space;

/// The replay's host, every region refused through the capsule's rule.
#[derive(Default)]
struct Telling {
    hw: NoHardware,
    told: Vec<(u8, u64)>,
    /// Refusals met, and the lines they said, by region.
    hits: usize,
    said: HashMap<(u8, u64), usize>,
}

impl Telling {
    fn refuse(&mut self, a: &RegionAccess<'_>) {
        self.hits += 1;
        let key = (a.space.0, a.base);
        if tell(&mut self.told, key) != Tell::Quiet {
            *self.said.entry(key).or_default() += 1;
        }
    }
}

impl Host for Telling {
    fn sleep(&mut self, ms: u64) {
        self.hw.sleep(ms)
    }
    fn stall(&mut self, us: u64) {
        self.hw.stall(us)
    }
    fn timer(&mut self) -> u64 {
        self.hw.timer()
    }
    fn debug(&mut self, _: &Object) {}
    fn fatal(&mut self, _: u8, _: u32, _: u64) {}
    fn region_read(&mut self, a: &RegionAccess<'_>) -> Option<u64> {
        self.refuse(a);
        None
    }
    fn region_write(&mut self, a: &RegionAccess<'_>, _: u64) -> bool {
        self.refuse(a);
        false
    }
    fn transaction(
        &mut self,
        a: &RegionAccess<'_>,
        _: [u8; 3],
        _: Option<&[u8]>,
        _: &mut Vec<u8>,
    ) -> bool {
        self.refuse(a);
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
        self.hw.lock_word(old, new)
    }
    fn lock_released(&mut self) {}
}

const SPACES: [Space; 3] = [Space::SYSTEM_MEMORY, Space::SYSTEM_IO, Space::PCI_CONFIG];

/// One boot's scan in the capsule's order, and what it says.
struct Boot {
    /// Lines the steps say of failures: a table refused, a space whose
    /// _REG failed, \_PIC faulted, the _INI walk's and the inventory's counts.
    steps: usize,
    /// _INI and _STA that failed, said inside the walk's one line.
    failed: usize,
    devices: usize,
    host: Telling,
}

fn boot(blocks: &[Vec<u8>]) -> Boot {
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut host = Telling::default();
    let mut lines = 0;
    for b in blocks {
        let r =
            Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).load_table(&mut aml, b.clone());
        lines += usize::from(r.is_err());
    }
    for space in SPACES {
        let failed =
            Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).connect(&mut aml, space);
        lines += usize::from(!failed.is_empty());
    }
    let host = std::cell::RefCell::new(host);
    let mut eval = |aml: &mut Aml, id, args| {
        let h = &mut *host.borrow_mut();
        Machine::new(aml, h, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    lines += usize::from(matches!(set_pic(&mut aml, &mut eval, PIC_APIC), Some(Err(_))));
    let ini = initialize(&mut aml, &mut eval);
    let failed = ini.ran.iter().filter(|(_, r)| r.is_err()).count() + ini.sta_failed.len();
    let (devices, _) = inventory(&mut aml, &mut eval);
    lines += 2;
    Boot { steps: lines, failed, devices: devices.len(), host: host.into_inner() }
}

#[test]
fn a_boot_says_each_failure_once_and_acpi_stands() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let machines = acpi_replay_proofs::corpus::read(&dir).unwrap();
    for m in &machines {
        let mut blocks: Vec<Vec<u8>> =
            m.tables.iter().filter(|t| t.sig == "DSDT").map(|t| t.bytes.clone()).collect();
        blocks.extend(m.tables.iter().filter(|t| t.sig == "SSDT").map(|t| t.bytes.clone()));
        let Boot { steps, failed, devices, host } = boot(&blocks);
        let told: usize = host.said.values().sum();
        assert!(host.said.values().all(|&n| n == 1), "{}: a region told twice", m.hwid);
        assert!(told <= BOUND + 1, "{}: {told} regions told", m.hwid);
        assert!(steps <= blocks.len() + 6, "{}: {steps} step lines", m.hwid);
        assert!(failed > 0 && devices > 0, "{}: methods fail and the device list stands", m.hwid);
        assert!(host.hits > told, "{}: refused again in later steps, told once", m.hwid);
        println!(
            "{}\t{} refusals\t{told} regions told\t{failed} _INI/_STA failed\t{steps} step lines\t{devices} devices",
            m.hwid, host.hits
        );
    }
}
