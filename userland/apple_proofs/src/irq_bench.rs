// NONOS Operating System (AGPL-3.0-or-later)
//! What the interrupt broker reaches outside itself: the claims and records of
//! the devices, the AIC or GIC in service, and the CPU that runs.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::hardware::broker::irq::aarch64::{bind, release};
use crate::hardware::broker::irq::errors::IrqBindError;
use crate::hardware::broker::irq::types::IrqBindRequest;
use crate::irq_bench_chip::CHIP;

/// A device id, its holder and the line its record names.
pub const DEVICES: [(u64, u32, u32); 5] =
    [(1, 71, SSD), (2, 72, USB), (3, 73, TICK), (4, 74, SPI), (5, 75, OTHER_SPI)];
/// The lines of two PCI functions.
pub const SPI: u32 = 41;
pub const OTHER_SPI: u32 = 42;
/// Lines of the M5: ans 1143, usb-drd0 1511 (docs/hardware/apple-m5-j813-adt.tsv).
pub const SSD: u32 = 1179;
pub const USB: u32 = 1547;
pub const SSD_IRQ: u32 = 1143;
pub const USB_IRQ: u32 = 1511;
pub const TICK: u32 = 18;
pub const EPOCH: u64 = 5;

static TURN: Mutex<()> = Mutex::new(());
static AIC_IN_SERVICE: AtomicBool = AtomicBool::new(true);

/// One test at a time, over a chip with nothing raised and no grant held.
pub fn bench(aic: bool) -> MutexGuard<'static, ()> {
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    DEVICES.iter().for_each(|d| _ = release::release_all_for_pid(d.1));
    AIC_IN_SERVICE.store(aic, Ordering::Relaxed);
    setup::AIC.get_or_init(setup::probe);
    let mut chip = CHIP.lock().unwrap();
    chip.open.clear();
    chip.raised.clear();
    gic::CALLS.lock().unwrap().clear();
    turn
}

/// Bind `line` for the holder of `device_id`.
pub fn bind_line(device_id: u64, line: u32) -> Result<u64, IrqBindError> {
    let pid = DEVICES.iter().find(|d| d.0 == device_id).unwrap().1;
    let req = IrqBindRequest {
        device_id,
        claim_epoch: EPOCH,
        irq_source: line,
        flags: 0,
        vector_count: 0,
    };
    bind::bind(pid, req).map(|r| r.grant_id)
}

pub fn is_open(irq: u32) -> bool {
    CHIP.lock().unwrap().open.contains(&irq)
}

pub mod setup {
    use super::{AtomicBool, Ordering, AIC_IN_SERVICE};
    use crate::apple::aic::Aic;
    use crate::apple::aic_layout::Revision;
    use crate::irq_bench_chip::{Window, CORE_SIZE};
    use std::sync::OnceLock;

    pub static AIC: OnceLock<Aic<Window>> = OnceLock::new();

    pub fn probe() -> Aic<Window> {
        Aic::probe(Revision::V3, Window::Core, CORE_SIZE, Window::Events, 4).unwrap()
    }

    pub fn active() -> bool {
        let on: &AtomicBool = &AIC_IN_SERVICE;
        on.load(Ordering::Relaxed)
    }
}

pub mod gic {
    use crate::hardware::broker::irq::aarch64::poll;
    use std::sync::Mutex;

    pub static CALLS: Mutex<Vec<(&str, u32)>> = Mutex::new(Vec::new());

    pub fn enable_irq(line: u32) {
        CALLS.lock().unwrap().push(("enable", line));
    }
    /// The holder and grant whose count `disable_irq` reads, and what it read.
    pub static WATCH: Mutex<Option<(u32, u64)>> = Mutex::new(None);
    pub static SEQ_AT_MASK: Mutex<Option<u64>> = Mutex::new(None);

    /// What another CPU does while a line is being disabled, run once.
    pub static MEANWHILE: Mutex<Option<fn()>> = Mutex::new(None);

    pub fn disable_irq(line: u32) {
        let meanwhile = MEANWHILE.lock().unwrap().take();
        if let Some(run) = meanwhile {
            run();
        }
        if let Some((pid, grant)) = *WATCH.lock().unwrap() {
            let seq = poll::poll(pid, grant).unwrap().seq;
            *SEQ_AT_MASK.lock().unwrap() = Some(seq);
        }
        CALLS.lock().unwrap().push(("disable", line));
    }
    pub fn configure_spi(line: u32, _edge: bool) -> Result<(), &'static str> {
        CALLS.lock().unwrap().push(("configure", line));
        Ok(())
    }
}

pub mod boot {
    pub mod stack {
        pub const MAX_CPUS: usize = 2;
    }
}

pub mod cpu {
    pub fn cpu_id() -> usize {
        0
    }
}

pub mod pci_intx {
    /// The interrupt-map of the machine names the lines of both functions.
    pub fn trigger(line: u32) -> Option<bool> {
        [super::SPI, super::OTHER_SPI].contains(&line).then_some(false)
    }
}

pub mod described {
    use super::{SSD, TICK, USB};
    use crate::hardware::broker::described::irqs::DescribedIrqs;

    /// The SSD lists three interrupts with a hole, the USB controller one.
    pub fn trigger(device_id: u64, line: u32) -> Option<Option<bool>> {
        let mut irqs = DescribedIrqs([None; 8]);
        match device_id {
            1 => irqs.0[..3].copy_from_slice(&[Some((SSD, false)), None, Some((SSD + 2, true))]),
            2 => irqs.0[0] = Some((USB, false)),
            3 => irqs.0[0] = Some((TICK, false)),
            _ => return None,
        }
        Some(irqs.trigger(line))
    }
}

pub mod device {
    pub struct DeviceRecord {
        pub device_id: u64,
        pub irq_source: u32,
    }
}

pub mod claim {
    use super::{DEVICES, EPOCH};

    pub struct Claim {
        pub pid: u32,
        pub epoch: u64,
    }

    pub fn lookup(device_id: u64) -> Option<Claim> {
        DEVICES.iter().find(|d| d.0 == device_id).map(|d| Claim { pid: d.1, epoch: EPOCH })
    }

    pub fn live(pid: u32, device_id: u64, epoch: u64) -> bool {
        lookup(device_id).is_some_and(|c| c.pid == pid && c.epoch == epoch)
    }
}

pub mod table {
    use super::device::DeviceRecord;

    pub fn list() -> Vec<DeviceRecord> {
        super::DEVICES.iter().map(|d| DeviceRecord { device_id: d.0, irq_source: d.2 }).collect()
    }
}

pub mod message {
    use crate::hardware::broker::irq::errors::{IrqBindError, IrqError};
    use crate::hardware::broker::irq::types::{IrqBindRequest, IrqBindResult};

    pub struct Bound {
        pub pid: u32,
        pub device_id: u64,
    }

    pub fn bind(_: u32, _: IrqBindRequest, _: u64) -> Result<IrqBindResult, IrqBindError> {
        Err(IrqBindError::NoMsiCap)
    }
    pub fn unmap_vector(_: u32, _: u64) -> Result<(), IrqError> {
        Err(IrqError::UnknownGrant)
    }
    pub fn release_where(_: impl Fn(&Bound) -> bool) -> usize {
        0
    }
}
