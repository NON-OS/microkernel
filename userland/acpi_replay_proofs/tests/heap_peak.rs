// NONOS Operating System (AGPL-3.0-or-later)
//! The heap the boot's ACPI scan takes on each committed machine, in the
//! order capsule_acpi runs it: the DSDT and each SSDT loaded, the regions
//! connected, _PIC, the _STA and _INI walk, then the device inventory. Every
//! block is charged as the capsule's heap would hold it (nonos_libc: a small
//! block rounded up to its size class, a larger one with its alignment and
//! the free list's words around it), and the peak of the whole scan, with
//! every size class's free list full on top, must fit in the 8 MiB the heap
//! maps when it starts: no machine committed needs the heap to grow, and
//! half of its 16 MiB cap, a sixteenth of a 256 MiB machine, is left.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use acpi_replay_proofs::aml::NoHardware;
use acpi_replay_proofs::heap_charge::{charged, figures_hold, CAP, FLOOR, KEPT};
use nonos_aml::arena::Limits;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::platform::{initialize, inventory, set_pic, PIC_APIC};
use nonos_aml::region::Space;

struct Charging;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only counters are added.
unsafe impl GlobalAlloc for Charging {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as the caller's request.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = LIVE.fetch_add(charged(l), Ordering::Relaxed) + charged(l);
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: `p` came from `alloc` above with this layout.
        unsafe { System.dealloc(p, l) };
        LIVE.fetch_sub(charged(l), Ordering::Relaxed);
    }
}

#[global_allocator]
static HEAP: Charging = Charging;

const SPACES: [Space; 3] = [Space::SYSTEM_MEMORY, Space::SYSTEM_IO, Space::PCI_CONFIG];

/// The scan, keeping what the capsule keeps after it: the namespace.
fn scan(blocks: &[Vec<u8>]) -> Aml {
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut host = NoHardware::new();
    for b in blocks {
        let m = &mut Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT);
        let _ = m.load_table(&mut aml, b.clone());
    }
    for space in SPACES {
        Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).connect(&mut aml, space);
    }
    let mut eval = |aml: &mut Aml, id, args| {
        let mut host = NoHardware::new();
        Machine::new(aml, &mut host, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    let _ = set_pic(&mut aml, &mut eval, PIC_APIC);
    let _ = initialize(&mut aml, &mut eval);
    let _ = inventory(&mut aml, &mut eval);
    aml
}

#[test]
fn the_scan_of_every_committed_machine_fits_in_the_heap_as_it_starts() {
    assert!(figures_hold(), "the heap's figures are its own");
    assert_eq!(2 * FLOOR, CAP, "the heap starts at half its cap");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let machines = acpi_replay_proofs::corpus::read(&dir.join("corpus")).unwrap();
    let mut largest = 0;
    for m in &machines {
        let mut blocks: Vec<Vec<u8>> =
            m.tables.iter().filter(|t| t.sig == "DSDT").map(|t| t.bytes.clone()).collect();
        blocks.extend(m.tables.iter().filter(|t| t.sig == "SSDT").map(|t| t.bytes.clone()));
        let aml: usize = blocks.iter().map(Vec::len).sum();
        let base = LIVE.load(Ordering::Relaxed);
        PEAK.store(base, Ordering::Relaxed);
        let ns = scan(&blocks);
        let peak = PEAK.load(Ordering::Relaxed) - base;
        let held = LIVE.load(Ordering::Relaxed) - base;
        drop(ns);
        assert!(held <= peak && aml <= peak, "{}: the scan holds its tables", m.hwid);
        assert!(peak + KEPT <= FLOOR, "{}: {peak} bytes at the peak with {aml} of AML", m.hwid);
        println!("{}\t{aml} bytes of AML\t{peak} at the peak\t{held} held after", m.hwid);
        largest = largest.max(aml);
    }
    assert!(largest > 250_000, "the corpus still holds a machine past 250 kB of AML");
}
