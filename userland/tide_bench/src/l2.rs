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
//! The L2 size Linux reports for the first CPU, declared to the engine:
//! on aarch64 it cannot ask the CPU itself, and on x86-64 Linux answer
//! is that of CPUID.

/// A size as sysfs writes it: a number, then K or M.
fn bytes(text: &str) -> Option<usize> {
    let t = text.trim();
    let (digits, unit) = match t.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => t.split_at(i),
        None => (t, ""),
    };
    let n: usize = digits.parse().ok()?;
    match unit {
        "" => Some(n),
        "K" => Some(n << 10),
        "M" => Some(n << 20),
        _ => None,
    }
}

/// The level-2 data or unified cache among the cache entries of the cpu0.
pub(crate) fn linux_l2() -> Option<usize> {
    let dir = std::path::Path::new("/sys/devices/system/cpu/cpu0/cache");
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let read = |f: &str| std::fs::read_to_string(e.path().join(f)).ok();
        let kind = read("type")?;
        let wanted = matches!(kind.trim(), "Data" | "Unified");
        (read("level")?.trim() == "2" && wanted).then(|| bytes(&read("size")?)).flatten()
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn sysfs_sizes_read_as_bytes() {
        assert_eq!(super::bytes("2048K\n"), Some(2 << 20));
        assert_eq!(super::bytes("1M"), Some(1 << 20));
        assert_eq!(super::bytes("512"), Some(512));
        assert_eq!(super::bytes("2G"), None);
        assert_eq!(super::bytes("K"), None);
    }
}
