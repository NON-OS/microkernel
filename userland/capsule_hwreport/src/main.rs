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

#![no_std]
#![no_main]

//! hwreport: the hardware report of the machine (docs/hardware/hwreport.md),
//! written to a file in the home directory and shown to its launcher; with
//! `--print` to its launcher alone; with `--seal` its receipt, the report
//! and the quote of the TPM over it. With `--send` it seals the receipt and hands it
//! to nonos.prove.fetch, but a receipt leaves the machine only once the
//! person types the code the kernel showed on the console, and the carrier
//! takes that approval from the kernel itself.

extern crate alloc;

mod carrier;
mod failed;
mod failed_save;
mod failed_send;
mod gather;
mod out;
mod pure;
mod read;
mod save;
mod seal;
mod send;
mod typed;

use alloc::vec;

use nonos_libc::procstat_header as ph;
use nonos_libc::{heap_init_sized, mk_exit, mk_tty_query, slice::bytes::args_into, ARGV_BYTES_MAX};

use failed::Failed;
use pure::args::{ask, Ask};
use pure::boot;

const _: () = assert!(
    boot::HARDENED == ph::BOOT_PROFILE_HARDENED
        && boot::SAFE == ph::BOOT_PROFILE_SAFE
        && boot::AIR_GAPPED == ph::BOOT_PROFILE_AIR_GAPPED
        && boot::RECOVERY == ph::BOOT_PROFILE_RECOVERY
        && boot::DMA_UNCONFINED == ph::BOOT_DMA_UNCONFINED
);
const _: () = assert!(
    pure::pci::BUS_KIND_PCI == nonos_libc::BUS_KIND_PCI
        && pure::pci::FLAG_CLAIMED == nonos_libc::DEVICE_FLAG_CLAIMED
        && pure::pci::FLAG_EXTERNAL == nonos_libc::DEVICE_FLAG_EXTERNAL
);

/// The bandwidth buffer and everything else the run holds.
const HEAP: usize = read::bench::BYTES + (16 << 20);

fn run() -> Result<(), Failed> {
    let mut argv = vec![0u8; ARGV_BYTES_MAX];
    let rc = args_into(&mut argv[..]);
    let n = usize::try_from(rc).map_err(|_| Failed::Argv(rc))?;
    let wanted = ask(argv.get(..n).unwrap_or(&[])).map_err(Failed::Args)?;
    if wanted == Ask::Seal && mk_tty_query(1).is_some() {
        return Err(Failed::SealToTerminal);
    }
    let mut buf = vec![0u8; read::bench::BYTES];
    let report = gather::report(&mut buf)?;
    drop(buf);
    let bytes = match wanted {
        Ask::Print => report,
        Ask::Save => return save::report(&report),
        Ask::SaveReceipt => return save::receipt(&report),
        Ask::Seal => seal::receipt(&report)?,
        Ask::Send => return send::send(&report),
    };
    out::all(&bytes).map_err(Failed::Output)
}

/// # Safety
/// The entry point: the loader calls it once, on a fresh stack; never
/// called from Rust.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init_sized(HEAP).is_err() {
        // Nothing can be said without a heap; the code names it.
        mk_exit(Failed::Heap.code());
    }
    match run() {
        Ok(()) => mk_exit(0),
        Err(f) => {
            let _ = out::all(f.message().as_bytes());
            mk_exit(f.code())
        }
    }
}
