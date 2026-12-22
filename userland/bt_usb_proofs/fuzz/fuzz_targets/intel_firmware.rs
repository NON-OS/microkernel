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

//! Any bytes as what an Intel controller answers to Read Version, and as
//! the .sfi file the driver then sends it. Nothing panics. A version read
//! is the whole answer, walked TLV by TLV, and a firmware id kept is a
//! name; the file asked for is `ibt-` and hex, and never holds a slash or
//! a NUL. Every section the layout sends lies within the file's headers,
//! before a payload that is not empty; the payload's runs are whole
//! commands, multiples of four, that together are the payload; and the
//! boot address is read from a Write Boot Params command at a command's
//! start.

#![no_main]

extern crate alloc;

#[path = "../../../capsule_driver_bt_usb/src/vendor/intel"]
mod intel {
    pub mod cmds;
    pub mod name;
    pub mod sfi;
    pub mod tlv;
}
mod intel_firmware_model;

use intel::cmds::{boot_params, runs};
use intel::name::stem;
use intel::sfi::layout;
use intel::tlv::parse;
use libfuzzer_sys::fuzz_target;

/// The commands in `cmds`, opcode and parameters, while they are whole.
fn commands(mut cmds: &[u8]) -> Vec<(u16, &[u8])> {
    let mut out = Vec::new();
    while let [lo, hi, len, rest @ ..] = cmds {
        let Some(p) = rest.get(..usize::from(*len)) else { break };
        out.push((u16::from_le_bytes([*lo, *hi]), p));
        cmds = &rest[p.len()..];
    }
    out
}

/// Whether `b` is TLV after TLV to its very end.
fn whole_tlvs(mut b: &[u8]) -> bool {
    while let [_, len, rest @ ..] = b {
        let Some(after) = rest.get(usize::from(*len)..) else { return false };
        b = after;
    }
    b.is_empty()
}

fuzz_target!(|data: &[u8]| {
    let Some((&[variant, sbe, split], rest)) = data.split_first_chunk::<3>() else { return };
    let (answer, fw) = rest.split_at(usize::from(split).min(rest.len()));
    let answer = match split & 1 {
        1 => intel_firmware_model::answer(answer),
        _ => answer.to_vec(),
    };
    let answer = &answer[..];
    let fw = &match sbe & 0x80 {
        0 => intel_firmware_model::sfi(fw, sbe & 0x40 != 0),
        _ => fw.to_vec(),
    }[..];
    let sbe = sbe & 3;

    if let Some(v) = parse(answer) {
        assert!(whole_tlvs(answer), "a version read from a cut answer");
        assert!(v.fw_id.len() < 64);
        assert!(v.fw_id.iter().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(b)));
        for sfi in [false, true] {
            let s = stem(&v, sfi);
            assert!(s.starts_with("ibt-") && s.is_ascii(), "{s:?}");
            assert!(!s.contains('/') && !s.contains('\0'), "{s:?}");
        }
    }

    if let Ok(l) = layout(fw, variant, sbe) {
        assert!(fw.len() > l.payload, "a payload that is empty");
        for (_, at, len) in l.headers {
            assert!(at + len <= l.payload, "a section past the headers");
        }
        assert_eq!(u32::from_le_bytes(fw[8..12].try_into().unwrap()), 0x0001_0000);
    }

    let cmds = fw;
    if let Some(r) = runs(cmds) {
        assert_eq!(r.concat(), cmds, "the runs are the commands");
        for run in &r {
            assert!(run.len() % 4 == 0 && !run.is_empty());
            let walked: usize = commands(run).iter().map(|(_, p)| 3 + p.len()).sum();
            assert_eq!(walked, run.len(), "a run of part commands");
        }
    }
    if let Some((addr, build)) = boot_params(cmds) {
        let found = commands(cmds).into_iter().find(|(op, p)| *op == 0xfc0e && p.len() >= 7);
        let (_, p) = found.expect("boot params from no Write Boot Params");
        assert_eq!(
            (addr, build),
            (u32::from_le_bytes(p[..4].try_into().unwrap()), [p[4], p[5], p[6]])
        );
    }
});
