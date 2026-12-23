// NONOS Operating System (AGPL-3.0-or-later)
//! Apple AIC specifiers of three and four cells, and the device nodes that
//! carry them: what no AIC interrupt can be is refused, a FIQ is a core's.

use crate::arch::fdt::find::platform::{find, IrqSource, PlatformDevice, PlatformIrq};
use crate::arch::fdt::irq::{aic_irq, AicIrq};
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

fn irq(die: u32, number: u32, edge: bool) -> Result<Option<AicIrq>, FdtError> {
    Ok(Some(AicIrq { die, number, edge }))
}

#[test]
fn three_and_four_cells_decode() {
    // The SSD of the M5, docs/hardware/apple-m5-j813-adt.tsv.
    assert_eq!(aic_irq(&cells(&[0, 1143, 4])), irq(0, 1143, false));
    assert_eq!(aic_irq(&cells(&[0, 7, 1])), irq(0, 7, true));
    assert_eq!(aic_irq(&cells(&[0, 1, 1614, 4])), irq(1, 1614, false));
    assert_eq!(aic_irq(&cells(&[0, 255, 0xffff, 1])), irq(255, 0xffff, true));
}

#[test]
fn a_fiq_is_no_device_interrupt() {
    assert_eq!(aic_irq(&cells(&[1, 2, 4])), Ok(None));
    assert_eq!(aic_irq(&cells(&[1, 0, 2, 4])), Ok(None));
    assert_eq!(aic_irq(&cells(&[1, 1, 2, 4])), Err(FdtError::BadCells), "a FIQ on a die");
    assert_eq!(aic_irq(&cells(&[1, 2, 1])), Err(FdtError::BadCells), "an edge FIQ");
}

#[test]
fn malformed_specifiers_are_refused() {
    let bad: [&[u32]; 11] = [
        &[],
        &[0, 7],
        &[0, 0, 7, 4, 0],
        &[2, 7, 4],
        &[0, 0x1_0000, 4],
        &[0, 256, 7, 4],
        // No trigger, falling, low, both edges, and a bit past the four.
        &[0, 7, 0],
        &[0, 7, 2],
        &[0, 7, 8],
        &[0, 7, 3],
        &[0, 7, 0x104],
    ];
    for c in bad {
        assert_eq!(aic_irq(&cells(c)), Err(FdtError::BadCells), "{c:x?}");
    }
    assert_eq!(aic_irq(&cells(&[0, 7, 4])[..11]), Err(FdtError::BadCells));
}

fn node(compatible: &str, controller_cells: u32, irq: &[u32]) -> Option<PlatformDevice> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    b = b.prop("interrupt-parent", &cells(&[1]));
    b = b.begin("intc").prop("compatible", &text(compatible));
    b = b.prop("#interrupt-cells", &cells(&[controller_cells])).prop("phandle", &cells(&[1]));
    b = b.end().begin("usb@1000").prop("compatible", &text("generic-xhci"));
    b = b.prop("reg", &cells(&[0x1000, 0x100])).prop("interrupts", &cells(irq));
    let blob = b.end().end().token(END).finish();
    let mut out = [PlatformDevice::EMPTY; 1];
    let n = find(&Fdt::from_bytes(&blob).unwrap(), &mut out).unwrap();
    out[..n].first().copied()
}

#[test]
fn a_device_behind_an_aic_keeps_its_interrupt() {
    let aic =
        |die, number| Some(PlatformIrq { source: IrqSource::Aic { die, number }, edge: false });
    for name in ["apple,t8122-aic3", "apple,aic2", "apple,aic"] {
        assert_eq!(node(name, 3, &[0, 1511, 4]).unwrap().irqs[0], aic(0, 1511), "{name}");
    }
    assert_eq!(node("apple,aic2", 4, &[0, 1, 9, 4]).unwrap().irqs[0], aic(1, 9));
    assert_eq!(node("apple,t8122-aic3", 3, &[1, 2, 4]).unwrap().irqs[0], None, "a FIQ");
    // The same cells mean an SPI to a GIC, and nothing to any other.
    let spi = Some(PlatformIrq { source: IrqSource::Spi(41), edge: false });
    assert_eq!(node("arm,gic-400", 3, &[0, 9, 4]).unwrap().irqs[0], spi);
    assert_eq!(node("brcm,bcm2836-l1-intc", 3, &[0, 9, 4]).unwrap().irqs[0], None);
}

#[test]
fn a_device_with_a_broken_interrupt_is_left_out() {
    assert_eq!(node("apple,t8122-aic3", 3, &[0, 9, 8]), None);
    assert_eq!(node("apple,t8122-aic3", 3, &[7, 9, 4]), None);
    assert_eq!(node("apple,t8122-aic3", 3, &[0, 9]), None);
    assert_eq!(node("apple,t8122-aic3", 2, &[0, 9]), None);
}

#[test]
fn every_interrupt_of_a_node_is_kept_in_its_place() {
    // The SSD of the M5, with the FIQ of a core among them, then nothing more.
    let listed = [0, 1143, 4, 1, 2, 4, 0, 1144, 1];
    let d = node("apple,t8122-aic3", 3, &listed).unwrap();
    let aic = |number, edge| Some(PlatformIrq { source: IrqSource::Aic { die: 0, number }, edge });
    assert_eq!(d.irqs[..4], [aic(1143, false), None, aic(1144, true), None]);
    // One broken entry anywhere leaves the device out.
    assert_eq!(node("apple,t8122-aic3", 3, &[0, 1143, 4, 0, 1144, 2]), None);
}

#[test]
fn interrupts_past_the_eighth_are_not_kept() {
    let ten: Vec<u32> = (0..10).flat_map(|n| [0, 100 + n, 4]).collect();
    let d = node("apple,t8122-aic3", 3, &ten).unwrap();
    assert_eq!(d.irqs.iter().flatten().count(), 8);
    assert_eq!(d.irqs[7].unwrap().source, IrqSource::Aic { die: 0, number: 107 });
}
