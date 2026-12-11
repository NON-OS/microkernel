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

//! Every way a run ends without its output, each with its own exit code
//! and the words the person sees. A report missing a part it should hold
//! is never written: it would say less than the machine has.

use alloc::format;
use alloc::string::String;

use hwreport_seal::Refused;

use crate::failed_send::SendFailed;
use crate::pure::args;

pub enum Failed {
    /// The kernel would not hand over the argv.
    Argv(i64),
    Args(args::Refused),
    /// `--seal` with the output on a terminal: a receipt is bytes for a file.
    SealToTerminal,
    /// No heap for the buffer of the benchmark.
    Heap,
    ProcStat(i64),
    Acpi(i64),
    AcpiRagged(usize),
    Census(i64),
    /// The kernel has not said its census yet.
    CensusNotSaid,
    LogTail(i64),
    Devices(i64),
    /// The TPM answered MkTpmVendor with something other than its words.
    Tpm(i64),
    /// The machine would not quote: no TPM, or the registry incomplete. The
    /// kernel gives the one answer for both on purpose.
    Quote(i64),
    QuoteLength(usize),
    Bundle(Refused),
    Output(i64),
    /// `--send` ended without the receipt sent (failed_send.rs).
    Send(SendFailed),
}

impl Failed {
    pub fn code(&self) -> i32 {
        match self {
            Failed::Argv(_) | Failed::Args(_) | Failed::SealToTerminal => 2,
            Failed::Heap => 3,
            Failed::ProcStat(_) | Failed::Acpi(_) | Failed::AcpiRagged(_) => 4,
            Failed::Census(_)
            | Failed::CensusNotSaid
            | Failed::LogTail(_)
            | Failed::Devices(_)
            | Failed::Tpm(_) => 4,
            Failed::Quote(_) | Failed::QuoteLength(_) => 5,
            Failed::Bundle(_) => 6,
            Failed::Output(_) => 7,
            Failed::Send(_) => 8,
        }
    }

    /// The words, then what the kernel answered, so an errno is never
    /// dropped on the way to the person.
    pub fn message(&self) -> String {
        let words = self.words();
        match (self, self.detail()) {
            (Failed::Bundle(r), _) => format!("hwreport: {words} ({r:?})\n"),
            (Failed::Send(f), _) => format!("hwreport: {}\n", f.message()),
            (_, Some(d)) => format!("hwreport: {words} ({d})\n"),
            (_, None) => format!("hwreport: {words}\n"),
        }
    }

    fn detail(&self) -> Option<i64> {
        match self {
            Failed::Argv(e)
            | Failed::ProcStat(e)
            | Failed::Acpi(e)
            | Failed::Census(e)
            | Failed::LogTail(e)
            | Failed::Devices(e)
            | Failed::Tpm(e)
            | Failed::Quote(e)
            | Failed::Output(e) => Some(*e),
            Failed::AcpiRagged(n) | Failed::QuoteLength(n) => i64::try_from(*n).ok(),
            _ => None,
        }
    }

    fn words(&self) -> &'static str {
        match self {
            Failed::Argv(_) => "the kernel would not give the arguments",
            Failed::Args(args::Refused::Unknown) => {
                "unknown argument; it takes none, --seal or --send"
            }
            Failed::Args(args::Refused::TooMany) => {
                "too many arguments; it takes none, --seal or --send"
            }
            Failed::SealToTerminal => "a receipt is written to a file: hwreport --seal > receipt",
            Failed::Heap => "no memory for the bandwidth buffer",
            Failed::ProcStat(_) => "the kernel would not give the boot flags",
            Failed::Acpi(_) => "the kernel would not give the measured ACPI tables",
            Failed::AcpiRagged(_) => "the measured ACPI tables are not whole records",
            Failed::Census(_) => "the kernel would not give the boot census",
            Failed::CensusNotSaid => "the boot census has not been said yet",
            Failed::LogTail(_) => "the kernel would not give the boot log",
            Failed::Devices(_) => "the broker would not list the devices",
            Failed::Tpm(_) => "the kernel would not give the TPM's maker",
            Failed::Quote(_) => "the machine would not quote the report",
            Failed::QuoteLength(_) => "the quote came back longer than its buffer",
            Failed::Bundle(_) => "the receipt would not assemble",
            Failed::Output(_) => "the output would not take the bytes",
            Failed::Send(_) => "the receipt was not sent",
        }
    }
}
