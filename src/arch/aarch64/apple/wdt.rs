// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The watchdog of Apple (`wdt,t8142` on the M5), as Asahi Linux drives it
//! (AsahiLinux/linux at 201be96, drivers/watchdog/apple_wdt.c): of its
//! three timers the kernel uses the second, which resets the SoC when its
//! count reaches its bite time with RESET_EN set. It counts the 24 MHz
//! reference clock (`clkref` in Asahi t8112 tree). Restart sets RESET_EN
//! with a bite time and count of 0, so the reset is queued at once; Linux
//! has seen the SoC take up to 125 ms to go, and waits 150. Pure over its
//! registers.

/// The registers of WD1, offsets in the window of the watchdog.
pub const WD1_CUR_TIME: u64 = 0x10;
pub const WD1_BITE_TIME: u64 = 0x14;
pub const WD1_CTRL: u64 = 0x1c;
pub const CTRL_RESET_EN: u32 = 1 << 2;
/// Bytes of the window the registers lie in.
pub const WINDOW_LEN: u64 = 0x20;
pub const CLOCK_HZ: u32 = 24_000_000;
/// How long the SoC may take to reset once it is asked, in milliseconds.
pub const RESET_WAIT_MS: u32 = 150;

pub trait WdtRegs {
    fn read32(&self, offset: u64) -> u32;
    fn write32(&self, offset: u64, value: u32);
}

pub struct Wdt<R: WdtRegs> {
    regs: R,
}

impl<R: WdtRegs> Wdt<R> {
    pub const fn new(regs: R) -> Self {
        Self { regs }
    }

    /// The timer is armed: it resets the SoC if not fed.
    pub fn armed(&self) -> bool {
        self.regs.read32(WD1_CTRL) & CTRL_RESET_EN != 0
    }

    /// Arm it to reset the SoC unless fed within `seconds`, cut to what
    /// the 32-bit bite time holds (178 s at 24 MHz); the seconds it holds.
    pub fn arm(&self, seconds: u32) -> u32 {
        let held = seconds.min(u32::MAX / CLOCK_HZ).max(1);
        self.regs.write32(WD1_CUR_TIME, 0);
        self.regs.write32(WD1_BITE_TIME, CLOCK_HZ * held);
        self.regs.write32(WD1_CTRL, CTRL_RESET_EN);
        held
    }

    pub fn feed(&self) {
        self.regs.write32(WD1_CUR_TIME, 0);
    }

    pub fn disarm(&self) {
        self.regs.write32(WD1_CTRL, 0);
    }

    /// Ask the SoC to reset now. The caller waits RESET_WAIT_MS for it, and
    /// treats coming back from the wait as the reset having failed.
    pub fn restart(&self) {
        self.regs.write32(WD1_CTRL, CTRL_RESET_EN);
        self.regs.write32(WD1_BITE_TIME, 0);
        self.regs.write32(WD1_CUR_TIME, 0);
        // Linux reads the count back so the writes have reached the timer.
        let _ = self.regs.read32(WD1_CUR_TIME);
    }
}
