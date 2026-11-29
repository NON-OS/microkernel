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

//! Arm semihosting, for running the stage under QEMU only (feature
//! "semihosting"; never in an image for a machine): each status line goes
//! to the host, and a stop ends the emulation with the status as its exit
//! code. Calls are `hlt #0xf000` with the operation in w0 and its argument
//! block in x1 (Arm, Semihosting for AArch32 and AArch64, 2.0).

const SYS_OPEN: u64 = 0x01;
const SYS_CLOSE: u64 = 0x02;
const SYS_WRITE0: u64 = 0x04;
const SYS_WRITE: u64 = 0x05;
/// SYS_OPEN's "wb".
const MODE_WB: u64 = 5;
const SYS_EXIT: u64 = 0x18;
const ADP_STOPPED_APPLICATION_EXIT: u64 = 0x2_0026;

fn call(op: u64, arg: u64) -> u64 {
    let ret: u64;
    // SAFETY: QEMU started with semihosting enabled handles the trap; the
    // argument points at memory that lives across the call.
    unsafe {
        core::arch::asm!("hlt #0xf000", inout("x0") op => ret, in("x1") arg, options(nostack))
    };
    ret
}

/// Write `bytes` to the host file `name` (NUL-terminated), for the harness
/// to check what the stage produced.
pub fn dump(name: &[u8], bytes: &[u8]) {
    let open = [name.as_ptr() as u64, MODE_WB, (name.len() - 1) as u64];
    let handle = call(SYS_OPEN, open.as_ptr() as u64);
    if handle == u64::MAX {
        return;
    }
    let write = [handle, bytes.as_ptr() as u64, bytes.len() as u64];
    call(SYS_WRITE, write.as_ptr() as u64);
    call(SYS_CLOSE, [handle].as_ptr() as u64);
}

/// "[STAGE1] status 0x<v>\n", NUL-terminated, to the host.
pub fn report(v: u64) {
    let mut line = *b"[STAGE1] status 0x0000000000000000\n\0";
    for i in 0..16 {
        let d = ((v >> (60 - 4 * i)) & 0xf) as u8;
        line[18 + i] = if d < 10 { b'0' + d } else { b'a' + d - 10 };
    }
    call(SYS_WRITE0, line.as_ptr() as u64);
}

/// End the emulation, its exit code `code`.
pub fn exit(code: u64) -> ! {
    let block = [ADP_STOPPED_APPLICATION_EXIT, code];
    call(SYS_EXIT, block.as_ptr() as u64);
    loop {
        core::hint::spin_loop();
    }
}
