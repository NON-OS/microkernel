use core::cell::Cell;

use crate::gpio0::Doorbell;
use crate::init::BusSetup;
use crate::regs::Regs;
use crate::transaction::{BusState, Reach, Seats};

pub struct Driver {
    pub device_id: u64,
    pub pci_device: u16,
    pub claim_epoch: u64,
    pub mmio_grant: u64,
    /// The input clock, window and bus speed the core was brought up with,
    /// kept so a recovery can bring it up again the same way.
    pub setup: BusSetup,
    pub family: &'static str,
    pub comp_type: u32,
    pub comp_param: u32,
    /// FIFO depths the core reported at bring-up. The transfer engine pushes
    /// and issues against these, never against an assumed size.
    pub tx_depth: u32,
    pub rx_depth: u32,
    pub enabled: u32,
    pub status: u32,
    /// True when this controller was bound because the touchpad's address
    /// ACKed the setup probe; false for a fallback bind (named controller or
    /// first-fit) where the device never answered during setup.
    pub bound_by_probe: bool,
    /// The address the bind settled on: the declared one, or for a
    /// declaration with none, the first the sweep found. Zero when none.
    pub bound_addr: u8,
    /// The HID descriptor register the probe found the descriptor at, or the
    /// firmware's declaration when nothing answered yet.
    pub bound_desc_reg: u16,
    /// The bound declaration's interrupt pin and HID_INFO bits.
    pub bound_pin: u16,
    pub bound_info: u8,
    /// The addresses a client may reach on this bus before it holds a device
    /// (setup/sequence/settle.rs); each client's own reach is drawn from it
    /// (`reach_for`).
    pub reach: Cell<Reach>,
    /// What the reach falls back to once the client refuses the device it
    /// narrowed to: the devices declared on this controller at the bind,
    /// never more (setup/sequence/settle.rs).
    pub fallback: Reach,
    /// The devices the client refused: out of reach for the session.
    pub refused: Cell<Reach>,
    /// The clients of this bus, each with the device it holds and its asks
    /// of OP_ACPI_HID (transaction/types/seat.rs).
    pub seats: Cell<Seats>,
    /// Whether the bus is working, failing or stuck, between transfers.
    pub bus: Cell<BusState>,
    /// The touchpad's interrupt line, asked of driver.gpio0 for
    /// interrupt-paced reads, when the firmware declared one.
    pub doorbell: Option<Doorbell>,
    /// Brought up before the firmware declared any touchpad: the
    /// declarations are read again until one names this controller
    /// (setup/sequence/late.rs).
    pub declared_none: bool,
    pub regs: Regs,
}

impl Driver {
    /// What client `pid` may reach on this bus, seating it when it has no
    /// seat yet and one is free: the device it holds, or the open reach
    /// without the devices other clients hold.
    pub fn reach_for(&self, pid: u32) -> Reach {
        let mut seats = self.live_seats(pid);
        let _ = seats.sit(pid);
        self.seats.set(seats);
        seats.reach(pid, self.reach.get())
    }

    /// What client `pid` would reach on this bus, without seating it.
    pub fn peek_for(&self, pid: u32) -> Reach {
        self.live_seats(pid).peek(pid, self.reach.get())
    }

    /// The seats, with those of clients that are gone freed first when `pid`
    /// has none yet: a client started again finds its device free.
    fn live_seats(&self, pid: u32) -> Seats {
        let mut seats = self.seats.get();
        if pid != 0 && !seats.seated(pid) {
            seats.free_gone(crate::clients::alive);
            self.seats.set(seats);
        }
        seats
    }
}
