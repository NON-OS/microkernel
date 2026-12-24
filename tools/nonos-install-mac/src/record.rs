// NONOS Operating System (AGPL-3.0-or-later)
//! What the installer made, written when it made it, so uninstall removes
//! exactly that and never selects by name: the APFS volume `prepare` added,
//! and the install of the volume group macOS onto it created, recorded by
//! `stage`. Kept in the Library of the invoking user, in the copy of the root beside it
//! (records.rs), and beside boot.bin on the NONOS data volume, one `key
//! UUID` line each, and `store-size` in bytes.

use crate::area::Area;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    /// The volume `prepare` added.
    pub volume: Option<String>,
    /// The volume group of the NONOS install, from `stage`.
    pub group: Option<String>,
    /// From `partition`: the GPT UUIDs of macOS container physical store
    /// it shrank, and of the partitions it added (area.rs). `store` is that
    /// of macOS; the package store of NONOS is `packages`.
    pub store: Option<String>,
    pub boot: Option<String>,
    pub packages: Option<String>,
    pub plan: Option<String>,
    pub data: Option<String>,
    /// The size of the store in bytes before `partition` shrank it, recorded
    /// before the shrink, so uninstall can tell whether macOS got it back.
    pub store_size: Option<u64>,
}

impl Record {
    pub fn area(&self, area: Area) -> &Option<String> {
        match area {
            Area::Boot => &self.boot,
            Area::Store => &self.packages,
            Area::Plan => &self.plan,
            Area::Data => &self.data,
        }
    }

    /// The area to set, for the partition flows alone (src/main.rs).
    #[cfg(feature = "partition")]
    pub fn area_mut(&mut self, area: Area) -> &mut Option<String> {
        match area {
            Area::Boot => &mut self.boot,
            Area::Store => &mut self.packages,
            Area::Plan => &mut self.plan,
            Area::Data => &mut self.data,
        }
    }
}

/// An APFS UUID as diskutil prints it: 8-4-4-4-12 hex digits.
pub fn is_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.iter().map(|p| p.len()).eq([8, 4, 4, 4, 12])
        && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_hexdigit()))
}

/// The record in `text`; None if any line is not one this program writes.
pub fn parse(text: &[u8]) -> Option<Record> {
    let mut r = Record::default();
    for line in std::str::from_utf8(text).ok()?.lines().filter(|l| !l.is_empty()) {
        let (key, uuid) = line.split_once(' ')?;
        if key == "store-size" {
            let digits = !uuid.is_empty() && uuid.bytes().all(|b| b.is_ascii_digit());
            let size = uuid.parse::<u64>().ok().filter(|_| digits)?;
            if r.store_size.replace(size).is_some() {
                return None;
            }
            continue;
        }
        if !is_uuid(uuid) {
            return None;
        }
        let slot = match key {
            "volume" => &mut r.volume,
            "group" => &mut r.group,
            "store" => &mut r.store,
            "boot" => &mut r.boot,
            "packages" => &mut r.packages,
            "plan" => &mut r.plan,
            "data" => &mut r.data,
            _ => return None,
        };
        if slot.replace(uuid.to_owned()).is_some() {
            return None;
        }
    }
    Some(r)
}

pub fn render(r: &Record) -> String {
    let mut out = String::new();
    let all = [
        ("volume", &r.volume),
        ("group", &r.group),
        ("store", &r.store),
        ("boot", &r.boot),
        ("packages", &r.packages),
        ("plan", &r.plan),
        ("data", &r.data),
    ];
    for (key, v) in all {
        if let Some(uuid) = v {
            out.push_str(&format!("{key} {uuid}\n"));
        }
    }
    if let Some(size) = r.store_size {
        out.push_str(&format!("store-size {size}\n"));
    }
    out
}
