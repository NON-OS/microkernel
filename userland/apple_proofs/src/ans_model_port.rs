// NONOS Operating System (AGPL-3.0-or-later)
//! The model ANS (ans_model.rs) as the driver meets it: its registers.

use crate::ans_model::{Dev, Machine};
use crate::apple::ans_regs::{AnsPort, AnsReg};

impl Dev<'_> {
    /// The controller answers only while its coprocessor runs.
    fn up(&self) -> &Machine {
        assert_eq!(self.0.cpu.get(), 0x10, "the controller touched while it is off");
        self.0
    }
}

impl AnsPort for Dev<'_> {
    fn read32(&self, r: AnsReg) -> u32 {
        let (m, offset) = (self.up(), r.offset());
        match offset {
            0x28120 => m.reg(0x28120) as u32,
            _ => panic!("read32 at {offset:#x}"),
        }
    }

    fn write32(&self, r: AnsReg, value: u32) {
        let (m, offset) = (self.up(), r.offset());
        m.log.borrow_mut().push((offset, u64::from(value)));
        m.regs.borrow_mut().insert(offset, u64::from(value));
        match offset {
            0x2490c => m.admin_bell(value),
            0x24910 => m.io_bell(value),
            0x28118 => {
                m.regs.borrow_mut().insert(0x28120, 0);
                m.tcbs.borrow_mut().retain(|&(_, t)| t != value);
            }
            0x1004 | 0x100c => {
                let depth = if offset == 0x1004 { 2 } else { 64 };
                assert!(value < depth);
            }
            _ => panic!("write32 at {offset:#x}"),
        }
    }

    fn read64(&self, r: AnsReg) -> u64 {
        panic!("read64 at {:#x}", r.offset())
    }

    fn write64(&self, r: AnsReg, value: u64) {
        panic!("write64 of {value:#x} at {:#x}", r.offset())
    }

    fn cpu_control(&self) -> u32 {
        self.0.cpu.get()
    }

    fn set_cpu_control(&self, value: u32) {
        self.0.cpu.set(value);
    }

    fn reset(&self, _: bool) -> bool {
        false
    }

    fn store(&self, pa: u64, bytes: &[u8]) {
        self.0.dirty.set(true);
        self.0.put(pa, bytes);
    }

    fn load(&self, pa: u64, bytes: &mut [u8]) {
        assert!(!self.0.unfenced.get(), "read ahead of the phase");
        bytes.copy_from_slice(&self.0.bytes(pa, bytes.len() as u64));
    }

    fn load16(&self, pa: u64) -> u16 {
        assert_eq!(pa % 2, 0);
        self.0.unfenced.set(true);
        u16::from_le_bytes(self.0.bytes(pa, 2).try_into().unwrap())
    }

    fn publish(&self) {
        self.0.dirty.set(false);
    }

    fn acquire(&self) {
        self.0.unfenced.set(false);
    }
}
