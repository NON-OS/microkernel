// NONOS Operating System (AGPL-3.0-or-later)
//! Every wait on the chip is bounded. On a register file nothing ever acts
//! on, so no busy flag clears and no ready bit sets, each access gives up
//! with its own named timeout once its bound has passed on the proofs'
//! clock, and not long after: an MDIO read or write (2 ms), a DBI read or
//! write (200 us), a crystal register access (50 ms), an efuse cell (1 s),
//! and the two DLE readiness waits (2 ms each), WDE before PLE.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::clock::peek_ms;
use crate::dle::quota::SCC;
use crate::dle::{dle_init, DleFail};
use crate::efuse::dump::{ddv, EfuseTimeout};
use crate::pcie::dbi::{self, DbiTimeout};
use crate::pcie::mdio::{self, MdioTimeout, GEN1};
use crate::pwr::xtal::{self, XtalTimeout};
use crate::regs::Mmio;

/// `R_AX_WDE_INI_STATUS` and its two ready bits (`dle/init.rs`).
const WDE_INI_STATUS: u32 = 0x8d00;
const MGN_INI_RDY: u32 = 0x3;

/// Bytes as last written, zero where never written; nothing acts on them.
#[derive(Default)]
struct Still(RefCell<HashMap<u32, u8>>);

impl Still {
    fn get(&self, off: u32, n: u32) -> u32 {
        let m = self.0.borrow();
        (0..n).fold(0, |v, i| v | (u32::from(*m.get(&(off + i)).unwrap_or(&0)) << (8 * i)))
    }
    fn put(&self, off: u32, n: u32, v: u32) {
        let mut m = self.0.borrow_mut();
        for i in 0..n {
            m.insert(off + i, (v >> (8 * i)) as u8);
        }
    }
}

impl Mmio for Still {
    fn read8(&self, off: u32) -> u8 {
        self.get(off, 1) as u8
    }
    fn write8(&self, off: u32, val: u8) {
        self.put(off, 1, val.into())
    }
    fn read16(&self, off: u32) -> u16 {
        self.get(off, 2) as u16
    }
    fn write16(&self, off: u32, val: u16) {
        self.put(off, 2, val.into())
    }
    fn read32(&self, off: u32) -> u32 {
        self.get(off, 4)
    }
    fn write32(&self, off: u32, val: u32) {
        self.put(off, 4, val)
    }
}

/// `f` on a still chip: its result, and the milliseconds the clock moved.
fn timed<T>(f: impl FnOnce(&Still) -> T) -> (T, u64) {
    let (chip, from) = (Still::default(), peek_ms());
    let got = f(&chip);
    (got, peek_ms() - from)
}

/// Gave up no sooner than `bound_ms` and within a few milliseconds of it.
fn bounded(took: u64, bound_ms: u64) {
    assert!(took >= bound_ms, "gave up after {took} ms, before its {bound_ms} ms");
    assert!(took <= bound_ms + 3, "waited {took} ms, past its {bound_ms} ms");
}

#[test]
fn an_mdio_access_the_phy_never_finishes_times_out() {
    let (got, took) = timed(|r| mdio::read16(r, 0x10, GEN1));
    assert_eq!(got, Err(MdioTimeout));
    bounded(took, 2);
    let (got, took) = timed(|r| mdio::write16(r, 0x10, 0xbeef, GEN1));
    assert_eq!(got, Err(MdioTimeout));
    bounded(took, 2);
}

#[test]
fn a_dbi_access_the_chip_never_finishes_times_out() {
    let (got, took) = timed(|r| dbi::read8(r, 0x719));
    assert_eq!(got, Err(DbiTimeout));
    bounded(took, 1);
    let (got, _) = timed(|r| dbi::write8(r, 0x719, 0x5a));
    assert_eq!(got, Err(DbiTimeout));
}

#[test]
fn a_crystal_access_that_never_completes_times_out() {
    let (got, took) = timed(|r| xtal::read(r, 0x04));
    assert_eq!(got, Err(XtalTimeout));
    bounded(took, 50);
    let (got, _) = timed(|r| xtal::write(r, 0x04, 0x3f, 0xff));
    assert_eq!(got, Err(XtalTimeout));
}

#[test]
fn an_efuse_cell_that_never_reads_ready_times_out() {
    let mut map = [0u8; 4];
    let (got, took) = timed(|r| ddv(r, 0xff, 0, &mut map));
    assert_eq!(got, Err(EfuseTimeout));
    assert!((1000..=1010).contains(&took), "one cell's second, then given up: {took} ms");
}

#[test]
fn the_dle_waits_for_wde_then_ple_and_gives_up_on_each() {
    let (got, took) = timed(|r| dle_init(r, &SCC, None));
    assert_eq!(got, Err(DleFail::WdeNotReady));
    bounded(took, 2);
    let (got, took) = timed(|r| {
        r.write32(WDE_INI_STATUS, MGN_INI_RDY);
        dle_init(r, &SCC, None)
    });
    assert_eq!(got, Err(DleFail::PleNotReady), "WDE ready, PLE never");
    bounded(took, 2);
}
