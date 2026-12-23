// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A program a step starts, one this run built. On NONOS std
//! starts it with MkProcSpawn, which needs ProcessSpawn of this program; a
//! program built here has no certificate, so std in a rooted tool asks the
//! tool form, rooted at the working directory of the child; a refusal is
//! the reason of the step, as std words it
//! (adr/0006-clang-lld-image-bound-plan-side-child.md). A program this run
//! built starts in a child directory of its own, never in the tool.

use std::path::Path;
use std::process::Command;

fn started(cmd: &mut Command) -> Result<std::process::Output, String> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    cmd.output().map_err(|e| format!("{program} not started: {e}"))
}

/// The last lines of `bytes`, one line, for a reason.
pub fn tail(bytes: &[u8]) -> String {
    last(bytes, 3, usize::MAX)
}

/// The last `n` lines of `bytes` that hold more than blanks, each cut to
/// `width` characters, joined into one line: a record is one line of the
/// serial console, and rustc renders a failed link as one line holding the
/// whole linker command before the lines of the linker.
pub fn last(bytes: &[u8], n: usize, width: usize) -> String {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let kept = lines.get(lines.len().saturating_sub(n)..).unwrap_or_default();
    let cut = |l: &&str| match l.char_indices().nth(width) {
        Some((at, _)) => format!("{}...", l.get(..at).unwrap_or_default()),
        None => l.to_string(),
    };
    kept.iter().map(cut).collect::<Vec<_>>().join(" | ")
}

/// Ok when the program exits 0 and writes `expected` to its stdout, byte
/// for byte.
pub fn expect(cmd: &mut Command, expected: &str) -> Result<String, String> {
    let out = started(cmd)?;
    let want = std::fs::read(expected).map_err(|e| format!("{expected}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{}: {}", out.status, tail(&out.stderr)));
    }
    if out.stdout != want {
        return Err(format!("stdout is not {expected}: {}", tail(&out.stdout)));
    }
    Ok(String::new())
}

/// The file or tree at `rel` under the working directory, copied to
/// `to`/`rel`; a directory with what it holds, no link followed.
fn copy_in(rel: &Path, to: &Path) -> std::io::Result<()> {
    let at = to.join(rel);
    if std::fs::symlink_metadata(rel)?.is_dir() {
        std::fs::create_dir_all(&at)?;
        for e in std::fs::read_dir(rel)? {
            copy_in(&rel.join(e?.file_name()), to)?;
        }
        return Ok(());
    }
    if let Some(up) = at.parent() {
        std::fs::create_dir_all(up)?;
    }
    std::fs::copy(rel, &at).map(|_| ())
}

/// `cmd` set to start in `child`, <run>/child/<k> of run step k, made by
/// one create with an empty out/ and a copy of each of `files`, at the same
/// relative path; the reason when it was not made.
pub fn in_child<'a>(
    cmd: &'a mut Command,
    child: &Path,
    files: &[&str],
) -> Result<&'a mut Command, String> {
    let made = child
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::create_dir(child));
    made.and_then(|()| std::fs::create_dir(child.join("out")))
        .and_then(|()| files.iter().try_for_each(|f| copy_in(Path::new(f), child)))
        .map_err(|e| format!("{}: {e}", child.display()))?;
    Ok(cmd.current_dir(child))
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
