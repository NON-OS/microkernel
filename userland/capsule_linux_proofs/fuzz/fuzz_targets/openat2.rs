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

//! the checks of openat2 as they ship (file/calls/openat2), on a struct
//! open_how, a link table, a working directory, a directory descriptor and
//! a name, all from the input. struct open_how is answered exactly as
//! Linux answers it (how_linux.rs), and the flags of openat as Linux takes them;
//! any later refusal is one the walk documents. A name allowed under
//! RESOLVE_BENEATH resolves inside the directory and never steps out of it
//! once in; under RESOLVE_IN_ROOT it ends inside the root; NO_SYMLINKS
//! allows no link, NO_XDEV no other mount.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::file::calls::{how_linux::*, openat2::check};
use nonos_capsule_linux_proofs::linux::file::walk::{follow, walk, walk_under, Step};
use nonos_capsule_linux_proofs::linux::file::{at::named_at, mounts, open::asked};
use nonos_capsule_linux_proofs::linux::guest::{Fd, Guest, Kind};

const BASE: u64 = 0x10000;
const NAME_AT: u64 = BASE + 0x1800;
/* EFAULT, ENOENT, ENAMETOOLONG, EBADF, ENOTDIR, EXDEV, ELOOP. */
const LATER: [i64; 7] = [14, 2, 36, 9, 20, 18, 40];

fn absolute(p: &[u8]) -> Vec<u8> {
    let names = p.split(|b| *b == b'/').filter(|n| !n.is_empty() && *n != b"." && *n != b"..");
    let out: Vec<u8> = names.flat_map(|n| [&b"/"[..], n].concat()).collect();
    out.is_empty().then(|| b"/".to_vec()).unwrap_or(out)
}

fn under(p: &[u8], base: &[u8]) -> bool {
    base == b"/" || p.starts_with(base) && matches!(p.get(base.len()), None | Some(b'/'))
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 12 {
        return;
    }
    let (sel, rules) =
        (data[0], u64::from(data[1]) & if data[0] & 0x80 != 0 { 0xff } else { 0x3f });
    let mut flags = u64::from(u32::from_le_bytes([data[2], data[3], data[4], data[5]]));
    if sel & 0x20 == 0 {
        flags &= VALID;
    }
    let mode = u64::from(u16::from_le_bytes([data[6], data[7]])) * u64::from(sel >> 6 & 1);
    let size = match sel >> 3 & 3 {
        0 => 24,
        1 | 2 => 32,
        _ => u64::from(u16::from_le_bytes([data[8], data[9]])),
    };
    let mut guest = Guest { base: BASE, mem: vec![0; 0x2000], ..Guest::default() };
    for (i, w) in [flags, mode, rules].iter().enumerate() {
        guest.mem[i * 8..i * 8 + 8].copy_from_slice(&w.to_le_bytes());
    }
    if sel >> 3 & 3 == 2 {
        guest.mem[24 + usize::from(data[8] & 7)] = data[9];
    }
    let mut parts = data[10..].split(|b| *b == 0);
    for _ in 0..6 {
        let (Some(at), Some(to)) = (parts.next(), parts.next()) else { break };
        let _ = guest.links.add(absolute(at), to.to_vec());
    }
    guest.cwd = follow(&guest, absolute(parts.next().unwrap_or(b"/")), true);
    let dir = follow(&guest, absolute(parts.next().unwrap_or(b"/")), true);
    guest.fds = (0..3).map(|_| Fd::new(Kind::Free, Vec::new())).collect();
    guest.fds.extend([Fd::new(Kind::Dir, dir), Fd::new(Kind::File, b"/f".to_vec())]);
    let name = parts.next().unwrap_or(b"").to_vec();
    let at = (name.len() + 1).min(0x800);
    guest.mem[0x1800..0x1800 + at - 1].copy_from_slice(&name[..at - 1]);
    let dirfd = [(-100i64) as u64, 3, 4, 9][usize::from(sel & 3)];
    let ptr = if sel & 4 != 0 { 0 } else { NAME_AT };
    let open = asked(&guest, dirfd, ptr, flags).map(|a| a.1);
    let linux = |f| open.is_err() || open == Ok(f);
    assert!(linux_open(flags).map_or_else(|e| open == Err(e), linux), "openat's flags");
    let got = check(&guest, dirfd, ptr, BASE, size);
    let raw = guest.read(BASE, (size as usize).clamp(24, 4096)).unwrap();
    if let Some(e) = linux_how(size, &raw, flags, mode, rules) {
        assert_eq!(got.as_ref().err(), Some(&e), "struct open_how answered unlike Linux");
        return;
    }
    let Ok((named, _, _)) = got else {
        assert!(LATER.contains(&got.unwrap_err()), "an errno no walk documents");
        return;
    };
    let base = follow(&guest, named_at(&guest, dirfd, b".").unwrap(), true);
    let mut links = 0;
    let mut steps = Vec::new();
    let record = |s: Step| {
        match s {
            Step::Link { .. } => links += 1,
            Step::At(p) => steps.push(p.to_vec()),
        }
        Ok(())
    };
    let end = match rules & IN_ROOT != 0 {
        true => {
            assert!(under(&named, &base), "IN_ROOT left its root");
            let end = walk_under(&guest, &base, name, true, record).unwrap();
            assert_eq!(end, named);
            end
        }
        false => walk(&guest, named, true, record).unwrap(),
    };
    assert!(rules & NO_SYMLINKS == 0 || links == 0, "NO_SYMLINKS followed a link");
    let inside: Vec<_> = steps.iter().skip_while(|p| !under(p, &base)).collect();
    if rules & BENEATH != 0 {
        assert!(under(&end, &base) && inside.iter().all(|p| under(p, &base)), "BENEATH left");
    }
    let mount = mounts::of(&base).0;
    assert!(rules & NO_XDEV == 0 || inside.iter().all(|p| mounts::of(p).0 == mount), "XDEV");
});
