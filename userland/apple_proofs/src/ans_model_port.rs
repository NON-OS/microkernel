// NONOS Operating System (AGPL-3.0-or-later)
//! The model ANS (ans_model.rs) as the driver meets it: its registers.

use crate::ans_model::{Break, Dev, Machine};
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
            0x14 => m.reg(0x14) as u32,
            0x1c if m.is(Break::DeadStatus) => u32::MAX,
            0x1c => {
                let on = m.ready.get() || m.is(Break::Enabled);
                let shut = m.reg(0x14) >> 14 & 3 == 1 && !m.is(Break::NeverShut);
                u32::from(on) | u32::from(m.is(Break::Fatal)) << 1 | u32::from(shut) << 3
            }
            0x1300 if m.is(Break::NoBootStatus) => 0,
            0x1300 => 0xde71_ce55,
            0x28120 => m.reg(0x28120) as u32,
            _ => panic!("read32 at {offset:#x}"),
        }
    }

    fn write32(&self, r: AnsReg, value: u32) {
        let (m, offset) = (self.up(), r.offset());
        m.log.borrow_mut().push((offset, u64::from(value)));
        m.regs.borrow_mut().insert(offset, u64::from(value));
        match offset {
            0x14 if value & 1 == 0 => m.ready.set(m.is(Break::NeverOff)),
            0x14 => {
                assert_eq!(value & !(3 << 14), 0x46_0001);
                // Written while ready it is a shutdown, no enable.
                assert!(m.ready.get() || !m.dirty.get(), "rings not yet seen zeroed");
                // An enable starts every ring at its first slot.
                if !m.ready.replace(!m.is(Break::NeverReady)) {
                    *m.written.borrow_mut() = [0; 2];
                }
            }
            0x2490c => m.admin_bell(value),
            0x24910 => m.io_bell(value),
            0x28118 => {
                let opcode = m.bytes(m.reg(0x28), 1)[0];
                let sticky = value == 0 && m.is(Break::Sticky(opcode));
                m.regs.borrow_mut().insert(0x28120, u64::from(sticky));
                if !sticky {
                    m.tcbs.borrow_mut().retain(|&(_, t)| t != value);
                }
            }
            0x1004 | 0x100c => {
                let depth = if offset == 0x1004 { 2 } else { 64 };
                assert!(value < depth);
            }
            0x24 | 0x1210 | 0x24908 | 0x28100 => {}
            _ => panic!("write32 at {offset:#x}"),
        }
    }

    fn read64(&self, r: AnsReg) -> u64 {
        assert_eq!(r.offset(), 0);
        let m = self.up();
        if m.is(Break::DeadCap) {
            return u64::MAX;
        }
        let depth = if m.is(Break::ShallowQueue) { 62 } else { 63 };
        let nvm = u64::from(!m.is(Break::NoNvm)) << 37;
        depth | 2 << 24 | nvm | u64::from(m.is(Break::BigPages)) << 48
    }

    fn write64(&self, r: AnsReg, value: u64) {
        let offset = r.offset();
        assert!([0x28, 0x30, 0x28108, 0x28110, 0x1200, 0x1208].contains(&offset));
        self.0.log.borrow_mut().push((offset, value));
        self.0.regs.borrow_mut().insert(offset, value);
    }

    fn cpu_control(&self) -> u32 {
        if self.0.is(Break::NoWindow) {
            return u32::MAX;
        }
        self.0.cpu.get()
    }

    fn set_cpu_control(&self, value: u32) {
        assert!(!self.0.is(Break::NoWindow), "written to a window that is not there");
        assert!(value & 0x10 == 0 || !self.0.held.get(), "the coprocessor started while in reset");
        self.0.cpu.set(value);
    }

    fn reset(&self, held: bool) -> bool {
        if self.0.is(if held { Break::ResetHold } else { Break::ResetRelease }) {
            return false;
        }
        self.0.held.set(held);
        if held {
            // Commands cut off and their TCBs are gone: `apple_nvme_reset_work`
            // of Linux drops none of them before it uses their tags again.
            self.0.tcbs.borrow_mut().clear();
            self.0.waiting.borrow_mut().clear();
        }
        true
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
