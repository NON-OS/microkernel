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

//! What the screen says of the built-in keyboard (mtp_state.rs): a code for
//! each way it can stand still, so that one look at the screen says which.

use super::mtp_state::{Off, Reached};

/// The longest sentence: what About shows of a census reason.
pub const WORDS_MAX: usize = 87;

/// MTP is up and the process that reads its keys ended once too often.
pub const DRIVER_ENDED: &str =
    "built-in: its driver ended too often, off until the next restart (K36)";

/// MTP is up and no process has read from it yet.
pub const DRIVER_UNREAD: &str = "built-in: MTP is up, its driver has not read from it yet (K9)";

/// None once the keyboard is enabled.
pub fn words(reached: Reached, off: Option<Off>) -> Option<&'static str> {
    let Some(off) = off else { return waiting(reached) };
    Some(match off {
        Off::Tree => "built-in: the device tree describes MTP wrongly (K20)",
        Off::Unread => "built-in: the boot loader could not read what describes MTP (K34)",
        Off::NoDart => "built-in: the boot loader kept no DART for MTP (K35)",
        Off::NoAsc => "built-in: the boot loader did not hand over what starts MTP (K21)",
        Off::NoDomain => "built-in: no IOMMU domain for MTP (K22)",
        Off::Attach => "built-in: the DART stream of MTP would not attach (K23)",
        Off::NoUnit => "built-in: the DART of MTP is not in service (K46)",
        Off::NoStream => "built-in: the DART of MTP does not have its stream (K47)",
        Off::Unit => "built-in: the DART of MTP did not take its reset or a flush (K48)",
        Off::NoMemory => "built-in: the DART of MTP reaches no whole page (K24)",
        Off::Windows => "built-in: a register window of MTP is too small (K25)",
        Off::NothingThere => "built-in: nothing answers at the registers of MTP (K26)",
        Off::Timeout => late(reached),
        Off::NotRun => "built-in: the CPU of MTP did not stay started (K37)",
        Off::Idle => "built-in: the CPU of MTP was started, reads idle and gave no hello (K38)",
        Off::Asleep => "built-in: MTP ran already and did not answer the wake (K39)",
        Off::IopPower => "built-in: MTP told a power state that is not on (K40)",
        Off::ApSilent => "built-in: MTP did not answer the power state of this side (K41)",
        Off::ApPower => "built-in: MTP answered another power state than it was told (K42)",
        Off::OwnFirmware => "built-in: the DART of MTP stopped it at its own firmware (K49)",
        Off::OtherStream => "built-in: the DART of MTP stopped it on another stream (K50)",
        Off::NotGiven => "built-in: the DART of MTP stopped it at an address not given (K51)",
        Off::Crashed if reached == Reached::Enabled => {
            "built-in: MTP crashed once the keyboard was up (K45)"
        }
        Off::Crashed => "built-in: the firmware of MTP crashed (K30)",
        Off::Buffer => "built-in: MTP asked for a buffer it could not have (K31)",
        Off::Refused => "built-in: MTP said what its protocol does not allow (K32)",
        Off::Version => "built-in: MTP speaks no RTKit version this kernel does (K43)",
        Off::Early => "built-in: MTP spoke to its driver before its RTKit was up (K44)",
        Off::Transport => "built-in: the transport of MTP could not queue a command (K33)",
    })
}

/// The same, with what the DART of MTP stopped told in place of all that may
/// follow from it. A keyboard that is up is up.
pub fn words_of(reached: Reached, off: Option<Off>, stopped: Option<Off>) -> Option<&'static str> {
    let why = words(reached, off)?;
    stopped.map_or(Some(why), |stopped| words(reached, Some(stopped)))
}

fn waiting(reached: Reached) -> Option<&'static str> {
    Some(match reached {
        Reached::Nothing => "built-in: MTP is not started yet (K0)",
        Reached::Started => "built-in: MTP is started, no hello yet (K1)",
        Reached::Hello => "built-in: MTP said hello, no endpoints yet (K2)",
        Reached::Endpoints => "built-in: MTP named its endpoints, not powered on yet (K3)",
        Reached::Running => "built-in: MTP runs and has not named the keyboard (K4)",
        Reached::Garbled => "built-in: MTP runs and sends only packets out of form (K10)",
        Reached::Nameless => "built-in: MTP runs, sends packets and names no interface (K11)",
        Reached::Others => "built-in: MTP named other interfaces and no keyboard (K12)",
        Reached::Named => "built-in: MTP has not named the whole keyboard yet (K5)",
        Reached::Enabling => "built-in: the keyboard is asked for, no answer yet (K7)",
        Reached::NotEnabled => "built-in: MTP did not enable the keyboard (K8)",
        Reached::Unanswered => "built-in: MTP did not answer the enable of the keyboard (K13)",
        Reached::Untaken => "built-in: the FIFO to MTP does not take a command (K14)",
        Reached::Unready => "built-in: MTP says the keyboard started with an error (K15)",
        Reached::Enabled => return None,
    })
}

/// Out of time, told apart by what it waited for.
fn late(reached: Reached) -> &'static str {
    match reached {
        Reached::Nothing | Reached::Started => "built-in: MTP was started and gave no hello (K27)",
        Reached::Hello => "built-in: MTP said hello and named no endpoints (K28)",
        _ => "built-in: MTP named its endpoints and did not power on (K29)",
    }
}
