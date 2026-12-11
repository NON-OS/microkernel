// NONOS Operating System (AGPL-3.0-or-later)
//! The SVGA II port check of the kernel (inventory/classify_display.rs) on device
//! records as the broker builds them: The ports of VMware in BAR0, VirtualBox in
//! BAR1, and the fixed DISPI ports of VBoxVGA in BAR1 never taken for them. And the
//! BAR flags the broker sets are three distinct single bits.

use acpi_replay_proofs::hardware::broker::device::BAR_FLAGS;
use acpi_replay_proofs::hardware::broker::{Bar, BarKind, DeviceRecord, BAR_FLAG_FIXED};
use acpi_replay_proofs::hardware::inventory::svga_ports;

fn record(vendor: u16, bars: &[(BarKind, u8)]) -> DeviceRecord {
    let mut r = DeviceRecord::empty();
    r.vendor = vendor;
    r.bar_count = bars.len() as u8;
    for (i, &(kind, flags)) in bars.iter().enumerate() {
        r.bars[i] = Bar { kind: kind as u8, flags, ..Bar::empty() };
    }
    r
}

#[test]
fn each_vendor_has_its_ports_in_its_own_bar() {
    assert!(svga_ports(&record(0x15ad, &[(BarKind::Pio, 0)])), "VMware, BAR0");
    assert!(
        svga_ports(&record(0x80ee, &[(BarKind::Mmio, 0), (BarKind::Pio, 0)])),
        "VirtualBox, BAR1"
    );
    assert!(!svga_ports(&record(0x80ee, &[(BarKind::Pio, 0)])), "VirtualBox with no BAR1");
    assert!(!svga_ports(&record(0x15ad, &[(BarKind::Mmio, 0)])), "BAR0 not ports");
    assert!(!svga_ports(&record(0x15ad, &[])), "no BARs at all");
}

#[test]
fn vboxvga_fixed_dispi_ports_are_not_the_window() {
    let vga = record(0x80ee, &[(BarKind::Mmio, 0), (BarKind::Pio, BAR_FLAG_FIXED)]);
    assert!(!svga_ports(&vga));
}

#[test]
fn the_bar_flags_are_distinct_single_bits() {
    let mut seen = 0u8;
    for f in BAR_FLAGS {
        assert_eq!(f.count_ones(), 1, "{f:#x}");
        assert_eq!(seen & f, 0, "{f:#x} twice");
        seen |= f;
    }
    assert_eq!(BAR_FLAGS[2], BAR_FLAG_FIXED);
}
