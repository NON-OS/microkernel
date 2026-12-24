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

//! The refusals of the start table a kernel build bakes (ADR 0024, the
//! table page). Pure, so `baked_trust_proofs` mounts it alone; the build
//! (`build_toolchain_starts.rs`) reads the files and hands their facts here.

/// The caps a bundle program may hold: `CoreExec`, IPC, Memory, Crypto,
/// `FileSystem`, as raw bits, since the build mounts no kernel module. A
/// proof holds it to `TOOLCHAIN_CEILING` of `src/security/local_build/tool_ceiling.rs`.
pub(super) const CEILING: u64 = (1 << 0) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6);

/// One row as the build read it.
pub(super) struct Row<'a> {
    pub(super) program: &'a str,
    pub(super) bundle: &'a str,
    /// Offset plus length of the image, None past u64.
    pub(super) end: Option<u64>,
    /// The image and the scratch it stages (`start_span`), None past u64.
    pub(super) span: Option<u64>,
    pub(super) manifest: [u8; 32],
}

/// The manifest file `capsules/tc-P.manifest.bin` of the same set.
pub(super) struct Signed {
    pub(super) hash: [u8; 32],
    /// Required and optional caps together, None when the header is short.
    pub(super) caps: Option<u64>,
}

/// What the rows are held to.
pub(super) struct Set<'a> {
    /// Each baked record: its bundle name and body length.
    pub(super) records: &'a [(&'a str, u64)],
    /// Each tool tree: its service and its bundle, if any.
    pub(super) trees: &'a [(&'a str, Option<&'a str>)],
    /// Every name and namespace an embedded tool or a spawn site takes.
    pub(super) taken: &'a [String],
    /// Spawn-site names that reserve the names under them too.
    pub(super) families: &'a [&'a str],
    /// The broker class, `START_IMAGE_MAX`.
    pub(super) limit: u64,
}

/// Why `row` may not be baked, or None. Checked in the order of the table
/// page, so the first broken rule is the one named.
pub(super) fn row_refusal(row: &Row<'_>, signed: Option<&Signed>, set: &Set<'_>) -> Option<String> {
    let p = row.program;
    let Some(&(_, body)) = set.records.iter().find(|(name, _)| *name == row.bundle) else {
        return Some(format!("row {p}: bundle {} has no baked record", row.bundle));
    };
    if row.end.is_none_or(|end| end > body) {
        return Some(format!("row {p}: its image passes the body of {}", row.bundle));
    }
    if row.span.is_none_or(|span| span > set.limit) {
        return Some(format!("row {p}: image and scratch pass {} bytes", set.limit));
    }
    let service = format!("tool.{p}");
    let own = set.trees.iter().filter(|(s, _)| *s == service);
    if own.clone().count() != 1 || !own.clone().all(|(_, b)| *b == Some(row.bundle)) {
        return Some(format!("row {p}: no one tree of bundle {} serves {service}", row.bundle));
    }
    let Some(signed) = signed else {
        return Some(format!("row {p}: no capsules/tc-{p}.manifest.bin"));
    };
    if signed.hash != row.manifest {
        return Some(format!("row {p}: hash is not of capsules/tc-{p}.manifest.bin"));
    }
    match signed.caps {
        None => return Some(format!("row {p}: capsules/tc-{p}.manifest.bin has no caps")),
        Some(caps) if caps & !CEILING != 0 => {
            return Some(format!("row {p}: manifest caps {caps:#x} pass the ceiling {CEILING:#x}"));
        }
        Some(_) => {}
    }
    let others =
        set.trees.iter().filter(|(s, _)| *s != service).filter_map(|t| t.0.strip_prefix("tool."));
    let others: Vec<String> = others.flat_map(names_of).collect();
    let hit = names_of(p).into_iter().find(|n| {
        set.taken.iter().chain(&others).any(|t| t == n)
            || set.families.iter().any(|f| n.as_str() == *f || n.starts_with(&format!("{f}.")))
    });
    hit.map(|n| format!("row {p}: {n} is taken by an embedded tool or a spawn site"))
}

/// The service, reply, namespace and the four child pairs of program `p`.
pub(super) fn names_of(p: &str) -> Vec<String> {
    let mut names = vec![
        format!("tool.{p}"),
        format!("endpoint.tool.{p}.reply"),
        format!("systems.nonos.tool.{p}"),
    ];
    for k in 0..4 {
        names.push(format!("tool.{p}.{k}"));
        names.push(format!("endpoint.tool.{p}.{k}.reply"));
    }
    names
}

/// Required and optional caps of a manifest header (`decode/header.rs`): schema,
/// cert id, namespace, version, triple, payload hash, two masks big endian.
pub(super) fn manifest_caps(m: &[u8]) -> Option<u64> {
    let ns = usize::from(*m.get(34)?);
    let triple_at = 35usize.checked_add(ns)?.checked_add(12)?;
    let triple = usize::from(*m.get(triple_at)?);
    let caps_at = triple_at.checked_add(1)?.checked_add(triple)?.checked_add(32)?;
    let word = |at: usize| -> Option<u64> {
        let bytes: [u8; 8] = m.get(at..at.checked_add(8)?)?.try_into().ok()?;
        Some(u64::from_be_bytes(bytes))
    };
    Some(word(caps_at)? | word(caps_at.checked_add(8)?)?)
}
