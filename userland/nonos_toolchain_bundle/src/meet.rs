// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A bundle and its parts mounted as one tree (adr/0024 format, Parts):
//! a directory meeting a directory is one directory; anything else that
//! meets refuses the bundle with all its parts.

use crate::entry::Entry;
use crate::index::Index;
use crate::layout::Kind;
use crate::meet_error::MeetError;

/// A part as the reader holds it: its table and the root it was given for
/// it, the kernel record or the file it was packed from.
#[derive(Clone, Copy, Debug)]
pub struct Given<'a> {
    pub index: Index<'a>,
    pub root: [u8; 32],
}

/// Whether `bundle` and `parts` make one tree: every part it names given
/// once with its root, none naming a part, and no two meeting but as
/// directories.
///
/// # Errors
///
/// The first rule the set breaks, by the place of the part in `parts`.
pub fn meet(bundle: &Index<'_>, parts: &[Given<'_>]) -> Result<(), MeetError> {
    let named = entries(*bundle).filter(|e| e.kind == Kind::Part).count();
    if named != parts.len() {
        return Err(MeetError::Parts(u32::try_from(named).unwrap_or(u32::MAX)));
    }
    for (i, part) in parts.iter().enumerate() {
        let at = u32::try_from(i).unwrap_or(u32::MAX);
        let name = part.index.name().as_str();
        let held = bundle.find(name).is_some_and(|e| e.kind == Kind::Part && e.root == part.root);
        let repeated = parts[..i].iter().any(|p| p.index.name() == part.index.name());
        if !held || repeated {
            return Err(MeetError::Unnamed(at));
        }
        if entries(part.index).any(|e| e.kind == Kind::Part) {
            return Err(MeetError::Nested(at));
        }
        let mut before = core::iter::once(bundle).chain(parts[..i].iter().map(|p| &p.index));
        if before.any(|b| meets(b, &part.index)) {
            return Err(MeetError::Meet(at));
        }
    }
    Ok(())
}

fn entries(index: Index<'_>) -> impl Iterator<Item = Entry<'_>> {
    (0..index.len()).filter_map(move |i| index.get(i))
}

/// Whether some path of `a`, a part entry aside, is a path of `b` without
/// being a directory in both: one walk of the two sorted tables.
fn meets(a: &Index<'_>, b: &Index<'_>) -> bool {
    let mut left = entries(*a).filter(|e| e.kind != Kind::Part).peekable();
    let mut right = entries(*b).peekable();
    while let (Some(x), Some(y)) = (left.peek(), right.peek()) {
        match x.path.cmp(y.path) {
            core::cmp::Ordering::Less => {
                left.next();
            }
            core::cmp::Ordering::Greater => {
                right.next();
            }
            core::cmp::Ordering::Equal
                if x.kind == Kind::Directory && y.kind == Kind::Directory =>
            {
                left.next();
                right.next();
            }
            core::cmp::Ordering::Equal => return true,
        }
    }
    false
}
